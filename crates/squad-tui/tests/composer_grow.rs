//! Round-3 composer: grows with the draft, wraps visibly, names its history
//! boundary, highlights selection, and receipts pastes.
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Terminal,
    backend::TestBackend,
    buffer::Buffer,
    layout::{Rect, Size},
};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    widgets::input::{EditorAction as A, InputState},
};
use std::time::Duration;

fn app(width: u16, height: u16) -> App {
    App::new(TerminalCaps::resolve(|_| None, false, Size::new(width, height)).unwrap())
}
fn draw(app: &mut App, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
    terminal.backend().buffer().clone()
}
fn rows(buffer: &Buffer) -> Vec<String> {
    let width = usize::from(buffer.area.width);
    buffer
        .content
        .chunks(width)
        .map(|r| r.iter().map(|c| c.symbol()).collect())
        .collect()
}
fn title_row(app: &mut App, width: u16, height: u16) -> (usize, Vec<String>) {
    let all = rows(&draw(app, width, height));
    let at = all.iter().position(|r| r.contains("─ Input")).unwrap();
    (at, all)
}
fn lines(n: usize) -> String {
    (1..=n)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n")
}
fn press(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}

#[test]
fn home_end_and_vertical_moves_follow_visual_rows() {
    let mut state = InputState::new();
    state
        .apply(A::Insert("abcdefghijklmnopqrst".into()))
        .unwrap();
    state.cursor_in(Rect::new(0, 0, 14, 4)); // 11 text columns
    state.apply(A::Home(false)).unwrap();
    assert_eq!(
        state.cursor(),
        11,
        "Home on the wrapped row starts that row"
    );
    state.apply(A::Up(false)).unwrap();
    assert_eq!(state.cursor(), 0);
    state.apply(A::End(false)).unwrap();
    assert_eq!(
        state.cursor(),
        10,
        "End stops on the last cell of a soft row"
    );
    state.apply(A::Down(false)).unwrap();
    assert_eq!(state.cursor(), 20, "Down keeps the column on the next row");
    state.apply(A::End(false)).unwrap();
    assert_eq!(state.cursor(), 20);
}

#[test]
fn recalled_history_is_named_in_the_title_and_esc_restores_the_draft() {
    let mut a = app(120, 36);
    for text in ["one", "two", "three"] {
        a.input.apply(A::Insert(text.into())).unwrap();
        a.input.accept_submission();
    }
    a.input.apply(A::Insert("my draft".into())).unwrap();
    let (title, all) = title_row(&mut a, 120, 36);
    assert!(!all[title].contains("history"));
    press(&mut a, KeyCode::Up);
    let (title, all) = title_row(&mut a, 120, 36);
    assert!(
        all[title].contains("history 3/3 · Down newer · Esc restore draft"),
        "{}",
        all[title]
    );
    press(&mut a, KeyCode::Up);
    assert!(
        title_row(&mut a, 120, 36)
            .1
            .iter()
            .any(|r| r.contains("history 2/3"))
    );
    assert_eq!(a.input.text(), "two");
    press(&mut a, KeyCode::Esc);
    assert_eq!(a.input.text(), "my draft");
    let (title, all) = title_row(&mut a, 120, 36);
    assert!(!all[title].contains("history"));
}

#[test]
fn a_big_draft_sends_on_one_enter_with_no_confirmation() {
    let mut state = InputState::new();
    state.apply(A::Paste(lines(40))).unwrap();
    assert_eq!(state.apply(A::Submit).unwrap(), Some(lines(40)));
}
