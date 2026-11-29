//! Round-3 composer: grows with the draft, wraps visibly, names its history
//! boundary, highlights selection, and receipts pastes.
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Terminal,
    backend::TestBackend,
    buffer::Buffer,
    layout::{Rect, Size},
    style::Modifier,
};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    layout,
    widgets::input::{EditorAction as A, InputState, InputWidget, max_input_rows},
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
fn a_single_line_takes_one_editor_row_and_a_long_draft_stops_at_a_third_of_the_screen() {
    let mut state = InputState::new();
    state.apply(A::Insert("hello".into())).unwrap();
    assert_eq!(state.desired_height(80, 24), 2, "title plus one row");
    state.apply(A::Insert(format!("\n{}", lines(30)))).unwrap();
    assert_eq!(state.desired_height(80, 24), 8, "a third of 24");
    assert_eq!(state.desired_height(120, 36), 12, "a third of 36");
    assert_eq!(state.desired_height(120, 60), 20);
    assert!(max_input_rows(24) - 1 >= 3, "three editor rows at 80x24");
    assert!(max_input_rows(10) - 1 >= 3);
}

#[test]
fn the_transcript_gives_up_rows_while_the_draft_grows_and_gets_them_back() {
    let mut a = app(120, 36);
    let empty = layout::with_input_rows(Rect::new(0, 0, 120, 36), a.input.desired_height(120, 36));
    a.input.apply(A::Insert(lines(6))).unwrap();
    let grown = layout::with_input_rows(Rect::new(0, 0, 120, 36), a.input.desired_height(120, 36));
    assert_eq!(grown.input.height, 7);
    assert_eq!(grown.transcript.height + 5, empty.transcript.height);
    let (title, all) = title_row(&mut a, 120, 36);
    assert_eq!(title, 36 - 1 - 7);
    assert!(all[title + 6].contains("line 6"), "{all:?}");
    assert!(all[35].contains("F1 help"), "key strip keeps its row");
    a.input.apply(A::SelectAll).unwrap();
    a.input.apply(A::Backspace).unwrap();
    let back = layout::with_input_rows(Rect::new(0, 0, 120, 36), a.input.desired_height(120, 36));
    assert_eq!(back, empty, "cleared draft returns the rows");
}

#[test]
fn a_nine_line_rank_draft_shows_every_line_at_120x36_and_a_line_indicator_at_80x24() {
    let mut a = app(120, 36);
    a.input.apply(A::Insert(lines(9))).unwrap();
    let (_, all) = title_row(&mut a, 120, 36);
    for i in 1..=9 {
        assert!(all.iter().any(|r| r.contains(&format!("line {i}"))));
    }
    let mut b = app(80, 24);
    b.input.apply(A::Insert(lines(9))).unwrap();
    let (title, all) = title_row(&mut b, 80, 24);
    assert!(all[title].ends_with("line 9/9 ─"), "{}", all[title]);
    assert!(all[title + 1].contains('▲'), "more above is marked");
    assert!(all[title + 7].contains("line 9"), "caret line visible");
    for _ in 0..8 {
        press(&mut b, KeyCode::Up);
    }
    let (title, all) = title_row(&mut b, 80, 24);
    assert!(all[title].ends_with("line 1/9 ─"), "{}", all[title]);
    assert!(all[title + 1].contains("line 1"));
    assert!(all[title + 7].contains('▼'), "more below is marked");
}

#[test]
fn long_lines_wrap_with_a_marker_and_nothing_is_clipped_unmarked() {
    let mut state = InputState::new();
    state
        .apply(A::Insert("abcdefghijklmnopqrst".into()))
        .unwrap();
    let mut terminal = Terminal::new(TestBackend::new(14, 4)).unwrap();
    terminal
        .draw(|f| f.render_stateful_widget(InputWidget, f.area(), &mut state))
        .unwrap();
    let out = rows(terminal.backend().buffer());
    assert!(out[0].starts_with("> abcdefghijk"), "{out:?}");
    assert!(out[0].ends_with('↩'), "soft wrap is marked: {out:?}");
    assert!(out[1].contains("lmnopqrst"));
    assert!(!out[1].contains('↩'), "last row has no wrap marker");
    let mut wide = InputState::new();
    wide.apply(A::Insert("界界界".into())).unwrap();
    let mut terminal = Terminal::new(TestBackend::new(4, 3)).unwrap();
    terminal
        .draw(|f| f.render_stateful_widget(InputWidget, f.area(), &mut wide))
        .unwrap();
    let out = rows(terminal.backend().buffer()).join("\n");
    assert!(out.contains('…'), "an over-wide grapheme is flagged: {out}");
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
fn selection_is_reverse_video_including_selected_line_breaks_with_no_colour() {
    let mut state = InputState::new();
    state.apply(A::Insert("ab\ncd".into())).unwrap();
    state.apply(A::SelectAll).unwrap();
    let mut terminal = Terminal::new(TestBackend::new(12, 3)).unwrap();
    terminal
        .draw(|f| f.render_stateful_widget(InputWidget, f.area(), &mut state))
        .unwrap();
    let buffer = terminal.backend().buffer();
    let reversed = |x: u16, y: u16| buffer[(x, y)].modifier.contains(Modifier::REVERSED);
    assert!(reversed(2, 0) && reversed(3, 0), "first line text");
    assert!(reversed(4, 0), "the selected line break shows as a block");
    assert!(reversed(2, 1) && reversed(3, 1));
    assert!(!reversed(5, 0), "nothing beyond the selection");
    assert_eq!(
        buffer[(2, 0)].fg,
        ratatui::style::Color::Reset,
        "no colour needed"
    );
}

#[test]
fn a_multi_line_paste_leaves_a_receipt_and_grows_the_composer() {
    let mut a = app(120, 36);
    let block = lines(14);
    a.handle(Event::Paste(block.clone()), Duration::ZERO);
    assert_eq!(a.input.text(), block);
    let (title, all) = title_row(&mut a, 120, 36);
    assert!(all[title].contains("pasted 14 lines"), "{}", all[title]);
    assert_eq!(a.input.desired_height(120, 36), 12);
    press(&mut a, KeyCode::Char('x'));
    let (title, all) = title_row(&mut a, 120, 36);
    assert!(
        !all[title].contains("pasted"),
        "receipt clears on the next edit"
    );
    let mut b = app(120, 36);
    b.handle(Event::Paste("just one line".into()), Duration::ZERO);
    let (title, all) = title_row(&mut b, 120, 36);
    assert!(!all[title].contains("pasted"));
}

#[test]
fn an_oversized_paste_is_refused_with_the_limit_and_inserts_nothing() {
    let mut a = app(120, 36);
    a.input.apply(A::Insert("keep me".into())).unwrap();
    a.handle(Event::Paste("x\n".repeat(20_000)), Duration::ZERO);
    assert_eq!(a.input.text(), "keep me");
    let notice = a.notice.clone().unwrap();
    assert!(notice.contains("Paste refused"), "{notice}");
    assert!(notice.contains("32768"), "{notice}");
    assert!(notice.contains("Nothing was inserted"), "{notice}");
    assert!(a.input.paste_receipt().is_none());
}

#[test]
fn a_big_draft_sends_on_one_enter_with_no_confirmation() {
    let mut state = InputState::new();
    state.apply(A::Paste(lines(40))).unwrap();
    assert_eq!(state.apply(A::Submit).unwrap(), Some(lines(40)));
}

#[test]
fn composer_help_teaches_the_history_restore_key_and_the_title_matches_it() {
    use squad_tui::help::{HelpContext, bindings::BINDINGS};
    let row = BINDINGS
        .iter()
        .find(|b| b.context == Some(HelpContext::Composer) && b.key == "Esc")
        .expect("composer help lists Esc");
    assert!(row.description.contains("draft"));
    // The key strip also names it while a recalled entry is shown.
    let mut a = app(120, 36);
    a.input.apply(A::Insert("sent".into())).unwrap();
    a.input.accept_submission();
    press(&mut a, KeyCode::Up);
    assert_eq!(a.escape_action(Duration::ZERO).hint(), "Esc restore draft");
}
