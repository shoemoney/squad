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
    let caps = TerminalCaps::resolve(
        |key| vars.get(key).map(|v| (*v).to_owned()),
        false,
        size.into(),
    )
    .unwrap();
    App::new(caps)
}
fn draw(app: &mut App, size: (u16, u16)) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|f| ui::render(app, f, Duration::ZERO))
        .unwrap();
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
        vec![
            ("TERM", "xterm-256color"),
            ("COLORTERM", "truecolor"),
            ("SQUAD_THEME", "light"),
        ],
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
        for (index, cell) in buffer.content.iter().enumerate() {
            if let Some(rgb) = to_rgb(cell.fg)
                && cell.symbol().chars().any(char::is_alphanumeric)
            {
                assert!(
                    contrast_ratio(rgb, LIGHT_BACKGROUND) >= TEXT_CONTRAST,
                    "{term_vars:?}: {cell:?}, row {}",
                    row_text(&buffer, (index / 100) as u16)
                );
            }
        }
    }
}

/// Colored quiet text uses a fixed readable pair; mono keeps its inherited pair
/// and non-color emphasis instead of depending on a terminal's color blend.
#[test]
fn dark_frames_use_explicit_quiet_text_and_mono_keeps_faint() {
    for vars in [
        vec![("TERM", "xterm-256color"), ("COLORTERM", "truecolor")],
        vec![("TERM", "xterm"), ("NO_COLOR", "1")],
    ] {
        let mut app = app(&vars, (100, 30));
        let buffer = draw(&mut app, (100, 30));
        if app.theme.is_mono() {
            assert!(
                buffer
                    .content
                    .iter()
                    .any(|c| c.modifier.contains(Modifier::DIM)),
                "{vars:?}"
            );
            assert!(
                buffer
                    .content
                    .iter()
                    .all(|c| (c.fg, c.bg) == (Color::Reset, Color::Reset))
            );
        } else {
            let quiet = app.theme.quiet_chrome().fg.unwrap();
            assert_ne!(quiet, app.theme.body().fg.unwrap());
            assert!(
                buffer
                    .content
                    .iter()
                    .any(|c| c.fg == quiet && c.symbol().chars().any(char::is_alphanumeric))
            );
            for cell in &buffer.content {
                assert!(!cell.modifier.contains(Modifier::DIM), "{vars:?}: {cell:?}");
                assert!(matches!(cell.fg, Color::Rgb(..)) && matches!(cell.bg, Color::Rgb(..)));
                if cell.symbol().chars().any(char::is_alphanumeric) {
                    assert!(
                        contrast_ratio(to_rgb(cell.fg).unwrap(), to_rgb(cell.bg).unwrap())
                            >= TEXT_CONTRAST,
                        "{vars:?}: {cell:?}"
                    );
                }
            }
        }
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
    terminal
        .draw(|f| ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    let buffer = terminal.backend().buffer();
    assert!(
        buffer.content.iter().all(|c| c.fg != Color::Blue),
        "plain blue text on a dark terminal"
    );
}

/// The app only *requested* a copy; with nothing writing it, the sentinel never reached the host
/// clipboard (kitty-clip run: `xclip -o` was empty). The loop must carry the OSC 52 request out.
#[tokio::test]
async fn a_copy_request_is_written_to_the_terminal() {
    let room = Arc::new(FakeRoom::new());
    let demo = room.start_demo();
    squad_test_support::timeout(
        Duration::from_secs(15),
        "ux_r4_terminal.rs::a_copy_request_is_written_to_the_terminal demo records",
        async {
            while room.state().await.context.records.is_empty() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        },
    )
    .await
    .unwrap();
    demo.abort();
    let mut app = app(&[("SQUAD_FX", "off")], (100, 30));
    let (tx, mut rx) = mpsc::channel(8);
    for event in [
        key(KeyCode::F(6), KeyModifiers::NONE),
        key(KeyCode::Down, KeyModifiers::NONE),
        key(KeyCode::Char('y'), KeyModifiers::CONTROL),
    ] {
        tx.send(Ok(event)).await.unwrap();
    }
    drop(tx); // EOF ends this copy-only fixture; Ctrl+C now cancels active work.
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    let mut out: Vec<u8> = Vec::new();
    event_loop::run_with_clipboard(&mut app, room, &mut terminal, &mut rx, &mut out)
        .await
        .unwrap();
    let text = String::from_utf8_lossy(&out);
    assert!(
        text.starts_with("\x1b]52;c;") && text.ends_with('\x07'),
        "terminal output: {text:?}"
    );
    assert!(
        app.take_copy().is_none(),
        "the request is consumed once written"
    );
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
    app.pending_copy = Some(squad_tui::clipboard::CopyRequest {
        sequence: "x".into(),
        feedback: "f",
        text: "x".into(),
    });
    event_loop::deliver_copy(&mut app, &mut Broken);
    assert!(app.notice.as_deref().unwrap().contains("not confirmed"));
}

fn row_text(buffer: &Buffer, y: u16) -> String {
    (0..buffer.area.width)
        .map(|x| buffer[(x, y)].symbol())
        .collect()
}

/// One frame style for every surface: rounded corners, a quiet rule-coloured border, and a title
/// set off from the corners by a space on each side. The old boxes were square, black on white
/// (kitty-light--01-first-run) and ran the title straight into the corner.
#[test]
fn panels_share_one_rounded_quiet_frame_in_every_theme() {
    for vars in [
        vec![
            ("TERM", "xterm-256color"),
            ("COLORTERM", "truecolor"),
            ("SQUAD_THEME", "dark"),
        ],
        vec![
            ("TERM", "xterm-256color"),
            ("COLORTERM", "truecolor"),
            ("SQUAD_THEME", "light"),
        ],
        vec![("TERM", "xterm"), ("SQUAD_THEME", "light")],
        vec![("TERM", "xterm"), ("NO_COLOR", "1")],
    ] {
        let mut app = app(&vars, (100, 30));
        let buffer = draw(&mut app, (100, 30));
        let top = (0..30)
            .find(|y| row_text(&buffer, *y).contains(" Start here "))
            .expect("panel title");
        let line = row_text(&buffer, top);
        assert!(line.contains("╭ Start here ─"), "{vars:?}: {line}");
        let corner = (0..100)
            .find(|x| buffer[(*x, top)].symbol() == "╭")
            .unwrap();
        let cell = &buffer[(corner, top)];
        let quiet =
            squad_tui::theme::Theme::with_mode(app.fx.caps().color, app.fx.caps().theme).border();
        assert_eq!(
            (cell.fg, cell.modifier),
            (quiet.fg.unwrap_or(Color::Reset), quiet.add_modifier),
            "{vars:?}: border is the rule role"
        );
    }
}

/// The empty room's guide is a panel the height of its content, not a box that fills the whole
/// transcript (at 140x42 that was a 28-row empty frame).
#[test]
fn start_here_is_as_tall_as_its_content() {
    let mut app = app(
        &[("TERM", "xterm-256color"), ("SQUAD_FX", "off")],
        (140, 42),
    );
    let buffer = draw(&mut app, (140, 42));
    let top = (0..42)
        .find(|y| row_text(&buffer, *y).contains("Start here"))
        .unwrap();
    let bottom = (top..42)
        .find(|y| row_text(&buffer, *y).contains('╰'))
        .unwrap();
    assert!(bottom - top <= 8, "panel spans {} rows", bottom - top + 1);
}

/// The too-small screen is one bold, centred sentence: the size needed, the size had, the way out.
#[test]
fn too_small_screen_centres_recovery_and_marks_the_default_action() {
    let mut app = app(&[("TERM", "xterm-256color")], (50, 14));
    let buffer = draw(&mut app, (50, 14));
    let text: String = (0..14)
        .map(|y| row_text(&buffer, y).trim().to_owned())
        .filter(|row| !row.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(
        text,
        "Terminal too small: needs 80×24, has 50×14. Resize to continue, or Ctrl+C to quit. > Ctrl+C: Quit"
    );
    let default = (0..14)
        .find(|y| row_text(&buffer, *y).contains("> Ctrl+C: Quit"))
        .unwrap();
    // Final composition resolves reverse video to the theme's explicit pair.
    let selected = app.theme.palette.selection().expect("color selection pair");
    for x in 0..buffer.area.width {
        let cell = &buffer[(x, default)];
        assert_eq!((cell.fg, cell.bg), selected, "selected row column {x}");
    }
    let rows: Vec<u16> = (0..14)
        .filter(|y| !row_text(&buffer, *y).trim().is_empty())
        .collect();
    assert!(rows.len() <= 3, "{rows:?}");
    assert!(
        rows[0] >= 4 && *rows.last().unwrap() <= 10,
        "centred vertically: {rows:?}"
    );
    for y in rows {
        let line = row_text(&buffer, y);
        let lead = line.len() - line.trim_start().len();
        let trail = line.len() - line.trim_end().len();
        assert!(lead.abs_diff(trail) <= 1, "centred horizontally: {line:?}");
        let x = lead as u16;
        assert!(buffer[(x, y)].modifier.contains(Modifier::BOLD));
    }
}

/// F6 moves the keys to the transcript but nothing on screen said so (kitty-dark--04b): only the
/// composer label went quiet. The transcript now carries a heavy bar down its gutter, bold even
/// where there is no colour, and the composer shows none.
#[test]
fn the_focused_pane_is_marked_in_every_theme() {
    for vars in [
        vec![
            ("TERM", "xterm-256color"),
            ("COLORTERM", "truecolor"),
            ("SQUAD_THEME", "dark"),
        ],
        vec![
            ("TERM", "xterm-256color"),
            ("COLORTERM", "truecolor"),
            ("SQUAD_THEME", "light"),
        ],
        vec![("TERM", "xterm"), ("SQUAD_THEME", "dark")],
        vec![("TERM", "xterm"), ("NO_COLOR", "1")],
    ] {
        let mut app = app(&vars, (100, 30));
        let bar_column = squad_tui::layout::layout(ratatui::layout::Rect::new(0, 0, 100, 30))
            .divider
            .x;
        let composer = draw(&mut app, (100, 30));
        assert_ne!(
            composer[(bar_column, 5)].symbol(),
            "┃",
            "{vars:?}: composer focus draws no bar"
        );
        app.handle(key(KeyCode::F(6), KeyModifiers::NONE), Duration::ZERO);
        let transcript = draw(&mut app, (100, 30));
        let cell = &transcript[(bar_column, 5)];
        assert_eq!(cell.symbol(), "┃", "{vars:?}");
        assert!(
            cell.modifier.contains(Modifier::BOLD),
            "{vars:?}: visible without colour"
        );
        if !vars.iter().any(|(k, _)| *k == "NO_COLOR") {
            assert_ne!(cell.fg, Color::Reset, "{vars:?}: accent colour");
        }
    }
}

fn pending_debate_plan(app: &mut App) {
    use squad_protocol::{
        DebateEstimate, DebateId, DebatePreflight, Nick, PendingPreflight, PlanId,
    };
    app.session.snapshot.preflights = vec![PendingPreflight::Debate(DebatePreflight {
        judge_only: false,
        debate_id: DebateId::new(),
        plan_id: PlanId::new(),
        expires_at: std::time::SystemTime::now().into(),
        estimate: DebateEstimate {
            estimated_usd: 1.0,
            reserved_usd: 1.0,
            remaining_usd: 10.0,
            model_calls: 1,
        },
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
    assert_eq!(
        screen.matches("Y Run").count() + screen.matches("Enter/Y: Run").count(),
        1,
        "{screen}"
    );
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
        text.chars()
            .map(|c| key(KeyCode::Char(c), M::NONE))
            .collect()
    }
    fn feed(filter: &mut BackgroundReplies, events: Vec<Event>, now: Instant) -> Vec<Event> {
        events
            .into_iter()
            .flat_map(|e| filter.push_at(e, now))
            .collect()
    }
    /// Keep every event on the same supplied clock: scheduler delays must not become
    /// gaps between bytes of this synthetic terminal reply.
    fn split_reply(filter: &mut BackgroundReplies, start: Instant) -> Vec<Event> {
        let mut out = feed(filter, vec![key(KeyCode::Char(']'), M::ALT)], start);
        out.extend(feed(filter, chars("11;rgb:ffff/ff"), start));
        out.extend(filter.expire_at(start + Duration::from_millis(600)));
        out
    }

    #[test]
    fn the_late_tail_of_a_split_reply_never_reaches_the_composer() {
        let start = Instant::now();
        let mut filter = BackgroundReplies::default();
        assert!(split_reply(&mut filter, start).is_empty());
        let tail = start + Duration::from_millis(601);
        let mut out = feed(&mut filter, chars("ff/ffff"), tail);
        out.extend(filter.push_at(key(KeyCode::Char('g'), M::CONTROL), tail));
        assert!(out.is_empty(), "leaked {out:?}");
        assert_eq!(
            feed(&mut filter, chars("hello"), tail + Duration::from_millis(1)),
            chars("hello"),
            "typing after the BEL is the user's"
        );
    }

    #[test]
    fn an_st_terminated_tail_is_discarded_too() {
        let start = Instant::now();
        let mut filter = BackgroundReplies::default();
        split_reply(&mut filter, start);
        let tail = start + Duration::from_millis(601);
        let mut out = feed(&mut filter, chars("ff/ffff"), tail);
        out.extend(filter.push_at(key(KeyCode::Char('\\'), M::ALT), tail));
        assert!(out.is_empty(), "leaked {out:?}");
        assert_eq!(
            feed(&mut filter, chars("hello"), tail + Duration::from_millis(1)),
            chars("hello")
        );
    }

    #[test]
    fn a_character_that_cannot_be_part_of_the_reply_ends_the_discarding_and_is_the_users() {
        let start = Instant::now();
        let mut filter = BackgroundReplies::default();
        split_reply(&mut filter, start);
        let tail = start + Duration::from_millis(601);
        assert!(
            feed(&mut filter, chars("ff"), tail).is_empty(),
            "still the tail"
        );
        assert_eq!(
            feed(&mut filter, chars("xyz"), tail + Duration::from_millis(1)),
            chars("xyz")
        );
        assert_eq!(
            feed(&mut filter, chars("fab"), tail + Duration::from_millis(2)),
            chars("fab"),
            "hex typing is the user's again once the window ended"
        );
    }

    #[test]
    fn nothing_is_discarded_forever() {
        let start = Instant::now();
        let mut filter = BackgroundReplies::default();
        split_reply(&mut filter, start);
        assert!(
            filter
                .push_at(
                    key(KeyCode::Char('a'), M::NONE),
                    start + Duration::from_secs(1)
                )
                .is_empty()
        );
        let expiry = start + Duration::from_millis(600) + LATE_REPLY_WINDOW;
        assert!(
            filter
                .push_at(
                    key(KeyCode::Char('a'), M::NONE),
                    expiry - Duration::from_nanos(1)
                )
                .is_empty()
        );
        assert_eq!(
            filter.push_at(key(KeyCode::Char('a'), M::NONE), expiry),
            chars("a")
        );
        let after = expiry + Duration::from_millis(50);
        assert_eq!(
            filter.push_at(key(KeyCode::Char('a'), M::NONE), after),
            chars("a")
        );
    }

    #[test]
    fn a_users_own_alt_bracket_then_typing_is_still_replayed_intact() {
        let start = Instant::now();
        let mut filter = BackgroundReplies::default();
        let mut typed = vec![key(KeyCode::Char(']'), M::ALT)];
        typed.extend(chars("hello"));
        assert_eq!(feed(&mut filter, typed.clone(), start), typed);
        assert!(
            filter
                .push_at(key(KeyCode::Char(']'), M::ALT), start)
                .is_empty()
        );
        assert_eq!(
            filter.expire_at(start + Duration::from_secs(1)),
            vec![key(KeyCode::Char(']'), M::ALT)]
        );
        assert_eq!(
            feed(
                &mut filter,
                chars("abc"),
                start + Duration::from_millis(1001)
            ),
            chars("abc")
        );
    }
}

/// The same split reply through the whole app: the composer stays empty, then takes real typing.
#[test]
fn a_split_background_reply_leaves_the_composer_empty() {
    let mut app = app(&[("TERM", "xterm-256color")], (100, 30));
    let press = |app: &mut App, code, mods| app.handle(key(code, mods), Duration::from_secs(5));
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

mod local_clipboard {
    use squad_tui::clipboard::{LocalTool, copy_with, select_local_tool};
    use std::{os::unix::fs::PermissionsExt, path::Path, time::Duration};

    /// An executable named `name` in `dir`, whose body is the shell script `body`.
    fn fake(dir: &Path, name: &str, body: &str) {
        let path = dir.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    fn env<'a>(
        path: &'a Path,
        extra: &'a [(&'a str, &'a str)],
    ) -> impl Fn(&str) -> Option<String> + 'a {
        move |key| {
            if key == "PATH" {
                return Some(path.display().to_string());
            }
            extra
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| (*v).to_owned())
        }
    }
    fn picked(dir: &Path, os: &str, extra: &[(&str, &str)]) -> Option<String> {
        select_local_tool(&env(dir, extra), os).map(|tool| tool.name.to_owned())
    }

    #[test]
    fn macos_uses_pbcopy() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "pbcopy", "cat >/dev/null");
        assert_eq!(picked(dir.path(), "macos", &[]).as_deref(), Some("pbcopy"));
        let empty = tempfile::tempdir().unwrap();
        assert_eq!(
            picked(empty.path(), "macos", &[]),
            None,
            "no pbcopy: OSC 52"
        );
    }

    #[test]
    fn linux_prefers_wayland_then_xclip_then_xsel() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["wl-copy", "xclip", "xsel"] {
            fake(dir.path(), name, "cat >/dev/null");
        }
        assert_eq!(
            picked(
                dir.path(),
                "linux",
                &[("WAYLAND_DISPLAY", "wayland-0"), ("DISPLAY", ":0")]
            )
            .as_deref(),
            Some("wl-copy")
        );
        assert_eq!(
            picked(dir.path(), "linux", &[("DISPLAY", ":0")]).as_deref(),
            Some("xclip")
        );
        std::fs::remove_file(dir.path().join("xclip")).unwrap();
        assert_eq!(
            picked(dir.path(), "linux", &[("DISPLAY", ":0")]).as_deref(),
            Some("xsel")
        );
        assert_eq!(
            picked(dir.path(), "linux", &[]),
            None,
            "no display: nothing to talk to"
        );
        // Wayland without wl-copy still has XWayland's DISPLAY.
        std::fs::remove_file(dir.path().join("wl-copy")).unwrap();
        assert_eq!(
            picked(
                dir.path(),
                "linux",
                &[("WAYLAND_DISPLAY", "wayland-0"), ("DISPLAY", ":0")]
            )
            .as_deref(),
            Some("xsel")
        );
    }

    #[test]
    fn over_ssh_the_clipboard_is_the_other_machines_so_osc52_is_used() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "pbcopy", "cat >/dev/null");
        fake(dir.path(), "xclip", "cat >/dev/null");
        for var in ["SSH_TTY", "SSH_CONNECTION"] {
            assert_eq!(
                picked(dir.path(), "macos", &[(var, "/dev/pts/3")]),
                None,
                "{var}"
            );
            assert_eq!(
                picked(dir.path(), "linux", &[("DISPLAY", ":0"), (var, "x")]),
                None,
                "{var}"
            );
        }
        assert!(
            picked(dir.path(), "macos", &[("SSH_TTY", "")]).is_some(),
            "an empty value is not a session"
        );
        assert_eq!(picked(dir.path(), "windows", &[]), None);
    }

    #[test]
    fn the_text_reaches_the_tool_on_stdin_and_success_means_exit_zero() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("captured");
        fake(dir.path(), "xclip", &format!("cat > '{}'", out.display()));
        let tool = select_local_tool(&env(dir.path(), &[("DISPLAY", ":0")]), "linux").unwrap();
        copy_with(
            &tool,
            "synthetic sentinel\nsecond line",
            Duration::from_secs(5),
        )
        .unwrap();
        assert_eq!(
            std::fs::read_to_string(out).unwrap(),
            "synthetic sentinel\nsecond line"
        );
    }

    #[test]
    fn a_failing_or_missing_tool_is_reported_not_called_copied() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "xclip", "cat >/dev/null; exit 3");
        let tool = select_local_tool(&env(dir.path(), &[("DISPLAY", ":0")]), "linux").unwrap();
        assert_eq!(
            copy_with(&tool, "x", Duration::from_secs(5)).unwrap_err(),
            "xclip exited with 3"
        );
        let gone = LocalTool {
            name: "xclip",
            program: dir.path().join("nope"),
            args: &[],
        };
        assert!(
            copy_with(&gone, "x", Duration::from_secs(5))
                .unwrap_err()
                .contains("did not start")
        );
    }

    #[test]
    fn a_temporarily_busy_executable_starts_when_its_writer_closes() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "xclip", "cat >/dev/null");
        let tool = select_local_tool(&env(dir.path(), &[("DISPLAY", ":0")]), "linux").unwrap();
        let writer = std::fs::OpenOptions::new()
            .write(true)
            .open(&tool.program)
            .unwrap();
        let closer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(30));
            drop(writer);
        });
        let result = copy_with(&tool, "copied after launch", Duration::from_secs(1));
        closer.join().unwrap();
        assert_eq!(result, Ok(()));
    }

    #[test]
    fn a_tool_that_hangs_is_given_up_on_and_never_blocks_for_long() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "xclip", "sleep 30");
        let tool = select_local_tool(&env(dir.path(), &[("DISPLAY", ":0")]), "linux").unwrap();
        let started = std::time::Instant::now();
        let error = copy_with(&tool, "x", Duration::from_millis(200)).unwrap_err();
        assert_eq!(error, "xclip timed out");
        assert!(started.elapsed() < Duration::from_secs(3));
    }
}

mod copy_through_the_loop {
    use super::*;
    use squad_tui::clipboard::LocalTool;
    use std::os::unix::fs::PermissionsExt;

    fn tool_script(dir: &std::path::Path, body: &str) -> LocalTool {
        let path = dir.join("xclip");
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        LocalTool {
            name: "xclip",
            program: path,
            args: &[],
        }
    }
    async fn copy_a_reply(tool: Option<LocalTool>) -> (App, Vec<u8>) {
        let room = Arc::new(FakeRoom::new());
        let demo = room.start_demo();
        squad_test_support::timeout(
            Duration::from_secs(15),
            "ux_r4_terminal.rs::copy_a_reply demo records",
            async {
                while room.state().await.context.records.is_empty() {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            },
        )
        .await
        .unwrap();
        demo.abort();
        let mut app = app(&[("SQUAD_FX", "off")], (100, 30));
        let (tx, mut rx) = mpsc::channel(8);
        for event in [
            key(KeyCode::F(6), KeyModifiers::NONE),
            key(KeyCode::Down, KeyModifiers::NONE),
            key(KeyCode::Char('y'), KeyModifiers::CONTROL),
        ] {
            tx.send(Ok(event)).await.unwrap();
        }
        // Leave time for the asynchronous tool report, then close fixture input.
        // Ctrl+C intentionally replaces the copy notice with work cancellation.
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(600)).await;
            drop(tx);
        });
        let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let mut out = Vec::new();
        event_loop::run_with(
            &mut app,
            room,
            &mut terminal,
            &mut rx,
            &mut out,
            tool.as_ref(),
            std::future::pending(),
        )
        .await
        .unwrap();
        (app, out)
    }

    /// Terminal.app ignores OSC 52 (a macOS test: Ctrl+Y never changed the clipboard). With a local
    /// tool the text goes to it, "Copied" is said only after exit 0, and no OSC 52 is written.
    #[tokio::test]
    async fn a_working_tool_gets_the_text_and_the_notice_says_copied() {
        let dir = tempfile::tempdir().unwrap();
        let captured = dir.path().join("captured");
        let tool = tool_script(dir.path(), &format!("cat > '{}'", captured.display()));
        let (app, out) = copy_a_reply(Some(tool)).await;
        let notice = app.notice.clone().unwrap_or_default();
        assert!(
            notice.starts_with("Copied ") && notice.contains("(xclip)"),
            "{notice}"
        );
        assert!(!std::fs::read_to_string(&captured).unwrap().is_empty());
        assert!(
            out.is_empty(),
            "no OSC 52 when the tool did the job: {out:?}"
        );
    }

    #[tokio::test]
    async fn a_failing_tool_falls_back_to_osc52_and_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let tool = tool_script(dir.path(), "cat >/dev/null; exit 1");
        let (app, out) = copy_a_reply(Some(tool)).await;
        let notice = app.notice.clone().unwrap_or_default();
        assert!(
            notice.contains("xclip exited with 1") && notice.contains("not confirmed"),
            "{notice}"
        );
        assert!(!notice.starts_with("Copied"), "{notice}");
        assert!(
            String::from_utf8_lossy(&out).starts_with("\x1b]52;c;"),
            "{out:?}"
        );
    }
}

/// A signal ends the loop through the ordinary quit (the room shuts down, work in flight is
/// aborted) and reports which one, so the caller can leave with 128 + signal.
#[tokio::test]
async fn a_signal_ends_the_loop_through_the_normal_quit_and_is_reported() {
    let mut app = app(&[("SQUAD_FX", "off")], (100, 30));
    app.composed.started = true;
    let (_tx, mut rx) = mpsc::channel::<std::io::Result<Event>>(8);
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    let mut out = Vec::new();
    let signalled = event_loop::run_with(
        &mut app,
        Arc::new(FakeRoom::new()),
        &mut terminal,
        &mut rx,
        &mut out,
        None,
        async {
            tokio::time::sleep(Duration::from_millis(50)).await;
            15
        },
    )
    .await
    .unwrap();
    assert_eq!(signalled, Some(15));
    assert!(app.quit, "left through the quit path");
}

#[cfg(unix)]
mod terminal_restoration {
    use std::{
        io,
        sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        },
        time::Duration,
    };
    use tokio::sync::mpsc;

    /// Run `child` (an ignored test in this binary) on a real PTY, optionally send it a signal once
    /// it says it is ready, and check what the terminal was left with.
    const DRIVER: &str = r#"
import errno, fcntl, os, pty, select, signal, struct, subprocess, sys, termios, time
exe, child_name, signame, expect_status, expect_text, multiplier = sys.argv[1:7]
master, slave = pty.openpty()
fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 100, 0, 0))
before = termios.tcgetattr(slave)
def setup():
    os.setsid()
    fcntl.ioctl(0, termios.TIOCSCTTY, 0)
child = subprocess.Popen([exe, "--ignored", "--exact", child_name, "--nocapture"],
    stdin=slave, stdout=slave, stderr=slave,
    env=dict(os.environ, TERM="xterm-256color", NO_COLOR="", COLORTERM=""), preexec_fn=setup)
out = bytearray()
os.set_blocking(master, False)
def pump(t):
    if not select.select([master], [], [], t)[0]:
        return
    try:
        out.extend(os.read(master, 65536))
    except (BlockingIOError, OSError) as e:
        if isinstance(e, OSError) and e.errno not in (errno.EIO, errno.ENXIO):
            raise
deadline = time.monotonic() + 40 * int(multiplier)
try:
    while b"PTY_READY" not in out:
        assert time.monotonic() < deadline and child.poll() is None, ("never ready", bytes(out[-2000:]))
        pump(0.1)
    if signame != "none":
        os.kill(child.pid, getattr(signal, signame))
    while child.poll() is None and time.monotonic() < deadline:
        pump(0.05)
    for _ in range(20):
        pump(0.05)
    assert child.poll() is not None, ("child did not exit", bytes(out[-2000:]))
    assert child.returncode == int(expect_status), ("exit status", child.returncode, bytes(out[-1500:]))
    for seq in [b"\x1b[?1049l", b"\x1b[?2004l", b"\x1b[?1006l", b"\x1b[?25h"]:
        assert seq in out, ("terminal not restored: missing", seq, bytes(out[-1500:]))
    assert termios.tcgetattr(master) == before, "raw mode was left on"
    if expect_text != "-":
        assert out.rindex(expect_text.encode()) > out.rindex(b"\x1b[?1049l"), "message printed on the alternate screen"
finally:
    os.close(master); os.close(slave)
    if child.poll() is None:
        try: os.killpg(child.pid, signal.SIGKILL)
        except (ProcessLookupError, PermissionError): pass
        child.wait(timeout=2)
"#;

    fn drive(child: &str, signal: &str, status: i32, text: &str) {
        let result = std::process::Command::new("python3")
            .arg("-c")
            .arg(DRIVER)
            .arg(std::env::current_exe().unwrap())
            .args([child, signal, &status.to_string(), text])
            .arg(squad_test_support::multiplier().to_string())
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{signal}: {}\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }

    #[test]
    fn sigterm_restores_the_terminal_and_exits_143() {
        drive("terminal_restoration::pty_room_child", "SIGTERM", 143, "-");
    }
    #[test]
    fn sighup_restores_the_terminal_and_exits_129() {
        drive("terminal_restoration::pty_room_child", "SIGHUP", 129, "-");
    }
    #[test]
    fn sigquit_restores_the_terminal_and_exits_131() {
        drive("terminal_restoration::pty_room_child", "SIGQUIT", 131, "-");
    }
    #[test]
    fn sigint_restores_the_terminal_and_exits_130() {
        drive("terminal_restoration::pty_room_child", "SIGINT", 130, "-");
    }
    #[test]
    fn a_signal_before_the_event_loop_starts_still_restores_the_terminal() {
        drive(
            "terminal_restoration::pty_startup_child",
            "SIGTERM",
            143,
            "-",
        );
    }
    #[test]
    fn a_signal_during_the_startup_screen_restores_the_terminal_with_no_runtime_yet() {
        // The binary takes the terminal before it builds its async runtime.
        drive(
            "terminal_restoration::pty_startup_child_without_a_runtime",
            "SIGTERM",
            143,
            "-",
        );
    }
    #[test]
    fn a_panic_restores_the_terminal_before_its_message_is_printed() {
        drive(
            "terminal_restoration::pty_panic_child",
            "none",
            101,
            "PTY_PANIC_MESSAGE",
        );
    }

    fn announce_ready_soon() {
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(500));
            println!("PTY_READY");
        });
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[ignore = "PTY child, driven by the terminal_restoration tests"]
    async fn pty_room_child() {
        use squad_tui::{
            app::App, event_loop, fx::TerminalCaps, session::FakeRoom, terminal::TerminalGuard,
        };
        let guard = TerminalGuard::enter().unwrap();
        let mut app = App::new(TerminalCaps::detect(false).unwrap());
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::CrosstermBackend::new(io::stdout())).unwrap();
        let (tx, mut input) = mpsc::channel(16);
        let stop = Arc::new(AtomicBool::new(false));
        let reader_stop = stop.clone();
        std::thread::spawn(move || {
            while !reader_stop.load(Ordering::Relaxed) {
                if let Ok(true) = crossterm::event::poll(Duration::from_millis(30))
                    && tx.blocking_send(crossterm::event::read()).is_err()
                {
                    break;
                }
            }
        });
        announce_ready_soon();
        let result = event_loop::run(
            &mut app,
            Arc::new(FakeRoom::new()),
            &mut terminal,
            &mut input,
        )
        .await;
        stop.store(true, Ordering::Relaxed);
        drop(terminal);
        guard.restore().unwrap();
        result.unwrap();
    }

    /// The startup screen holds the terminal before any event loop exists.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[ignore = "PTY child, driven by the terminal_restoration tests"]
    async fn pty_startup_child() {
        let _guard = squad_tui::terminal::TerminalGuard::enter().unwrap();
        announce_ready_soon();
        tokio::time::sleep(Duration::from_secs(30)).await;
    }

    #[test]
    #[ignore = "PTY child, driven by the terminal_restoration tests"]
    fn pty_startup_child_without_a_runtime() {
        let _guard = squad_tui::terminal::TerminalGuard::enter().unwrap();
        announce_ready_soon();
        std::thread::sleep(Duration::from_secs(30));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[ignore = "PTY child, driven by the terminal_restoration tests"]
    async fn pty_panic_child() {
        let _guard = squad_tui::terminal::TerminalGuard::enter().unwrap();
        println!("PTY_READY");
        panic!("PTY_PANIC_MESSAGE");
    }
}

mod composer_history {
    use squad_tui::widgets::input::{EditorAction, InputState};

    fn recalled() -> InputState {
        let mut input = InputState::default();
        for entry in ["first sent", "second sent"] {
            input.apply(EditorAction::Insert(entry.into())).unwrap();
            input.accept_submission();
        }
        input
            .apply(EditorAction::Insert("my draft".into()))
            .unwrap();
        input.apply(EditorAction::HistoryPrevious).unwrap();
        assert_eq!(input.history_position(), Some((2, 2)));
        input
    }

    /// Recall an entry, clear the composer and type something new: the title kept saying
    /// "history 2/2 · Down newer · Esc restore draft", and Down would have swapped the new text
    /// for the stashed draft.
    #[test]
    fn clearing_a_recalled_entry_ends_the_recall() {
        for clear in [
            vec![EditorAction::SelectAll, EditorAction::Backspace],
            vec![EditorAction::ClearToStart],
            vec![EditorAction::DeleteWord, EditorAction::DeleteWord],
        ] {
            let mut input = recalled();
            for action in clear.clone() {
                input.apply(action).unwrap();
            }
            assert_eq!(input.text(), "");
            assert_eq!(input.history_position(), None, "stale history title");
            input
                .apply(EditorAction::Insert("brand new".into()))
                .unwrap();
            input.apply(EditorAction::HistoryNext).unwrap();
            assert_eq!(
                input.text(),
                "brand new",
                "Down must not swap in the old draft"
            );
            assert!(!input.restore_draft(), "the recall is over");
            // The draft stashed behind the recalled entry is not lost: it is in history.
            input.apply(EditorAction::SelectAll).unwrap();
            input.apply(EditorAction::Backspace).unwrap();
            input.apply(EditorAction::HistoryPrevious).unwrap();
            assert_eq!(input.text(), "my draft", "{clear:?}");
        }
    }

    #[test]
    fn editing_a_recalled_entry_keeps_the_recall_and_its_draft() {
        let mut input = recalled();
        input.apply(EditorAction::Insert("!".into())).unwrap();
        assert_eq!(input.history_position(), Some((2, 2)));
        assert!(input.restore_draft());
        assert_eq!(input.text(), "my draft");
    }
}

#[test]
fn r10_small_guard_highlights_working_quit_and_restores_the_editor_on_resize() {
    let mut app = app(&[("TERM", "xterm-256color")], (30, 10));
    app.input.restore_submission("Keep this draft");
    let buffer = draw(&mut app, (30, 10));
    let text = (0..10)
        .map(|y| row_text(&buffer, y))
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(text.contains("Resize to continue"), "{text}");
    assert!(text.contains("> Ctrl+C: Quit"), "{text}");
    assert!(!text.contains("> Resize"), "{text}");
    app.handle(Event::Resize(80, 24), Duration::ZERO);
    let restored = draw(&mut app, (80, 24));
    assert_eq!(app.input.text(), "Keep this draft");
    assert!(!(0..24).any(|y| row_text(&restored, y).contains("Terminal too small")));
    // A fresh idle guard can always quit through the route it advertises.
    let mut idle = self::app(&[("TERM", "xterm-256color")], (30, 10));
    draw(&mut idle, (30, 10));
    idle.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(idle.quit);
}

#[test]
fn tiny_guard_paints_discard_confirmation_and_keeps_the_default_safe() {
    for choice in [KeyCode::Enter, KeyCode::Esc, KeyCode::Char('y')] {
        let mut app = app(&[("TERM", "xterm-256color")], (30, 10));
        app.input.restore_submission("Keep this draft");
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            Duration::ZERO,
        );
        assert!(app.quit_confirmation && !app.quit);
        let buffer = draw(&mut app, (30, 10));
        let text = (0..10)
            .map(|y| row_text(&buffer, y))
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.contains("Discard unsaved draft?"));
        assert!(text.contains("> Enter/Esc: Keep editing"));
        assert!(text.contains("y: Discard and quit"));
        app.handle(
            Event::Key(KeyEvent::new(choice, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert_eq!(app.quit, choice == KeyCode::Char('y'));
        assert!(!app.quit_confirmation);
        assert_eq!(app.input.text(), "Keep this draft");
    }
    let mut pending = app(&[("TERM", "xterm-256color")], (30, 10));
    pending.awaiting_ack = true;
    let buffer = draw(&mut pending, (30, 10));
    let text = (0..10)
        .map(|y| row_text(&buffer, y))
        .collect::<Vec<_>>()
        .join(" ");
    assert!(text.contains("Ctrl+C: Cancel work"), "{text}");
    pending.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(!pending.quit && !pending.quit_confirmation);
}
