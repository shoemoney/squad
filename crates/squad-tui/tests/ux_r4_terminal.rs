//! Round 4, package E: what the real terminals showed, pinned as tests.
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, style::Color, style::Modifier};
use squad_tui::{
    app::App,
    event_loop,
    fx::{
        TerminalCaps,
        palette::{LIGHT_BACKGROUND, TEXT_CONTRAST, contrast_ratio, to_rgb},
    },
    session::{FakeRoom, RoomPort as _},
    ui,
};
use std::{collections::BTreeMap, sync::Arc, time::Duration};
use tokio::sync::mpsc;

fn app(vars: &[(&str, &str)], size: (u16, u16)) -> App {
    let vars: BTreeMap<_, _> = vars.iter().copied().collect();
    let caps = TerminalCaps::resolve(|key| vars.get(key).map(|v| (*v).to_owned()), false, size.into()).unwrap();
    App::new(caps)
}
fn draw(app: &mut App, size: (u16, u16)) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    terminal.draw(|f| ui::render(app, f, Duration::ZERO)).unwrap();
    terminal.backend().buffer().clone()
}
fn key(code: KeyCode, mods: KeyModifiers) -> Event {
    Event::Key(KeyEvent::new(code, mods))
}

/// kitty rendered faint black on white at 1.6:1 (screenshot kitty-light--C-done, "idle W0 L0")
/// and the composer placeholder at 2.5:1. Faint is the terminal's blend, so a light frame
/// must not carry it at all; the quiet text gets a real grey that meets text contrast.
#[test]
fn light_frames_carry_no_faint_text_and_quiet_text_is_a_real_grey() {
    for term_vars in [
        vec![("TERM", "xterm-256color"), ("COLORTERM", "truecolor"), ("SQUAD_THEME", "light")],
        vec![("TERM", "xterm-256color"), ("SQUAD_THEME", "light")],
        vec![("TERM", "xterm"), ("SQUAD_THEME", "light")],
    ] {
        let mut app = app(&term_vars, (100, 30));
        let buffer = draw(&mut app, (100, 30));
        let faint: Vec<_> = buffer
            .content
            .iter()
            .filter(|c| c.modifier.contains(Modifier::DIM) && !c.symbol().trim().is_empty())
            .map(|c| c.symbol().to_owned())
            .collect();
        assert!(faint.is_empty(), "{term_vars:?}: faint cells {faint:?}");
        for cell in &buffer.content {
            if let Some(rgb) = to_rgb(cell.fg)
                && cell.symbol().chars().any(char::is_alphanumeric)
            {
                assert!(contrast_ratio(rgb, LIGHT_BACKGROUND) >= TEXT_CONTRAST, "{term_vars:?}: {:?}", cell.fg);
            }
        }
    }
}

/// Dark mono keeps faint: terminals with no colour have nothing else to say "quiet" with.
#[test]
fn dark_and_mono_frames_keep_faint_for_quiet_text() {
    for vars in [vec![("TERM", "xterm-256color"), ("COLORTERM", "truecolor")], vec![("TERM", "xterm"), ("NO_COLOR", "1")]] {
        let mut app = app(&vars, (100, 30));
        let buffer = draw(&mut app, (100, 30));
        assert!(buffer.content.iter().any(|c| c.modifier.contains(Modifier::DIM)), "{vars:?}");
    }
}

/// TERM=xterm on a dark background: Blue member 4 measured 2.23:1 (screenshot xterm-dark--C-done).
#[test]
fn ansi16_dark_never_emits_plain_blue_foreground() {
    let mut app = app(&[("TERM", "xterm"), ("SQUAD_THEME", "dark")], (100, 30));
    app.session.snapshot.context.roster = ["a", "b", "c", "d", "e", "f"]
        .map(|s| squad_protocol::Nick::new(s).unwrap())
        .to_vec();
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal.draw(|f| ui::render(&mut app, f, Duration::ZERO)).unwrap();
    let buffer = terminal.backend().buffer();
    assert!(buffer.content.iter().all(|c| c.fg != Color::Blue), "plain blue text on a dark terminal");
}

/// The app only *requested* a copy; with nothing writing it, the sentinel never reached the host
/// clipboard (kitty-clip run: `xclip -o` was empty). The loop must carry the OSC 52 request out.
#[tokio::test]
async fn a_copy_request_is_written_to_the_terminal() {
    let room = Arc::new(FakeRoom::new());
    let demo = room.start_demo();
    while room.state().await.context.records.is_empty() {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    demo.abort();
    let mut app = app(&[("SQUAD_FX", "off")], (100, 30));
    let (tx, mut rx) = mpsc::channel(8);
    for event in [
        key(KeyCode::F(6), KeyModifiers::NONE),
        key(KeyCode::Down, KeyModifiers::NONE),
        key(KeyCode::Char('y'), KeyModifiers::CONTROL),
        key(KeyCode::Char('c'), KeyModifiers::CONTROL),
    ] {
        tx.send(Ok(event)).await.unwrap();
    }
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    let mut out: Vec<u8> = Vec::new();
    event_loop::run_with_clipboard(&mut app, room, &mut terminal, &mut rx, &mut out).await.unwrap();
    let text = String::from_utf8_lossy(&out);
    assert!(text.starts_with("\x1b]52;c;") && text.ends_with('\x07'), "terminal output: {text:?}");
    assert!(app.take_copy().is_none(), "the request is consumed once written");
}

#[test]
fn a_failed_write_says_the_copy_did_not_happen() {
    struct Broken;
    impl std::io::Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut app = app(&[], (100, 30));
    app.pending_copy = Some(squad_tui::clipboard::CopyRequest { sequence: "x".into(), feedback: "f" });
    event_loop::deliver_copy(&mut app, &mut Broken);
    assert!(app.notice.as_deref().unwrap().contains("not confirmed"));
}

fn row_text(buffer: &Buffer, y: u16) -> String {
    (0..buffer.area.width).map(|x| buffer[(x, y)].symbol()).collect()
}

/// One frame style for every surface: rounded corners, a quiet rule-coloured border, and a title
/// set off from the corners by a space on each side. The old boxes were square, black on white
/// (kitty-light--01-first-run) and ran the title straight into the corner.
#[test]
fn panels_share_one_rounded_quiet_frame_in_every_theme() {
    for vars in [
        vec![("TERM", "xterm-256color"), ("COLORTERM", "truecolor"), ("SQUAD_THEME", "dark")],
        vec![("TERM", "xterm-256color"), ("COLORTERM", "truecolor"), ("SQUAD_THEME", "light")],
        vec![("TERM", "xterm"), ("SQUAD_THEME", "light")],
        vec![("TERM", "xterm"), ("NO_COLOR", "1")],
    ] {
        let mut app = app(&vars, (100, 30));
        let buffer = draw(&mut app, (100, 30));
        let top = (0..30).find(|y| row_text(&buffer, *y).contains(" Start here ")).expect("panel title");
        let line = row_text(&buffer, top);
        assert!(line.contains("╭ Start here ─"), "{vars:?}: {line}");
        let corner = (0..100).find(|x| buffer[(*x, top)].symbol() == "╭").unwrap();
        let cell = &buffer[(corner, top)];
        let quiet = squad_tui::theme::Theme::with_mode(app.fx.caps().color, app.fx.caps().theme).border();
        assert_eq!((cell.fg, cell.modifier), (quiet.fg.unwrap_or(Color::Reset), quiet.add_modifier), "{vars:?}: border is the rule role");
    }
}

/// The empty room's guide is a panel the height of its content, not a box that fills the whole
/// transcript (at 140x42 that was a 28-row empty frame).
#[test]
fn start_here_is_as_tall_as_its_content() {
    let mut app = app(&[("TERM", "xterm-256color"), ("SQUAD_FX", "off")], (140, 42));
    let buffer = draw(&mut app, (140, 42));
    let top = (0..42).find(|y| row_text(&buffer, *y).contains("Start here")).unwrap();
    let bottom = (top..42).find(|y| row_text(&buffer, *y).contains('╰')).unwrap();
    assert!(bottom - top <= 8, "panel spans {} rows", bottom - top + 1);
}

/// The too-small screen leads with its verdict in bold and the way out quietly; before it was one
/// undifferentiated paragraph.
#[test]
fn too_small_screen_has_a_bold_verdict_and_a_quiet_exit() {
    let mut app = app(&[("TERM", "xterm-256color")], (50, 14));
    let buffer = draw(&mut app, (50, 14));
    let verdict = (0..14).find(|y| row_text(&buffer, *y).starts_with("Terminal too small: 50×14. Required: 80×24.")).expect("verdict line");
    assert!(buffer[(0, verdict)].modifier.contains(Modifier::BOLD));
    let exit = (verdict..14).find(|y| row_text(&buffer, *y).starts_with("Ctrl+C: Exit")).expect("exit line");
    assert!(buffer[(0, exit)].modifier.contains(Modifier::DIM));
}

/// F6 moves the keys to the transcript but nothing on screen said so (kitty-dark--04b): only the
/// composer label went quiet. The transcript now carries a heavy bar down its gutter, bold even
/// where there is no colour, and the composer shows none.
#[test]
fn the_focused_pane_is_marked_in_every_theme() {
    for vars in [
        vec![("TERM", "xterm-256color"), ("COLORTERM", "truecolor"), ("SQUAD_THEME", "dark")],
        vec![("TERM", "xterm-256color"), ("COLORTERM", "truecolor"), ("SQUAD_THEME", "light")],
        vec![("TERM", "xterm"), ("SQUAD_THEME", "dark")],
        vec![("TERM", "xterm"), ("NO_COLOR", "1")],
    ] {
        let mut app = app(&vars, (100, 30));
        let bar_column = squad_tui::layout::layout(ratatui::layout::Rect::new(0, 0, 100, 30)).divider.x;
        let composer = draw(&mut app, (100, 30));
        assert_ne!(composer[(bar_column, 5)].symbol(), "┃", "{vars:?}: composer focus draws no bar");
        app.handle(key(KeyCode::F(6), KeyModifiers::NONE), Duration::ZERO);
        let transcript = draw(&mut app, (100, 30));
        let cell = &transcript[(bar_column, 5)];
        assert_eq!(cell.symbol(), "┃", "{vars:?}");
        assert!(cell.modifier.contains(Modifier::BOLD), "{vars:?}: visible without colour");
        if !vars.iter().any(|(k, _)| *k == "NO_COLOR") {
            assert_ne!(cell.fg, Color::Reset, "{vars:?}: accent colour");
        }
    }
}


fn pending_debate_plan(app: &mut App) {
    use squad_protocol::{DebateEstimate, DebateId, DebatePreflight, Nick, PendingPreflight, PlanId};
    app.session.snapshot.preflights = vec![PendingPreflight::Debate(DebatePreflight {
        judge_only: false,
        debate_id: DebateId::new(),
        plan_id: PlanId::new(),
        expires_at: std::time::SystemTime::now().into(),
        estimate: DebateEstimate { estimated_usd: 1.0, reserved_usd: 1.0, remaining_usd: 10.0, model_calls: 1 },
        judge_model: None,
        warning: None,
        confirmation_required: true,
        debaters: [Nick::new("a").unwrap(), Nick::new("b").unwrap()],
        rounds: 1,
        judge_requested: true,
        opening_round_required: true,
    })];
}

/// The confirm panel names its keys, and the status area under it said "Admission pending · Y
/// Confirm · N Cancel" again, plus a stray "Esc close" (kitty-light--07-preflight-confirm).
#[test]
fn the_preflight_panel_is_the_only_place_that_asks_for_y_or_n() {
    let mut app = app(&[("TERM", "xterm-256color")], (100, 30));
    pending_debate_plan(&mut app);
    app.notice = Some("Admission pending · Y Confirm · N Cancel".into());
    let buffer = draw(&mut app, (100, 30));
    let screen: String = (0..30).map(|y| row_text(&buffer, y) + "\n").collect();
    assert_eq!(screen.matches("Y Confirm").count(), 1, "{screen}");
    assert!(!screen.contains("Admission pending"), "{screen}");
}

mod split_background_reply {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers as M};
    use squad_tui::terminal::{BackgroundReplies, LATE_REPLY_WINDOW};
    use std::time::{Duration, Instant};

    fn key(code: KeyCode, mods: M) -> Event {
        Event::Key(KeyEvent::new(code, mods))
    }
    fn chars(text: &str) -> Vec<Event> {
        text.chars().map(|c| key(KeyCode::Char(c), M::NONE)).collect()
    }
    fn feed(filter: &mut BackgroundReplies, events: Vec<Event>) -> Vec<Event> {
        events.into_iter().flat_map(|e| filter.push(e)).collect()
    }
    /// `ESC ] 11 ; rgb:ffff/ff`, a pause past the hold, then `ff/ffff` and BEL: tmux repro from
    /// the macOS test. The tail used to land in the composer as `ff/ffff`.
    fn split_reply(filter: &mut BackgroundReplies) -> Vec<Event> {
        let mut out = feed(filter, vec![key(KeyCode::Char(']'), M::ALT)]);
        out.extend(feed(filter, chars("11;rgb:ffff/ff")));
        out.extend(filter.expire_at(Instant::now() + Duration::from_millis(600)));
        out
    }

    #[test]
    fn the_late_tail_of_a_split_reply_never_reaches_the_composer() {
        let mut filter = BackgroundReplies::default();
        assert!(split_reply(&mut filter).is_empty());
        let mut out = feed(&mut filter, chars("ff/ffff"));
        out.extend(filter.push(key(KeyCode::Char('g'), M::CONTROL)));
        assert!(out.is_empty(), "leaked {out:?}");
        assert_eq!(feed(&mut filter, chars("hello")), chars("hello"), "typing after the BEL is the user's");
    }

    #[test]
    fn an_st_terminated_tail_is_discarded_too() {
        let mut filter = BackgroundReplies::default();
        split_reply(&mut filter);
        let mut out = feed(&mut filter, chars("ff/ffff"));
        out.extend(filter.push(key(KeyCode::Char('\\'), M::ALT)));
        assert!(out.is_empty(), "leaked {out:?}");
    }

    #[test]
    fn a_character_that_cannot_be_part_of_the_reply_ends_the_discarding_and_is_the_users() {
        let mut filter = BackgroundReplies::default();
        split_reply(&mut filter);
        assert!(feed(&mut filter, chars("ff")).is_empty(), "still the tail");
        assert_eq!(feed(&mut filter, chars("xyz")), chars("xyz"));
        assert_eq!(feed(&mut filter, chars("fab")), chars("fab"), "hex typing is the user's again once the window ended");
    }

    #[test]
    fn nothing_is_discarded_forever() {
        let mut filter = BackgroundReplies::default();
        let start = Instant::now();
        split_reply(&mut filter);
        // Inside the window hex is still the reply's tail; after it, hex is the user's typing.
        assert!(filter.push_at(key(KeyCode::Char('a'), M::NONE), start + Duration::from_secs(1)).is_empty());
        let after = start + Duration::from_millis(600) + LATE_REPLY_WINDOW + Duration::from_millis(50);
        assert_eq!(filter.push_at(key(KeyCode::Char('a'), M::NONE), after), chars("a"));
    }

    #[test]
    fn a_users_own_alt_bracket_then_typing_is_still_replayed_intact() {
        let mut filter = BackgroundReplies::default();
        let mut typed = vec![key(KeyCode::Char(']'), M::ALT)];
        typed.extend(chars("hello"));
        assert_eq!(feed(&mut filter, typed.clone()), typed);
        // ...and a user key held and timed out is replayed, never mistaken for a reply tail.
        assert!(filter.push(key(KeyCode::Char(']'), M::ALT)).is_empty());
        assert_eq!(filter.expire_at(Instant::now() + Duration::from_secs(1)), vec![key(KeyCode::Char(']'), M::ALT)]);
        assert_eq!(feed(&mut filter, chars("abc")), chars("abc"));
    }
}

/// The same split reply through the whole app: the composer stays empty, then takes real typing.
#[test]
fn a_split_background_reply_leaves_the_composer_empty() {
    let mut app = app(&[("TERM", "xterm-256color")], (100, 30));
    let mut press = |app: &mut App, code, mods| app.handle(key(code, mods), Duration::from_secs(5));
    press(&mut app, KeyCode::Char(']'), KeyModifiers::ALT);
    for c in "11;rgb:ffff/ff".chars() {
        press(&mut app, KeyCode::Char(c), KeyModifiers::NONE);
    }
    std::thread::sleep(Duration::from_millis(300));
    app.expire(Duration::from_secs(5));
    for c in "ff/ffff".chars() {
        press(&mut app, KeyCode::Char(c), KeyModifiers::NONE);
    }
    press(&mut app, KeyCode::Char('g'), KeyModifiers::CONTROL);
    assert_eq!(app.input.text(), "", "reply tail leaked into the composer");
    press(&mut app, KeyCode::Char('o'), KeyModifiers::NONE);
    press(&mut app, KeyCode::Char('k'), KeyModifiers::NONE);
    assert_eq!(app.input.text(), "ok");
}
