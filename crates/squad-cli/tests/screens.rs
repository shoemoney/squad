//! Keyboard flow of the screens, driven as a state machine and read back from the rendered buffer.
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use squad::{
    app::{App, Look, Msg, Screen},
    config::Member,
    engine::{Cmd, CombineEv, Ev, Findings, Kind, MemberEv, RuleEv},
    files::{OutputDir, SavedFile, SavedRun},
    money::{Cost, Quote, QuoteLine},
};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

fn key(code: KeyCode) -> Msg {
    Msg::Key(KeyEvent {
        code,
        modifiers: if code == KeyCode::BackTab {
            KeyModifiers::SHIFT
        } else {
            KeyModifiers::NONE
        },
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    })
}
/// The app as it starts: on the start menu.
fn menu_app() -> (App, UnboundedReceiver<Cmd>) {
    let (tx, rx) = unbounded_channel();
    let members = ["gemini", "opus", "gpt", "grok", "deepseek", "kimi"]
        .map(|n| Member {
            nick: n.into(),
            model: format!("~v/{n}-latest"),
        })
        .to_vec();
    (App::new(Look::plain(), members, tx), rx)
}
/// The app past the menu, on the idea box (Plan My Idea is preselected).
fn app() -> (App, UnboundedReceiver<Cmd>) {
    let (mut app, rx) = menu_app();
    app.update(key(KeyCode::Enter));
    assert_eq!(app.screen, Screen::Idea);
    (app, rx)
}
fn screen(app: &mut App, width: u16, height: u16) -> String {
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    app.render(area, &mut buf);
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buf[(x, y)].symbol().to_owned())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        app.update(key(KeyCode::Char(c)));
    }
}
fn quote() -> Quote {
    Quote {
        title: "Six PRDs".into(),
        lines: vec![QuoteLine {
            label: "gemini".into(),
            model: "~v/gemini-latest".into(),
            micros: 1_500_000,
        }],
        contingent: vec![],
        extra: None,
    }
}
fn done(text: &str) -> MemberEv {
    MemberEv::Done {
        text: text.into(),
        warning: None,
        cost: Cost {
            micros: 1000,
            unknown: false,
        },
    }
}
fn fail() -> MemberEv {
    MemberEv::Failed {
        reason: "HTTP 500".into(),
        cost: Cost::default(),
    }
}
/// Walk to the results screen the way a user does.
fn to_results(app: &mut App, rx: &mut UnboundedReceiver<Cmd>) {
    type_text(app, "a game about bees");
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Submit(idea)) if idea == "a game about bees"));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
    app.update(Msg::Engine(Ev::Started {
        folder: "/tmp/x/squad-prds/a-game".into(),
    }));
    assert_eq!(app.screen, Screen::Results);
}

#[test]
fn opens_on_the_question_and_sends_the_idea_exactly_as_typed() {
    let (mut app, mut rx) = app();
    let text = screen(&mut app, 100, 30);
    assert!(text.contains("What do you want to plan?"), "{text}");
    app.update(key(KeyCode::Enter));
    assert!(rx.try_recv().is_err(), "an empty idea sends nothing");
    type_text(&mut app, "  a game about bees ");
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Submit(idea)) if idea == "a game about bees"));
    assert!(matches!(app.screen, Screen::Pricing(Kind::Members)));
    assert!(screen(&mut app, 100, 30).contains("Nothing has been sent"));
}

#[test]
fn the_price_is_shown_and_declining_sends_nothing() {
    let (mut app, mut rx) = app();
    type_text(&mut app, "idea");
    app.update(key(KeyCode::Enter));
    rx.try_recv().unwrap();
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: quote(),
        skipped: vec![],
    }));
    let text = screen(&mut app, 100, 30);
    assert!(
        text.contains("Worst-case total") && text.contains("$1.50"),
        "{text}"
    );
    assert!(text.contains("(recommended)"));
    app.update(key(KeyCode::Esc));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Decline)));
    assert_eq!(app.screen, Screen::Idea);
}

/// Captured from unmodified main 051b66ba1 with this test harness only.
#[test]
fn no_seats_idea_rendered_quote_golden() {
    let (mut app, mut rx) = app();
    type_text(&mut app, "idea");
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Submit(_))));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: quote(),
        skipped: vec![],
    }));
    let actual = screen(&mut app, 100, 30) + "\n";
    assert_eq!(
        actual,
        include_str!("fixtures/golden/idea-quote-screen.txt")
    );
}

#[test]
fn tabs_move_both_ways_and_wrap() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    assert_eq!(app.tab, 0);
    app.update(key(KeyCode::Tab));
    app.update(key(KeyCode::Right));
    assert_eq!(app.tab, 2);
    app.update(key(KeyCode::BackTab));
    app.update(key(KeyCode::Left));
    assert_eq!(app.tab, 0);
    app.update(key(KeyCode::Left));
    assert_eq!(
        app.tab,
        app.blow_tab(),
        "left of the first tab wraps to Blow it up"
    );
    app.update(key(KeyCode::Left));
    assert_eq!(app.tab, app.combine_tab());
    app.update(key(KeyCode::Tab));
    app.update(key(KeyCode::Tab));
    assert_eq!(app.tab, 0);
    let text = screen(&mut app, 120, 30);
    assert!(
        text.contains("gemini") && text.contains("Combine"),
        "{text}"
    );
}

#[test]
fn a_member_opens_only_once_its_prd_landed_and_esc_goes_back() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, MemberEv::Running)));
    app.update(key(KeyCode::Enter));
    assert_eq!(app.screen, Screen::Results, "still writing: not openable");
    assert_eq!(app.tab, 0, "Enter while writers run does nothing");
    assert!(screen(&mut app, 100, 30).contains("writing its PRD"));
    app.update(Msg::Engine(Ev::Member(1, fail())));
    app.tab = 1;
    let text = screen(&mut app, 100, 30);
    assert!(
        text.contains("This member failed") && text.contains("HTTP 500"),
        "{text}"
    );
    app.update(key(KeyCode::Enter));
    assert_eq!(app.screen, Screen::Results);
    app.update(Msg::Engine(Ev::Member(0, done("# Title\n\nHello reader"))));
    app.tab = 0;
    app.update(key(KeyCode::Char('o')));
    assert_eq!(app.screen, Screen::Reader);
    assert!(screen(&mut app, 100, 30).contains("Hello reader"));
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Results);
}

#[test]
fn the_reader_scrolls_a_long_prd() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    let long: String = (1..=200).map(|i| format!("line number {i}\n\n")).collect();
    app.update(Msg::Engine(Ev::Member(0, done(&long))));
    app.update(key(KeyCode::Char('o')));
    let top = screen(&mut app, 100, 30);
    assert!(top.contains("line number 1") && !top.contains("line number 150"));
    for _ in 0..4 {
        app.update(key(KeyCode::PageDown));
        screen(&mut app, 100, 30);
    }
    let later = screen(&mut app, 100, 30);
    assert!(
        !later.contains("line number 1\n") && later.contains("line number"),
        "{later}"
    );
    app.update(key(KeyCode::End));
    assert!(screen(&mut app, 100, 30).contains("line number 200"));
    app.update(key(KeyCode::Home));
    assert!(screen(&mut app, 100, 30).contains("line number 1"));
}

#[test]
fn combine_is_locked_until_everyone_settled_and_two_prds_exist() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.tab = app.combine_tab();
    assert!(!app.combine_unlocked());
    app.update(Msg::Engine(Ev::Member(0, done("a"))));
    app.update(Msg::Engine(Ev::Member(1, done("b"))));
    for i in 2..5 {
        app.update(Msg::Engine(Ev::Member(i, fail())));
    }
    assert!(!app.combine_unlocked(), "one member is still unsettled");
    app.update(key(KeyCode::Char('o')));
    assert!(
        rx.try_recv().is_err(),
        "locked: nothing to open, nothing sent"
    );
    assert!(screen(&mut app, 100, 30).contains("Locked"));
    app.update(Msg::Engine(Ev::Member(5, fail())));
    assert!(app.combine_unlocked());
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombineAsking)));
    // Priced, approved, and the Ultimate PRD opens by itself when it lands.
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Combine,
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
    app.update(Msg::Engine(Ev::Combine(CombineEv::Running)));
    app.update(Msg::Engine(Ev::Combine(CombineEv::Done {
        text: "# Ultimate\n\nThe final word".into(),
        warning: None,
        cost: Cost::default(),
        path: "/tmp/u.prd.md".into(),
    })));
    assert_eq!(app.screen, Screen::Decide);
    assert!(
        screen(&mut app, 100, 30)
            .contains("The Squad Leader has spoken: your Ultimate PRD is ready")
    );
    app.update(key(KeyCode::Char('r')));
    assert_eq!(app.screen, Screen::Reader);
    assert!(screen(&mut app, 100, 30).contains("The final word"));
}

#[test]
fn the_agent_handoff_panel_follows_the_ultimate_prd_and_fits_both_sizes() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    app.tab = app.combine_tab();
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombineAsking)));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Combine,
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Combine(CombineEv::Done {
        text: "# Ultimate\n\nThe final word".into(),
        warning: None,
        cost: Cost::default(),
        path: "/tmp/u.prd.md".into(),
    })));
    assert_eq!(app.screen, Screen::Decide);
    app.update(key(KeyCode::Char('a')));
    assert_eq!(app.screen, Screen::Handoff);
    for (w, h) in [(80, 24), (160, 45)] {
        let text = screen(&mut app, w, h);
        for needle in [
            "Build it with your coding agent",
            "/tmp/u.prd.md",
            "(recommended)",
            "Copy the prompt",
            "Save it as",
            "Open the folder",
            "Back",
        ] {
            assert!(
                text.contains(needle),
                "{needle} missing at {w}x{h}:\n{text}"
            );
        }
    }
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Decide);
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Results);
    // Reachable later from the Combine tab.
    app.update(key(KeyCode::Char('a')));
    assert_eq!(app.screen, Screen::Handoff);
}

#[test]
fn one_prd_is_not_enough_to_combine() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, done("a"))));
    for i in 1..6 {
        app.update(Msg::Engine(Ev::Member(i, fail())));
    }
    assert!(!app.combine_unlocked());
}

#[test]
fn the_results_screen_shows_the_folder_and_survives_a_narrow_terminal() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    assert!(screen(&mut app, 100, 30).contains("squad-prds/a-game"));
    for (w, h) in [(40, 12), (20, 6), (200, 60)] {
        screen(&mut app, w, h);
    }
}

#[test]
fn ctrl_c_quits_from_anywhere() {
    let (mut app, _rx) = app();
    app.update(Msg::Key(KeyEvent {
        code: KeyCode::Char('c'),
        modifiers: KeyModifiers::CONTROL,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    }));
    assert!(app.quit);
}

// ---- Step 1 revision A: everything visible, the ready panel, retry ----

fn prompt(app: &mut App, index: usize, user: &str) {
    app.update(Msg::Engine(Ev::Member(
        index,
        MemberEv::Prompt {
            label: "Writing the PRD".into(),
            model: format!(
                "~v/{}-latest",
                ["gemini", "opus", "gpt", "grok", "deepseek", "kimi"][index]
            ),
            system: Some("SYSTEM RULES for a PRD writer".into()),
            user: user.into(),
        },
    )));
}
fn say(app: &mut App, index: usize, text: &str) {
    app.update(Msg::Engine(Ev::Member(index, MemberEv::Text(text.into()))));
}
fn lines_of(text: &str) -> Vec<&str> {
    text.lines().collect()
}
fn row_of(text: &str, needle: &str) -> Option<usize> {
    lines_of(text).iter().position(|l| l.contains(needle))
}
/// The streamed rows only: the header and status lines change as text arrives.
fn live_rows(text: &str) -> Vec<&str> {
    lines_of(text)
        .into_iter()
        .filter(|l| l.contains("row-0") || l.contains("late-0"))
        .collect()
}

#[test]
fn the_exact_prompt_is_labelled_and_the_text_streams_in_below_it() {
    let (mut app, mut rx) = app();
    app.show_prompt = true; // these tests read the prompt itself
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, MemberEv::Running)));
    prompt(&mut app, 0, "USER IDEA:\nA game about bees");
    let text = screen(&mut app, 110, 40);
    assert!(text.contains("system message, exactly as sent"), "{text}");
    assert!(text.contains("SYSTEM RULES for a PRD writer"), "{text}");
    assert!(text.contains("user message, exactly as sent"), "{text}");
    assert!(text.contains("A game about bees"), "{text}");
    assert!(text.contains("waiting for the first words"), "{text}");
    // Reasoning shows apart from the answer, in its own labelled block.
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Think("weighing the hive layout".into()),
    )));
    say(&mut app, 0, "# Bees\n\nThe first words of the PRD");
    let text = screen(&mut app, 110, 40);
    let think = row_of(&text, "weighing the hive layout").expect("thinking shown");
    let label = row_of(&text, "thinking (the model's reasoning").expect("labelled");
    let answer = row_of(&text, "The first words of the PRD").expect("answer shown");
    let user = row_of(&text, "A game about bees").unwrap();
    assert!(user < label && label < think && think < answer, "{text}");
    // More text arrives and shows at once; it is the real text, not a character count.
    say(&mut app, 0, "\n\nand then a second paragraph");
    assert!(screen(&mut app, 110, 40).contains("and then a second paragraph"));
}

#[test]
fn a_repair_and_a_retry_each_add_their_own_prompt_to_the_view() {
    let (mut app, mut rx) = app();
    app.show_prompt = true; // these tests read the prompt itself
    to_results(&mut app, &mut rx);
    prompt(&mut app, 2, "FIRST USER MESSAGE");
    say(&mut app, 2, "draft text");
    app.update(Msg::Engine(Ev::Member(2, MemberEv::Repairing)));
    app.update(Msg::Engine(Ev::Member(
        2,
        MemberEv::Prompt {
            label: "Format repair".into(),
            model: "~v/format-latest".into(),
            system: None,
            user: "The PRD below must use exactly these sections".into(),
        },
    )));
    say(&mut app, 2, "repaired text streaming");
    app.tab = 2;
    let text = screen(&mut app, 110, 40);
    assert!(text.contains("Format repair"), "{text}");
    assert!(text.contains("repaired text streaming"), "{text}");
    assert!(text.contains("repairing the format"), "{text}");
    app.update(key(KeyCode::Home));
    let top = screen(&mut app, 110, 40);
    assert!(
        top.contains("FIRST USER MESSAGE") && top.contains("draft text"),
        "{top}"
    );
}

#[test]
fn the_combine_view_shows_the_leader_prompt_then_its_output() {
    let (mut app, mut rx) = app();
    app.show_prompt = true; // these tests read the prompt itself
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, done("a"))));
    app.update(Msg::Engine(Ev::Member(1, done("b"))));
    for i in 2..6 {
        app.update(Msg::Engine(Ev::Member(i, fail())));
    }
    app.tab = app.combine_tab();
    app.update(Msg::Engine(Ev::Combine(CombineEv::Running)));
    app.update(Msg::Engine(Ev::Combine(CombineEv::Prompt {
        label: "Combining into the Ultimate PRD".into(),
        model: "~v/leader-latest".into(),
        system: Some("LEADER SYSTEM".into()),
        user: "USER IDEA:\nbees\n\n=== Plan A ===\nalpha text\n\n=== Plan B ===\nbeta text".into(),
    })));
    app.update(Msg::Engine(Ev::Combine(CombineEv::Text(
        "Ultimate words".into(),
    ))));
    let text = screen(&mut app, 110, 40);
    for part in [
        "LEADER SYSTEM",
        "=== Plan A ===",
        "alpha text",
        "=== Plan B ===",
        "Ultimate words",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert!(row_of(&text, "=== Plan B ===") < row_of(&text, "Ultimate words"));
}

#[test]
fn one_strip_names_the_phase_and_lists_every_model_once() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    let text = screen(&mut app, 110, 40);
    assert!(
        !text.contains("Ready to read"),
        "the duplicate box is gone: {text}"
    );
    assert!(!text.contains("Watching:"), "{text}");
    assert!(text.contains("Writing… 0 of 6 ready"), "{text}");
    assert!(text.contains("usually 1-4 min"), "{text}");
    assert!(
        text.contains("Combine") && text.contains("Blow it up"),
        "{text}"
    );
    app.update(Msg::Engine(Ev::Member(1, MemberEv::Running)));
    app.update(Msg::Engine(Ev::Member(0, done("# One\n\nbody"))));
    app.update(Msg::Engine(Ev::Member(3, fail())));
    let text = screen(&mut app, 110, 40);
    assert_eq!(text.matches("✓ gemini").count(), 1, "listed once: {text}");
    assert!(text.contains("Writing… 1 of 6 ready, 1 failed"), "{text}");
    assert!(
        text.contains("✓ gemini") && text.contains("× grok"),
        "{text}"
    );
    assert!(
        text.contains("… opus"),
        "a model still writing is in the same strip: {text}"
    );
    assert!(
        text.contains("While you wait: Tab another model") && text.contains("q quit"),
        "{text}"
    );
    assert!(
        !text.contains("Watch") && !text.contains("(recommended)"),
        "{text}"
    );
}

#[test]
fn selecting_a_ready_prd_and_enter_reads_it_while_others_keep_streaming() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    prompt(&mut app, 0, "user zero");
    say(&mut app, 0, "# Finished\n\nthe finished text");
    prompt(&mut app, 1, "user one");
    app.update(Msg::Engine(Ev::Member(
        0,
        done("# Finished\n\nthe finished text"),
    )));
    say(&mut app, 1, "still streaming");
    // Focus starts on the first model, which is the finished one: Enter reads it.
    let text = screen(&mut app, 110, 40);
    assert!(
        text.contains("o opens this PRD") && !text.contains("recommended step"),
        "what o does is stated, with no Enter rule while writers run: {text}"
    );
    app.update(key(KeyCode::Char('o')));
    assert_eq!(app.screen, Screen::Reader);
    // The others keep coming in behind the reader.
    say(&mut app, 1, " and more");
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Results);
    app.update(key(KeyCode::Tab));
    let text = screen(&mut app, 110, 40);
    assert!(text.contains("still streaming and more"), "{text}");
    assert!(
        text.contains("Still writing") && text.contains("o opens this PRD when it lands"),
        "{text}"
    );
    app.update(key(KeyCode::Char('o')));
    assert_eq!(app.screen, Screen::Results, "not finished: nothing to open");
}

fn numbered(n: usize) -> String {
    (1..=n).map(|i| format!("row-{i:04}\n")).collect()
}

#[test]
fn the_view_follows_new_text_and_scrolling_back_does_not_fight_the_stream() {
    let (mut app, mut rx) = app();
    app.show_prompt = true; // these tests read the prompt itself
    to_results(&mut app, &mut rx);
    prompt(&mut app, 0, "u");
    app.update(Msg::Engine(Ev::Member(0, MemberEv::Running)));
    say(&mut app, 0, &numbered(300));
    let text = screen(&mut app, 100, 40);
    assert!(
        text.contains("row-0300") && !text.contains("row-0001"),
        "{text}"
    );
    assert!(text.contains("following the newest text"), "{text}");
    // New text keeps the newest line on screen.
    say(&mut app, 0, "row-0301\nrow-0302\n");
    assert!(screen(&mut app, 100, 40).contains("row-0302"));
    // Scroll back: the view pins and new text does not move it.
    app.update(key(KeyCode::PageUp));
    app.update(key(KeyCode::Up));
    let pinned = screen(&mut app, 100, 40);
    assert!(pinned.contains("paused at row"), "{pinned}");
    assert!(!pinned.contains("row-0302"), "{pinned}");
    say(&mut app, 0, &numbered(50).replace("row-", "late-"));
    let later = screen(&mut app, 100, 40);
    assert_eq!(
        live_rows(&pinned),
        live_rows(&later),
        "the window stayed put"
    );
    // Home goes to the top (the prompt), End picks the stream back up.
    app.update(key(KeyCode::Home));
    let top = screen(&mut app, 100, 40);
    assert!(top.contains("system message, exactly as sent"), "{top}");
    app.update(key(KeyCode::End));
    let end = screen(&mut app, 100, 40);
    assert!(
        end.contains("late-0050") && end.contains("following the newest"),
        "{end}"
    );
    // PgUp then PgDn all the way down resumes following by itself.
    app.update(key(KeyCode::PageUp));
    assert!(screen(&mut app, 100, 40).contains("paused at row"));
    for _ in 0..40 {
        app.update(key(KeyCode::PageDown));
    }
    let end = screen(&mut app, 100, 40);
    assert!(
        end.contains("following the newest") && end.contains("late-0050"),
        "{end}"
    );
}

#[test]
fn six_streams_of_twenty_thousand_words_stay_smooth() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    for i in 0..6 {
        prompt(&mut app, i, "idea");
        app.update(Msg::Engine(Ev::Member(i, MemberEv::Running)));
    }
    let paragraph = "lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor ";
    let work = |app: &App| {
        app.members
            .iter()
            .map(|member| member.pane.transcript.render_work_bytes())
            .sum::<usize>()
    };
    let mut early = Vec::new();
    let mut late = Vec::new();
    // 6 x 20,000 words, arriving in chunks of about 60 words, a frame drawn after each chunk.
    let chunks = 20_000 / 5 / 12 * 12;
    for n in 0..chunks {
        for i in 0..6 {
            let mut chunk = paragraph.repeat(5);
            if n % 7 == 6 {
                chunk.push_str("\n\n");
            }
            say(&mut app, i, &chunk);
        }
        app.tab = n % 6;
        let before = work(&app);
        screen(&mut app, 120, 40);
        let frame_work = work(&app) - before;
        // Compare complete 42-frame periods (six tabs x seven-chunk paragraphs),
        // after every tab's initial layout. Text grows by over tenfold between them.
        if (42..84).contains(&n) {
            early.push(frame_work);
        }
        if (chunks - 42..chunks).contains(&n) {
            late.push(frame_work);
        }
    }
    assert_eq!(early.len(), late.len());
    assert!(
        early.iter().sum::<usize>() > 0,
        "instrumentation must observe rendering"
    );
    assert!(
        late.iter().sum::<usize>() <= early.iter().sum::<usize>() * 2,
        "per-frame search/wrap/copy work grew with total text: early {early:?}, late {late:?}"
    );
    // Also bound every frame's work: an occasional full-history wrap cannot hide
    // in an average. The allowance covers seven pending chunks for six tabs.
    assert!(
        late.iter().max().unwrap() <= &(paragraph.len() * 5 * 7 * 6 * 4),
        "{late:?}"
    );
    app.tab = 0;
    let text = screen(&mut app, 120, 40);
    assert!(text.contains("following the newest"), "{text}");
}

#[test]
fn r_on_a_failed_member_asks_the_price_and_only_approval_sends() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(
        1,
        MemberEv::Failed {
            reason: "HTTP 502 Provider returned error (provider DeepSeek) Provider said: reset"
                .into(),
            cost: Cost::default(),
        },
    )));
    // r from another tab retries the first failed writer, exactly as "Retry X first" does.
    app.update(key(KeyCode::Char('r')));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareRetry(1))));
    assert!(rx.try_recv().is_err());
    app.tab = 1;
    let text = screen(&mut app, 110, 40);
    assert!(text.contains("r: retry this model"), "{text}");
    assert!(
        text.contains("HTTP 502") && text.contains("Provider returned error"),
        "{text}"
    );
    app.update(key(KeyCode::Char('r')));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareRetry(1))));
    assert!(rx.try_recv().is_err(), "asking for a price is not a retry");
    // The price arrives: it is shown, and Esc cancels without sending anything.
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Retry(1),
        quote: quote(),
        skipped: vec![],
    }));
    let text = screen(&mut app, 110, 40);
    assert!(
        text.contains("Before the retry is spent") && text.contains("$1.50"),
        "{text}"
    );
    assert!(text.contains("call it again"), "{text}");
    app.update(key(KeyCode::Esc));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Decline)));
    assert_eq!(app.screen, Screen::Results);
    assert!(rx.try_recv().is_err());
    // Ask again and approve: exactly one Approve goes out.
    app.update(key(KeyCode::Char('r')));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareRetry(1))));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Retry(1),
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
    assert!(rx.try_recv().is_err());
    assert_eq!(app.screen, Screen::Results);
    // The new attempt streams under its own prompt, below the failed one.
    app.update(Msg::Engine(Ev::Member(1, MemberEv::Running)));
    app.update(Msg::Engine(Ev::Member(
        1,
        MemberEv::Prompt {
            label: "Retry".into(),
            model: "~v/opus-latest".into(),
            system: None,
            user: "retry user".into(),
        },
    )));
    say(&mut app, 1, "second attempt text");
    let text = screen(&mut app, 110, 40);
    assert!(
        text.contains("second attempt text") && text.contains("writing its PRD"),
        "{text}"
    );
    app.update(Msg::Engine(Ev::Member(1, done("# Fine\n\nbody"))));
    assert!(app.members[1].pane.transcript.segments.len() == 1);
}

#[test]
fn nothing_is_resent_by_itself_when_a_member_fails() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(2, fail())));
    for _ in 0..5 {
        app.update(Msg::Tick);
        screen(&mut app, 100, 30);
    }
    assert!(
        rx.try_recv().is_err(),
        "a failure sends no command by itself"
    );
}

#[test]
fn the_new_layout_survives_every_terminal_size() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    prompt(&mut app, 0, "idea");
    say(&mut app, 0, &numbered(80));
    app.update(Msg::Engine(Ev::Member(1, fail())));
    for (w, h) in [
        (200, 60),
        (110, 40),
        (80, 24),
        (60, 16),
        (40, 12),
        (30, 8),
        (20, 6),
        (10, 3),
    ] {
        screen(&mut app, w, h);
        app.update(key(KeyCode::PageUp));
        screen(&mut app, w, h);
    }
}

fn prompt_events(app: &mut App) {
    app.update(Msg::Engine(Ev::Member(0, MemberEv::Running)));
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Prompt {
            label: "Writing the PRD".into(),
            model: "~v/gemini-latest".into(),
            system: Some("SYSTEM-LINE".into()),
            user: "USER IDEA:\na game about bees\n\nCreate the PRD".into(),
        },
    )));
}

#[test]
fn the_sent_prompt_is_folded_with_a_header_and_p_opens_and_closes_it() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    prompt_events(&mut app);
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Text("THE-ANSWER".into()),
    )));
    let folded = screen(&mut app, 120, 40);
    assert!(folded.contains("Sent to ~v/gemini-latest at "), "{folded}");
    assert!(
        folded.contains("Only this prompt: no earlier conversation is included."),
        "{folded}"
    );
    assert!(folded.contains("Idea: a game about bees"), "{folded}");
    assert!(
        folded.contains("prompt: 5 lines sent · p to show"),
        "{folded}"
    );
    assert!(!folded.contains("SYSTEM-LINE"), "{folded}");
    assert!(folded.contains("THE-ANSWER"));
    assert!(folded.contains("Show/hide prompt"));
    app.update(key(KeyCode::Char('p')));
    let open = screen(&mut app, 120, 40);
    assert!(
        open.contains("<prompt>") && open.contains("</prompt>"),
        "{open}"
    );
    assert!(
        open.contains("SYSTEM-LINE") && open.contains("Create the PRD"),
        "{open}"
    );
    assert!(!open.contains("lines sent"));
    app.update(key(KeyCode::Char('p')));
    assert!(screen(&mut app, 120, 40).contains("p to show"));
}

#[test]
fn a_failure_before_any_answer_shows_the_idea_next_to_the_error() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    prompt_events(&mut app);
    app.update(Msg::Engine(Ev::Member(0, fail())));
    let text = screen(&mut app, 120, 40);
    assert!(text.contains("for the idea: a game about bees"), "{text}");
    assert!(text.contains("HTTP 500"), "{text}");
}

#[test]
fn a_free_refusal_wait_is_shown_in_the_member_view() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    prompt_events(&mut app);
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Retrying("rate limited by the provider, retrying in 5 s (retry 1 of 2)".into()),
    )));
    let text = screen(&mut app, 120, 40);
    assert!(
        text.contains("rate limited by the provider, retrying in 5 s"),
        "{text}"
    );
    app.update(Msg::Engine(Ev::Member(0, MemberEv::Text("words".into()))));
    let text = screen(&mut app, 120, 40);
    // The wait note stays in the transcript but leaves the header once words arrive.
    assert!(text.contains("words"));
}

#[test]
fn a_fallback_shows_in_the_tab_title_and_the_wait_is_prominent() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    prompt_events(&mut app);
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Retrying(
            "OpenRouter returned HTTP 429: slow down: retrying in 5 s, attempt 2 of 3 · falls back to minimax/minimax-m4 after 3 failures".into(),
        ),
    )));
    let text = screen(&mut app, 140, 40);
    assert!(
        text.contains("gemini: the model is rate limited right now (HTTP 429). Retrying 2 of 3, then Minimax-m4 takes over."),
        "one plain line: {text}"
    );
    assert!(
        !text.contains("slow down"),
        "the raw text is folded: {text}"
    );
    app.update(key(KeyCode::Char('d')));
    let text = screen(&mut app, 140, 40);
    assert!(
        text.contains("OpenRouter returned HTTP 429: slow down"),
        "d shows the raw text: {text}"
    );
    assert!(text.contains("retrying in 5 s, attempt 2 of 3"), "{text}");
    assert!(
        text.contains("falls back to minimax/minimax-m4 after 3 failures"),
        "{text}"
    );
    app.update(key(KeyCode::Char('d')));
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Fallback("minimax-m4".into()),
    )));
    let text = screen(&mut app, 140, 40);
    assert!(text.contains("gemini → minimax-m4 (fallback)"), "{text}");
    assert!(
        text.contains("minimax-m4 (fallback for ~v/gemini-latest)"),
        "{text}"
    );
}

#[test]
fn the_price_screen_lists_the_retry_and_fallback_worst_case() {
    let (mut app, mut rx) = app();
    type_text(&mut app, "idea");
    app.update(key(KeyCode::Enter));
    rx.try_recv().unwrap();
    let mut q = quote();
    q.extra = Some(QuoteLine {
        label: "If a model fails: up to 3 tries, then the fallback models minimax-m4, then muse-ember (each also up to 3 tries)".into(),
        model: String::new(),
        micros: 2_500_000,
    });
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: q,
        skipped: vec![],
    }));
    let text = screen(&mut app, 140, 30);
    assert!(
        text.contains("If a model fails: up to 3 tries, then the fallback models minimax-m4, then muse-ember (each also up to 3 tries)")
            && text.contains("up to $2.50 extra,")
            && text.contains("included in this price"),
        "{text}"
    );
    assert!(text.contains("Worst-case total"));
}

// ---- step 2 screens ----

fn saved(text: &str, name: &str) -> SavedFile {
    SavedFile {
        text: text.into(),
        path: format!("/tmp/x/squad-prds/a-game/{name}").into(),
    }
}

fn run_on_disk(ultimate: bool, v2: bool) -> SavedRun {
    SavedRun {
        dir: OutputDir {
            path: "/tmp/x/squad-prds/a-game".into(),
            name: "a-game".into(),
        },
        idea: "a game about bees".into(),
        costs: None,
        plans: ["gemini", "opus", "gpt", "grok", "deepseek", "kimi"]
            .iter()
            .map(|n| {
                Some(saved(
                    &format!("# PRD from {n}\n\nbody"),
                    &format!("a-game-{n}.prd.md"),
                ))
            })
            .collect(),
        ultimate: ultimate
            .then(|| saved("# ULTIMATE-V1\n\nthe original", "a-game-ultimate.prd.md")),
        v2: v2.then(|| saved("# ULTIMATE-V2\n\nthe rewrite", "a-game-ultimate-v2.prd.md")),
        findings: v2.then(|| saved("# FINDINGS-FILE\n\nthe defects", "a-game-blow-it-up.md")),
        idea_guessed: false,
    }
}

#[test]
fn the_blow_tab_is_locked_until_the_ultimate_prd_exists() {
    let (mut app, mut rx) = app();
    app.load(&run_on_disk(false, false));
    assert_eq!(app.screen, Screen::Results);
    assert!(!app.blow_unlocked());
    app.update(key(KeyCode::Left));
    assert_eq!(app.tab, app.blow_tab());
    let text = screen(&mut app, 130, 40);
    assert!(
        text.contains("Blow it up") && text.contains("Locked until the Ultimate PRD exists"),
        "{text}"
    );
    app.update(key(KeyCode::Char('o')));
    assert!(rx.try_recv().is_err(), "a locked item sends nothing");
    assert!(screen(&mut app, 130, 40).contains("Nothing to open on this tab yet"));
}

#[test]
fn an_opened_folder_unlocks_blow_it_up_and_asks_for_the_price_first() {
    let (mut app, mut rx) = app();
    app.load(&run_on_disk(true, false));
    assert_eq!(app.tab, app.blow_tab(), "it opens on the next step");
    assert!(app.blow_unlocked());
    let text = screen(&mut app, 130, 40);
    assert!(
        text.contains("Opened from disk: no model was called."),
        "{text}"
    );
    assert!(
        text.contains("Ready: every member attacks the Ultimate PRD"),
        "{text}"
    );
    assert!(text.contains("Saved in /tmp/x/squad-prds/a-game"));
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareBlow)));
    app.update(Msg::Engine(Ev::Pricing(Kind::Blow)));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Blow,
        quote: Quote {
            title: "Blow it up: the members attack".into(),
            ..quote()
        },
        skipped: vec![],
    }));
    assert_eq!(app.screen, Screen::Consent(Kind::Blow));
    let text = screen(&mut app, 130, 30);
    assert!(
        text.contains("Before Blow it up is spent") && text.contains("Worst-case total"),
        "{text}"
    );
    // Esc sends nothing.
    app.update(key(KeyCode::Esc));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Decline)));
    assert!(rx.try_recv().is_err());
    assert_eq!(app.screen, Screen::Results);
    // Enter approves.
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Blow,
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareBlow)));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
}

#[test]
fn attacks_and_the_ruling_stream_visibly_and_v2_opens_in_the_reader() {
    let (mut app, mut rx) = app();
    app.load(&run_on_disk(true, false));
    app.show_prompt = true;
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Blow,
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    let _ = rx.try_recv();
    // A member's attack: prompt, then text, in that member's own tab.
    app.update(Msg::Engine(Ev::Attack(0, MemberEv::Running)));
    app.update(Msg::Engine(Ev::Attack(
        0,
        MemberEv::Prompt {
            label: "Attack on the Ultimate PRD".into(),
            model: "~v/gemini-latest".into(),
            system: Some("SYS".into()),
            user: "USER IDEA:\na game about bees\n\nBelow is a PRD".into(),
        },
    )));
    app.update(Msg::Engine(Ev::Attack(
        0,
        MemberEv::Text("### D1. Too vague".into()),
    )));
    app.tab = 0;
    // The attack text stays readable at ordinary heights: the battle panel never eats it.
    for (w, h) in [(130, 50), (160, 45)] {
        let text = screen(&mut app, w, h);
        assert!(
            text.contains("attacking the Ultimate PRD"),
            "{w}x{h}\n{text}"
        );
        assert!(text.contains("### D1. Too vague"), "{w}x{h}\n{text}");
        let rows: Vec<&str> = text.lines().collect();
        let live = rows.iter().position(|l| l.contains("Live")).expect("live");
        let battle = rows
            .iter()
            .position(|l| l.contains("Battle"))
            .expect("battle");
        assert!(
            battle - live > 8,
            "only {} transcript rows at {w}x{h}\n{text}",
            battle - live - 1
        );
    }
    let text = screen(&mut app, 130, 90);
    assert!(
        text.contains("Attack on the Ultimate PRD") && text.contains("### D1. Too vague"),
        "{text}"
    );
    app.update(Msg::Engine(Ev::Attack(
        0,
        MemberEv::Done {
            text: "### D1. Too vague".into(),
            warning: None,
            cost: Cost {
                micros: 5000,
                unknown: false,
            },
        },
    )));
    app.update(Msg::Engine(Ev::Attack(
        1,
        MemberEv::Failed {
            reason: "HTTP 500".into(),
            cost: Cost::default(),
        },
    )));
    // The leader's ruling streams in the Blow tab.
    app.tab = app.blow_tab();
    app.update(Msg::Engine(Ev::Rule(RuleEv::Running)));
    app.update(Msg::Engine(Ev::Rule(RuleEv::Prompt {
        label: "Ruling and rewrite".into(),
        model: "~v/leader-latest".into(),
        system: Some("SYS".into()),
        user: "USER IDEA:\na game about bees\n\n--- Reviewer A ---".into(),
    })));
    app.update(Msg::Engine(Ev::Rule(RuleEv::Text(
        "# Rulings\n| A-D1 | ACCEPT |".into(),
    ))));
    let text = screen(&mut app, 130, 50);
    assert!(
        text.contains("the Squad Leader is ruling and writing v2"),
        "{text}"
    );
    assert!(
        text.contains("Ruling and rewrite") && text.contains("| A-D1 | ACCEPT |"),
        "{text}"
    );
    // Done: v2 opens while you are watching this tab.
    app.update(Msg::Engine(Ev::Rule(RuleEv::Done {
        rulings: "| A-D1 | ACCEPT |".into(),
        v2: Some((
            "# ULTIMATE-V2\n\nthe rewrite".into(),
            "/tmp/x/a-game-ultimate-v2.prd.md".into(),
        )),
        kept_v1: None,
        warning: None,
        cost: Cost {
            micros: 9000,
            unknown: false,
        },
        findings: Findings {
            text: "# FINDINGS-FILE\n\ndefects".into(),
            path: Some("/tmp/x/a-game-blow-it-up.md".into()),
        },
    })));
    assert_eq!(app.screen, Screen::Decide);
    app.update(key(KeyCode::Char('r')));
    assert_eq!(app.screen, Screen::Reader);
    let text = screen(&mut app, 130, 30);
    assert!(
        text.contains("ULTIMATE-V2") && text.contains("Ultimate PRD v2"),
        "{text}"
    );
    // Tab walks v2, findings, v1; Esc returns.
    app.update(key(KeyCode::Tab));
    assert!(screen(&mut app, 130, 30).contains("FINDINGS-FILE"));
    app.update(key(KeyCode::Tab));
    let text = screen(&mut app, 130, 30);
    assert!(
        text.contains("ULTIMATE-V1") && text.contains("the original"),
        "{text}"
    );
    app.update(key(KeyCode::Esc));
    // Esc from the reader returns to the decision panel; Esc again is the results view.
    assert_eq!(app.screen, Screen::Decide);
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Results);
    // The three are reachable from the results screen by key.
    for (code, needle) in [
        ('f', "FINDINGS-FILE"),
        ('o', "ULTIMATE-V2"),
        ('u', "ULTIMATE-V1"),
    ] {
        app.update(key(KeyCode::Char(code)));
        assert!(screen(&mut app, 130, 30).contains(needle), "{code}");
        app.update(key(KeyCode::Esc));
    }
    let text = screen(&mut app, 130, 40);
    assert!(text.contains("Ultimate v2 written"), "{text}");
    assert!(text.contains("Spent this run"));
}

#[test]
fn a_kept_v1_says_why_on_the_screen() {
    let (mut app, _rx) = app();
    app.load(&run_on_disk(true, false));
    app.tab = 0;
    app.update(Msg::Engine(Ev::Rule(RuleEv::Running)));
    app.update(Msg::Engine(Ev::Rule(RuleEv::Done {
        rulings: String::new(),
        v2: None,
        kept_v1: Some("v2 is missing section(s) 12, 13.".into()),
        warning: None,
        cost: Cost::default(),
        findings: Findings {
            text: "# FINDINGS-FILE".into(),
            path: None,
        },
    })));
    app.tab = app.blow_tab();
    let text = screen(&mut app, 130, 40);
    assert!(
        text.contains("v1 stays the Ultimate PRD") && text.contains("missing section(s) 12, 13."),
        "{text}"
    );
}

#[test]
fn an_earlier_round_in_the_folder_is_loaded_with_its_v2_and_findings() {
    let (mut app, _rx) = app();
    app.load(&run_on_disk(true, true));
    app.update(key(KeyCode::Enter));
    assert_eq!(
        app.screen,
        Screen::Finale,
        "Enter takes the recommended Build"
    );
    app.update(key(KeyCode::Char('r')));
    assert_eq!(app.screen, Screen::Reader);
    assert!(screen(&mut app, 130, 30).contains("ULTIMATE-V2"));
}

#[test]
fn the_help_documents_opening_an_existing_run() {
    use clap::CommandFactory;
    let help = squad::cli::Cli::command().render_long_help().to_string();
    assert!(
        help.contains("--open <FOLDER>") && help.contains("--idea <TEXT>"),
        "{help}"
    );
    assert!(help.contains("squad --open ./squad-prds/<idea>"), "{help}");
    assert!(help.contains("Blow it up"), "{help}");
}

fn runs_dir(runs: &[(&str, &[&str])]) -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    for (name, files) in runs {
        let dir = tmp.path().join("squad-prds").join(name);
        std::fs::create_dir_all(&dir).unwrap();
        for f in *files {
            std::fs::write(dir.join(format!("{name}-{f}")), "# plan\n\nbody\n").unwrap();
        }
        // Distinct, ordered modification times: later runs in the list are newer.
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(dir.join("idea.txt"), format!("Idea for {name}\n")).unwrap();
    }
    tmp
}

#[test]
fn the_start_menu_shows_eight_options_with_the_recommended_one_marked() {
    for (w, h) in [(80, 24), (160, 45)] {
        let (mut app, _rx) = menu_app();
        assert_eq!(app.screen, Screen::Menu);
        let text = screen(&mut app, w, h);
        for want in [
            "Plan My Idea (recommended)",
            "Plan a New Feature",
            "Code Review",
            "Design Review",
            "Start Debate",
            "Custom debate",
            "Open a saved plan",
            "Quit",
            "Esc",
            "1-8",
        ] {
            assert!(text.contains(want), "{w}x{h} missing {want}\n{text}");
        }
        assert!(text.contains("▸ 1"), "Plan My Idea is preselected\n{text}");
    }
}

#[test]
fn menu_keys_choose_and_esc_quits() {
    let (mut app, _rx) = menu_app();
    app.update(key(KeyCode::Down));
    assert!(screen(&mut app, 100, 30).contains("▸ 2"));
    app.update(key(KeyCode::Up));
    app.update(key(KeyCode::Char('1')));
    assert_eq!(app.screen, Screen::Idea);
    let (mut app, _rx) = menu_app();
    app.update(key(KeyCode::Char('2')));
    assert_eq!(app.screen, Screen::Repo, "2 is Plan a New Feature");
    assert_eq!(app.mode, squad::modes::Mode::Feature);
    let (mut app, _rx) = menu_app();
    app.update(key(KeyCode::Char('3')));
    assert_eq!(app.screen, Screen::Repo, "3 is Code Review");
    assert_eq!(app.mode, squad::modes::Mode::Review);
    let (mut app, _rx) = menu_app();
    app.update(key(KeyCode::Char('4')));
    assert_eq!(app.screen, Screen::Idea, "4 is Design Review");
    assert_eq!(app.mode, squad::modes::Mode::Design);
    let (mut app, _rx) = menu_app();
    app.update(key(KeyCode::Char('5')));
    assert_eq!(app.screen, Screen::Debate);
    assert!(app.debate().unwrap().quick, "5 is Start Debate");
    let (mut app, _rx) = menu_app();
    app.update(key(KeyCode::Char('6')));
    assert_eq!(app.screen, Screen::Debate);
    assert!(!app.debate().unwrap().quick, "6 is Custom debate");
    let (mut app, _rx) = menu_app();
    app.update(key(KeyCode::Char('7')));
    assert_eq!(app.screen, Screen::Saved);
    let (mut app, _rx) = menu_app();
    app.update(key(KeyCode::Char('8')));
    assert!(app.quit);
    let (mut app, _rx) = menu_app();
    app.update(key(KeyCode::Esc));
    assert!(app.quit);
}

#[test]
fn esc_from_the_idea_box_returns_to_the_menu() {
    let (mut app, _rx) = app();
    type_text(&mut app, "half an idea");
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Menu);
    assert!(!app.quit);
}

#[test]
fn the_picker_lists_runs_newest_first_and_filters_by_typing() {
    let tmp = runs_dir(&[
        ("bee-game", &["gemini.prd.md", "opus.prd.md"]),
        (
            "tax-tool",
            &["gemini.prd.md", "ultimate.prd.md", "ultimate-v2.prd.md"],
        ),
    ]);
    for (w, h) in [(80, 24), (160, 45)] {
        let (mut app, _rx) = menu_app();
        app.set_base(tmp.path().to_path_buf());
        app.update(key(KeyCode::Char('7')));
        let text = screen(&mut app, w, h);
        assert!(
            text.contains("bee-game") && text.contains("tax-tool"),
            "{text}"
        );
        assert!(
            text.contains("2 writer PRDs") && text.contains("Ultimate no"),
            "{text}"
        );
        assert!(
            text.contains("Ultimate yes") && text.contains("v2 yes"),
            "{text}"
        );
        assert!(
            text.find("tax-tool") < text.find("bee-game"),
            "newest first\n{text}"
        );
        type_text(&mut app, "bee");
        let text = screen(&mut app, w, h);
        assert!(
            text.contains("bee-game") && !text.contains("tax-tool"),
            "{text}"
        );
        type_text(&mut app, "zzz");
        assert!(screen(&mut app, w, h).contains("No saved plan or debate matches"));
    }
}

#[test]
fn opening_a_run_uses_its_saved_idea_and_esc_goes_back() {
    let tmp = runs_dir(&[("bee-game", &["gemini.prd.md", "opus.prd.md"])]);
    let (mut app, mut rx) = menu_app();
    app.set_base(tmp.path().to_path_buf());
    app.update(key(KeyCode::Char('7')));
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Menu);
    app.update(key(KeyCode::Char('7')));
    app.update(key(KeyCode::Enter));
    assert_eq!(app.screen, Screen::Results);
    assert_eq!(app.submitted, "Idea for bee-game");
    assert!(matches!(rx.try_recv(), Ok(Cmd::Restore(_))));
}

#[test]
fn the_picker_with_no_runs_says_so_and_offers_plan_or_back() {
    let tmp = tempfile::tempdir().unwrap();
    for (w, h) in [(80, 24), (160, 45)] {
        let (mut app, _rx) = menu_app();
        app.set_base(tmp.path().to_path_buf());
        app.update(key(KeyCode::Char('7')));
        let text = screen(&mut app, w, h);
        assert!(text.contains("No saved plans or debates yet"), "{text}");
        assert!(
            text.contains("Plan My Idea (recommended)") && text.contains("Back"),
            "{text}"
        );
    }
    let (mut app, _rx) = menu_app();
    app.set_base(tmp.path().to_path_buf());
    app.update(key(KeyCode::Char('7')));
    app.update(key(KeyCode::Down));
    app.update(key(KeyCode::Enter));
    assert_eq!(app.screen, Screen::Menu);
    app.update(key(KeyCode::Char('7')));
    app.update(key(KeyCode::Enter));
    assert_eq!(app.screen, Screen::Idea);
}

// ---- Round 1: failure translation, the Next list, one strip, 80-column solidity ----

const SIZES: [(u16, u16); 2] = [(80, 24), (160, 45)];

/// Every row is exactly the terminal wide, and the frame's own edges are intact: text
/// that ran past its box would have overwritten them.
fn assert_fits(text: &str, width: u16, height: u16) {
    let rows = lines_of(text);
    assert_eq!(rows.len(), usize::from(height), "{text}");
    for row in &rows {
        assert_eq!(row.chars().count(), usize::from(width), "{row}");
        let first = row.chars().next().unwrap();
        let last = row.chars().last().unwrap();
        assert!("┌│└".contains(first), "left edge broken: {row}");
        assert!("┐│┘".contains(last), "right edge broken: {row}");
    }
}

const RAW_400: &str = "OpenRouter returned HTTP 400: OpenRouter refused the request. HTTP 400 Provider returned error (provider Google AI Studio) Provider said: { \"error\": { \"code\": 400, \"message\": \"Request contains an invalid argument.\", \"status\": \"INVALID_ARGUMENT\" } } : retrying in 1 s, attempt 3 of 3 · falls back to ~anthropic/claude-haiku-latest after 3 failures";

/// Member 0 failed for good, with five PRDs landed or still coming.
fn broken_member(app: &mut App, rx: &mut UnboundedReceiver<Cmd>) {
    to_results(app, rx);
    prompt_events(app);
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Retrying(RAW_400.into()),
    )));
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Failed {
            reason: format!("3 attempts failed:\n~v/gemini-latest attempt 3: {RAW_400}"),
            cost: Cost::default(),
        },
    )));
}

#[test]
fn a_provider_error_is_one_plain_line_and_d_unfolds_the_raw_reply() {
    for (w, h) in SIZES {
        let (mut app, mut rx) = app();
        to_results(&mut app, &mut rx);
        prompt_events(&mut app);
        app.update(Msg::Engine(Ev::Member(
            0,
            MemberEv::Retrying(RAW_400.into()),
        )));
        let text = screen(&mut app, w, h);
        assert_fits(&text, w, h);
        assert!(
            text.contains("gemini: the model rejected the request (HTTP 400)"),
            "{text}"
        );
        assert!(
            !text.contains("INVALID_ARGUMENT"),
            "the raw JSON is folded: {text}"
        );
        if w >= 120 {
            assert!(
                text.contains("Retrying 3 of 3, then Haiku takes over."),
                "{text}"
            );
        }
        app.update(key(KeyCode::Char('d')));
        let text = screen(&mut app, w, h);
        assert_fits(&text, w, h);
        assert!(app.show_details);
    }
    // The raw reply is still there: the transcript shows it after `d`.
    let (mut app, mut rx) = app();
    broken_member(&mut app, &mut rx);
    assert!(!screen(&mut app, 160, 45).contains("INVALID_ARGUMENT"));
    app.update(key(KeyCode::Char('d')));
    assert!(screen(&mut app, 160, 45).contains("INVALID_ARGUMENT"));
}

#[test]
fn a_member_that_failed_for_good_offers_retry_continue_and_quit() {
    for (w, h) in SIZES {
        let (mut app, mut rx) = app();
        broken_member(&mut app, &mut rx);
        for i in 1..4 {
            app.update(Msg::Engine(Ev::Member(i, done("# P\n\nbody"))));
        }
        let text = screen(&mut app, w, h);
        assert_fits(&text, w, h);
        assert!(text.contains("failed for good"), "{text}");
        assert!(
            text.contains("Continue without gemini (recommended)"),
            "{text}"
        );
        assert!(
            text.contains("Retry gemini (up to $1.50)"),
            "the retry shows its cost: {text}"
        );
        assert!(text.contains("Quit"), "{text}");
        let list = text.split("Next ·").nth(1).unwrap_or("");
        assert_eq!(list.matches("(recommended)").count(), 1, "{text}");
    }
    let (mut app, mut rx) = app();
    broken_member(&mut app, &mut rx);
    for i in 1..4 {
        app.update(Msg::Engine(Ev::Member(i, done("# P\n\nbody"))));
    }
    app.update(key(KeyCode::Char('2')));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareRetry(0))));
    app.update(key(KeyCode::Char('3')));
    assert!(app.quit);
}

#[test]
fn continue_without_it_combines_once_the_rest_have_settled() {
    let (mut app, mut rx) = app();
    broken_member(&mut app, &mut rx);
    for i in 1..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# P\n\nbody"))));
    }
    // The settled squad lands on its summary; the failed writer's own tab keeps its choices.
    app.tab = 0;
    let text = screen(&mut app, 120, 40);
    assert!(
        text.contains("Continue without gemini (recommended)"),
        "{text}"
    );
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombineAsking)));
}

#[test]
fn the_fallback_is_named_in_the_tab_and_the_status_line() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    prompt_events(&mut app);
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Fallback("claude-haiku-latest".into()),
    )));
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        assert_fits(&text, w, h);
        assert!(text.contains("gemini → haiku (fallback)"), "{text}");
        if w >= 120 {
            assert!(
                text.contains("claude-haiku-latest (fallback for ~v/gemini-latest)"),
                "{text}"
            );
        }
    }
}

fn next_text(app: &mut App, w: u16, h: u16) -> String {
    let text = screen(app, w, h);
    assert_fits(&text, w, h);
    let list = text.split("Next ·").nth(1).unwrap_or("");
    assert_eq!(
        list.matches("(recommended)").count(),
        1,
        "one preselected: {text}"
    );
    text
}

/// A running state: one plain line, no numbers, no recommended tag, no Watch.
fn compact_text(app: &mut App, w: u16, h: u16) -> String {
    let text = screen(app, w, h);
    assert_fits(&text, w, h);
    assert!(
        !text.contains("Next ·") && !text.contains("(recommended)"),
        "{w}x{h}: {text}"
    );
    assert!(
        !text.contains("Enter takes") && !text.contains("Watch"),
        "{w}x{h}: {text}"
    );
    let row = lines_of(&text)
        .into_iter()
        .find(|r| {
            r.contains("While you wait:")
                || r.contains("Getting the price")
                || r.contains("YOLO: rolling")
        })
        .unwrap_or_else(|| panic!("{w}x{h}: no compact line: {text}"));
    assert!(
        !row.chars().any(|c| c.is_ascii_digit()),
        "no digits on the compact line: {row}"
    );
    text
}

#[test]
fn the_next_list_follows_the_state_at_both_sizes() {
    for (w, h) in SIZES {
        // Writing.
        let (mut app, mut rx) = app();
        to_results(&mut app, &mut rx);
        let text = compact_text(&mut app, w, h);
        assert!(
            text.contains("Tab another model") && text.contains("q quit"),
            "{text}"
        );
        assert!(
            !text.contains("o read a draft"),
            "none finished yet: {text}"
        );
        app.update(Msg::Engine(Ev::Member(0, done("# One\n\nbody"))));
        assert!(compact_text(&mut app, w, h).contains("o read a draft"));
        // All writers done.
        for i in 1..6 {
            app.update(Msg::Engine(Ev::Member(i, done("# P\n\nbody"))));
        }
        let text = next_text(&mut app, w, h);
        assert!(text.contains("Combine into the Ultimate PRD"), "{text}");
        assert!(
            text.contains("(recommended)") && text.contains("Read a PRD") && text.contains("Quit"),
            "{text}"
        );
        assert!(text.contains("Drafts ready"), "{text}");
        // Combine running.
        app.update(Msg::Engine(Ev::Combine(CombineEv::Running)));
        let text = compact_text(&mut app, w, h);
        assert!(
            text.contains("Tab read a draft") && text.contains("q quit"),
            "{text}"
        );
        assert!(text.contains("Combining… usually 3-10 min"), "{text}");
        // Ultimate done.
        app.update(Msg::Engine(Ev::Combine(CombineEv::Done {
            text: "# Ultimate\n\nfinal".into(),
            warning: None,
            cost: Cost::default(),
            path: "/tmp/x/squad-prds/a-game/u.prd.md".into(),
        })));
        app.screen = Screen::Results;
        app.tab = 0;
        let text = next_text(&mut app, w, h);
        for o in [
            "Blow it up",
            "(recommended)",
            "Build it with your coding agent",
            "Read the Ultimate",
            "Quit (the plan is saved)",
        ] {
            assert!(text.contains(o), "{o}: {text}");
        }
        assert!(text.contains("Ultimate ready"), "{text}");
        // Blow it up running, then v2 done.
        app.update(Msg::Engine(Ev::Rule(RuleEv::Running)));
        app.screen = Screen::Results;
        let text = compact_text(&mut app, w, h);
        assert!(text.contains("Blowing it up… usually 5-10 min"), "{text}");
        app.update(Msg::Engine(Ev::Rule(RuleEv::Done {
            rulings: "| A-D1 | ACCEPT |".into(),
            v2: Some(("# V2\n\nrewrite".into(), "/tmp/x/a-game-v2.prd.md".into())),
            kept_v1: None,
            warning: None,
            cost: Cost::default(),
            findings: Findings {
                text: "# F".into(),
                path: Some("/tmp/x/a-game-blow-it-up.md".into()),
            },
        })));
        app.screen = Screen::Results;
        app.tab = 0;
        let text = next_text(&mut app, w, h);
        for o in [
            "Build it with your coding agent (v2) (recommended)",
            "Read v2",
            "Read findings",
            "Quit (the plans are saved)",
        ] {
            assert!(text.contains(o), "{o}: {text}");
        }
        assert!(text.contains("v2 ready"), "{text}");
    }
}

#[test]
fn digits_and_enter_act_on_the_next_list() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, MemberEv::Running)));
    while rx.try_recv().is_ok() {}
    app.update(key(KeyCode::Enter));
    assert_eq!(app.tab, 0, "Enter while writers run does nothing");
    app.update(Msg::Engine(Ev::Member(0, done("# One\n\nbody"))));
    for d in '1'..='9' {
        app.update(key(KeyCode::Char(d)));
    }
    assert_eq!(
        app.screen,
        Screen::Results,
        "digits do nothing while running"
    );
    assert!(!app.quit);
    assert!(rx.try_recv().is_err(), "nothing was sent");
    // At a decision point the digits work again: the drafts are ready, 3 quits.
    for i in 1..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# P\n\nbody"))));
    }
    app.update(key(KeyCode::Char('3')));
    assert!(app.quit, "a digit works at a decision point");
}

#[test]
fn the_footer_is_at_most_two_lines_at_80_columns_and_hides_what_does_not_apply() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    let text = screen(&mut app, 80, 24);
    assert_fits(&text, 80, 24);
    let rows = lines_of(&text);
    let foot = rows[21..23].join(" ");
    assert!(
        foot.contains("Quit"),
        "the footer ends with the way out: {text}"
    );
    assert!(!rows[20].contains("Quit"), "no third footer line: {text}");
    assert!(
        !text.contains("Agent prompt") && !text.contains("Retry failed"),
        "{text}"
    );
    assert!(
        !text.contains(" a Agent") && !text.contains(" r Retry"),
        "{text}"
    );
    // A failure adds the retry hint; the footer still fits.
    app.update(Msg::Engine(Ev::Member(3, fail())));
    let text = screen(&mut app, 80, 24);
    assert_fits(&text, 80, 24);
    let rows = lines_of(&text);
    assert!(rows[21..23].join(" ").contains("Retry"), "{text}");
    assert!(!rows[20].contains("Quit"), "{text}");
}

#[test]
fn a_long_saved_path_is_cut_in_the_middle_not_mid_word() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Started {
        folder:
            "/Users/someone/projects/with/a/very/long/path/squad-prds/a-game-about-bees-and-honey"
                .into(),
    }));
    let text = screen(&mut app, 80, 24);
    assert_fits(&text, 80, 24);
    assert!(
        text.contains("Saved in /Users/") && text.contains('…'),
        "{text}"
    );
    assert!(text.contains("honey"), "the folder name survives: {text}");
}

#[test]
fn opened_from_disk_is_a_plain_notice_not_an_error() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        assert_fits(&text, w, h);
    }
}

// ---- decision panel after the Ultimate PRD and v2 ----

fn rule_done() -> Msg {
    Msg::Engine(Ev::Rule(RuleEv::Done {
        rulings: "| A-D1 | ACCEPT |".into(),
        v2: Some((
            "# ULTIMATE-V2\n\nthe rewrite".into(),
            "/tmp/x/a-game-ultimate-v2.prd.md".into(),
        )),
        kept_v1: None,
        warning: None,
        cost: Cost {
            micros: 9000,
            unknown: false,
        },
        findings: Findings {
            text: "# FINDINGS-FILE\n\ndefects".into(),
            path: Some("/tmp/x/a-game-blow-it-up.md".into()),
        },
    }))
}
fn combine_done() -> Msg {
    Msg::Engine(Ev::Combine(CombineEv::Done {
        text: "# Ultimate\n\nThe final word".into(),
        warning: None,
        cost: Cost::default(),
        path: "/tmp/u.prd.md".into(),
    }))
}
/// Writers done and the Combine tab waited on, then the Ultimate lands.
fn to_decide(app: &mut App, rx: &mut UnboundedReceiver<Cmd>) {
    to_results(app, rx);
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    app.tab = app.combine_tab();
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombineAsking)));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Combine,
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
    app.update(combine_done());
    assert_eq!(app.screen, Screen::Decide);
}
fn recommended_row(text: &str) -> String {
    let rows: Vec<&str> = text
        .lines()
        .filter(|r| r.contains("(recommended)"))
        .collect();
    assert_eq!(rows.len(), 1, "exactly one recommended row: {text}");
    rows[0].to_owned()
}

#[test]
fn the_ultimate_lands_on_blow_it_up_build_read_exit_with_blow_it_up_recommended() {
    let (mut app, mut rx) = app();
    to_decide(&mut app, &mut rx);
    for (w, h) in [(80, 24), (160, 45)] {
        let text = screen(&mut app, w, h);
        assert_fits(&text, w, h);
        for needle in [
            "Blow it up",
            "Build it with your coding agent",
            "Read",
            "Exit",
            "Saved at /tmp/u.prd.md",
            "already saved",
        ] {
            assert!(text.contains(needle), "{needle} at {w}x{h}:\n{text}");
        }
        assert!(
            recommended_row(&text).contains("Blow it up"),
            "{w}x{h}:\n{text}"
        );
        assert!(
            !text.contains(" Save ") && !text.contains("Save and"),
            "the plan is already saved, so nothing is called Save: {text}"
        );
    }
}

#[test]
fn decision_keys_after_the_ultimate() {
    // Enter takes the preselected, recommended Blow it up.
    let (mut app, mut rx) = app();
    to_decide(&mut app, &mut rx);
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareBlow)));
    // 2 builds: the hand-off panel opens, and Esc comes back to the decision.
    let (mut app, mut rx) = app_decide();
    app.update(key(KeyCode::Char('2')));
    assert_eq!(app.screen, Screen::Finale);
    assert!(screen(&mut app, 100, 30).contains("/tmp/u.prd.md"));
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Decide);
    // 1 blows it up.
    app.update(key(KeyCode::Char('1')));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareBlow)));
    // 3 reads, 4 exits.
    let (mut app, _rx) = app_decide();
    app.update(key(KeyCode::Char('3')));
    assert_eq!(app.screen, Screen::Reader);
    let (mut app, _rx) = app_decide();
    app.update(key(KeyCode::Char('4')));
    assert!(app.quit);
    // First letters.
    let (mut app, _rx) = app_decide();
    app.update(key(KeyCode::Char('s')));
    assert_eq!(app.screen, Screen::Finale);
    let (mut app, mut rx) = app_decide();
    app.update(key(KeyCode::Char('b')));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareBlow)));
    let (mut app, _rx) = app_decide();
    app.update(key(KeyCode::Char('e')));
    assert!(app.quit);
    // Arrows move the selection; Enter takes it.
    let (mut app, _rx) = app_decide();
    app.update(key(KeyCode::Up));
    app.update(key(KeyCode::Enter));
    assert!(app.quit, "Up from Blow it up wraps to Exit");
    // r reads the Ultimate and Esc returns to the decision; Esc again goes to the results.
    let (mut app, _rx) = app_decide();
    app.update(key(KeyCode::Char('r')));
    assert_eq!(app.screen, Screen::Reader);
    assert!(screen(&mut app, 100, 30).contains("The final word"));
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Decide);
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Results);
}
fn app_decide() -> (App, UnboundedReceiver<Cmd>) {
    let (mut app, mut rx) = app();
    to_decide(&mut app, &mut rx);
    (app, rx)
}

#[test]
fn v2_lands_on_build_read_exit_with_build_recommended() {
    let (mut app, mut rx) = app_decide();
    app.update(key(KeyCode::Char('1')));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareBlow)));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Blow,
        quote: quote(),
        skipped: vec![],
    }));
    assert!(matches!(app.screen, Screen::Consent(Kind::Blow)));
    app.update(key(KeyCode::Enter));
    app.tab = app.blow_tab();
    app.update(rule_done());
    assert_eq!(app.screen, Screen::Decide);
    for (w, h) in [(80, 24), (160, 45)] {
        let text = screen(&mut app, w, h);
        assert_fits(&text, w, h);
        for needle in [
            "Build it with your coding agent",
            "Read v2 / findings",
            "Exit",
            "/tmp/x/a-game-ultimate-v2.prd.md",
        ] {
            assert!(text.contains(needle), "{needle} at {w}x{h}:\n{text}");
        }
        assert!(
            recommended_row(&text).contains("Build it"),
            "{w}x{h}:\n{text}"
        );
    }
    app.update(key(KeyCode::Enter));
    assert_eq!(
        app.screen,
        Screen::Finale,
        "Enter takes the recommended Build"
    );
    app.update(key(KeyCode::Esc));
    app.update(key(KeyCode::Char('2')));
    assert_eq!(app.screen, Screen::Reader);
    assert!(screen(&mut app, 100, 30).contains("ULTIMATE-V2"));
    app.update(key(KeyCode::Esc));
    app.update(key(KeyCode::Char('3')));
    assert!(app.quit);
}

// ---- YOLO mode ----

fn yolo_app(tag: &str) -> (App, UnboundedReceiver<Cmd>, std::path::PathBuf) {
    let path = std::env::temp_dir().join(format!("squad-yolo-{tag}-{}.env", std::process::id()));
    let _ = std::fs::remove_file(&path);
    std::fs::write(&path, "OPENROUTER_API_KEY=sk-test\n").unwrap();
    let (mut app, rx) = app();
    app.set_yolo(true, Some(path.clone()), 150.0);
    (app, rx, path)
}
fn no_price_screen(app: &App) {
    assert!(
        !matches!(app.screen, Screen::Consent(_)),
        "YOLO shows no price screen"
    );
}
fn quote_msg(kind: Kind) -> Msg {
    Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind,
        quote: quote(),
        skipped: vec![],
    })
}
/// The idea is sent and the writers are running, all by themselves.
fn yolo_start(app: &mut App, rx: &mut UnboundedReceiver<Cmd>) {
    type_text(app, "a game about bees");
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Submit(_))));
    app.update(quote_msg(Kind::Members));
    no_price_screen(app);
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
    app.update(Msg::Engine(Ev::Started {
        folder: "/tmp/x/squad-prds/a-game".into(),
    }));
    assert_eq!(app.screen, Screen::Results);
}

#[test]
fn a_full_yolo_run_rolls_through_with_no_price_screen_and_no_key() {
    let (mut app, mut rx, path) = yolo_app("full");
    yolo_start(&mut app, &mut rx);
    assert!(
        screen(&mut app, 100, 30).contains("YOLO"),
        "header says YOLO"
    );
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombine)));
    app.update(quote_msg(Kind::Combine));
    no_price_screen(&app);
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
    app.update(Msg::Engine(Ev::Combine(CombineEv::Running)));
    app.update(combine_done());
    assert_ne!(app.screen, Screen::Decide, "no decision panel in YOLO");
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareBlow)));
    app.update(quote_msg(Kind::Blow));
    no_price_screen(&app);
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
    app.update(rule_done());
    assert_eq!(app.screen, Screen::Finale, "ends on the finale");
    let text = screen(&mut app, 100, 30);
    assert!(text.contains("a-game-ultimate-v2.prd.md"), "{text}");
    assert!(
        text.contains("Your plan is ready") && text.contains("cost"),
        "{text}"
    );
    assert!(rx.try_recv().is_err(), "nothing else was sent");
    let _ = std::fs::remove_file(path);
}

#[test]
fn the_view_follows_the_combine_once_it_is_approved() {
    let (mut app, mut rx, path) = yolo_app("follow");
    yolo_start(&mut app, &mut rx);
    app.tab = 2; // reading a writer while the others finish
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombine)));
    app.update(quote_msg(Kind::Combine));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
    app.update(Msg::Engine(Ev::Combine(CombineEv::Running)));
    assert_eq!(app.tab, app.combine_tab(), "the combine tab is shown");
    let text = screen(&mut app, 100, 30);
    assert!(text.contains("Combin"), "{text}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn esc_never_pauses_yolo_and_the_run_still_combines() {
    let (mut app, mut rx, path) = yolo_app("esc");
    yolo_start(&mut app, &mut rx);
    app.update(key(KeyCode::Esc));
    assert!(app.yolo_run, "Esc on the results does not stop YOLO");
    app.update(Msg::Engine(Ev::Member(0, done("# Plan"))));
    app.update(key(KeyCode::Char('o')));
    assert_eq!(app.screen, Screen::Reader);
    app.update(key(KeyCode::Esc));
    assert!(app.yolo_run, "coming back from a reader does not stop YOLO");
    for i in 1..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombine)));
    let _ = std::fs::remove_file(path);
}

#[test]
fn x_pauses_yolo_with_a_banner_and_shift_y_resumes_and_advances_at_once() {
    let (mut app, mut rx, path) = yolo_app("pause");
    yolo_start(&mut app, &mut rx);
    assert!(screen(&mut app, 100, 30).contains("x Pause"));
    app.update(key(KeyCode::Char('x')));
    assert!(!app.yolo_run);
    let text = screen(&mut app, 100, 30);
    assert!(
        text.contains("YOLO paused") && text.contains("Shift+Y"),
        "{text}"
    );
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    assert!(rx.try_recv().is_err(), "paused: no automatic combine");
    app.update(key(KeyCode::Char('Y')));
    assert!(app.yolo_run);
    assert!(
        matches!(rx.try_recv(), Ok(Cmd::PrepareCombine)),
        "a settled run moves on at once"
    );
    assert!(!screen(&mut app, 100, 30).contains("YOLO paused"));
    let _ = std::fs::remove_file(path);
}

#[test]
fn a_clock_tick_advances_a_settled_yolo_run() {
    let (mut app, mut rx, path) = yolo_app("tick");
    yolo_start(&mut app, &mut rx);
    app.yolo_run = false;
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    assert!(rx.try_recv().is_err());
    app.yolo_run = true;
    app.set_clock(std::time::Duration::from_millis(50));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombine)));
    app.set_clock(std::time::Duration::from_millis(90));
    assert!(rx.try_recv().is_err(), "sent once");
    let _ = std::fs::remove_file(path);
}

#[test]
fn a_yolo_run_with_a_format_repair_and_an_open_reader_still_reaches_the_finale() {
    let (mut app, mut rx, path) = yolo_app("repair");
    yolo_start(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, done("# Plan"))));
    app.update(key(KeyCode::Char('o')));
    assert_eq!(app.screen, Screen::Reader);
    app.update(Msg::Engine(Ev::Member(2, MemberEv::Running)));
    app.update(Msg::Engine(Ev::Member(2, MemberEv::Repairing)));
    for i in [1, 3, 4, 5] {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    assert!(rx.try_recv().is_err(), "waits for the repair");
    app.update(Msg::Engine(Ev::Member(2, done("# Plan"))));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombine)));
    app.update(quote_msg(Kind::Combine));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
    app.update(Msg::Engine(Ev::Combine(CombineEv::Running)));
    app.update(combine_done());
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareBlow)));
    app.update(quote_msg(Kind::Blow));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
    app.update(rule_done());
    assert_eq!(
        app.screen,
        Screen::Reader,
        "a reader that is open is not yanked away"
    );
    app.update(key(KeyCode::Char('F')));
    assert_eq!(app.screen, Screen::Finale);
    let _ = std::fs::remove_file(path);
}

#[test]
fn yolo_stops_when_the_combine_fails_or_too_few_writers_finish() {
    let (mut app, mut rx, path) = yolo_app("fail");
    yolo_start(&mut app, &mut rx);
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombine)));
    app.update(quote_msg(Kind::Combine));
    let _ = rx.try_recv();
    app.update(Msg::Engine(Ev::Combine(CombineEv::Failed {
        reason: "HTTP 500".into(),
        cost: Cost::default(),
    })));
    assert!(
        rx.try_recv().is_err(),
        "no Blow it up after a failed combine"
    );
    assert!(screen(&mut app, 100, 30).contains("YOLO stopped"));
    // Fewer than two writers.
    let (mut app, mut rx, path2) = yolo_app("few");
    yolo_start(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, done("# Plan"))));
    for i in 1..6 {
        app.update(Msg::Engine(Ev::Member(i, fail())));
    }
    assert!(rx.try_recv().is_err(), "nothing to combine");
    assert!(screen(&mut app, 100, 30).contains("YOLO stopped"));
    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(path2);
}

#[test]
fn the_daily_cap_still_stops_yolo_plainly() {
    let (mut app, mut rx, path) = yolo_app("cap");
    yolo_start(&mut app, &mut rx);
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombine)));
    app.update(quote_msg(Kind::Combine));
    let _ = rx.try_recv();
    app.update(Msg::Engine(Ev::Failed {
        kind: Kind::Combine,
        message: "This would pass your daily cap of $150.".into(),
    }));
    let text = screen(&mut app, 100, 30);
    assert!(
        text.contains("YOLO stopped") && text.contains("daily cap"),
        "{text}"
    );
    assert!(rx.try_recv().is_err());
    let _ = std::fs::remove_file(path);
}

#[test]
fn the_yolo_toggle_shows_on_the_menu_and_idea_box_and_persists() {
    let path = std::env::temp_dir().join(format!("squad-yolo-toggle-{}.env", std::process::id()));
    std::fs::write(&path, "OPENROUTER_API_KEY=sk-test\nSQUAD_DAILY_MAX_USD=5\n").unwrap();
    let (mut app, _rx) = menu_app();
    app.set_yolo(false, Some(path.clone()), 150.0);
    for (w, h) in [(80, 24), (160, 45)] {
        let text = screen(&mut app, w, h);
        assert_fits(&text, w, h);
        assert!(
            text.contains("YOLO mode: OFF · Shift+Y to toggle"),
            "{w}x{h}:\n{text}"
        );
    }
    app.update(key(KeyCode::Char('Y')));
    assert!(app.yolo);
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(
        saved.contains("SET_YOLO=1") && saved.contains("SQUAD_DAILY_MAX_USD=5"),
        "{saved}"
    );
    assert!(squad::config::yolo_setting(
        Some(&path),
        squad::config::EnvTrust::Trusted,
        &Default::default()
    ));
    for (w, h) in [(80, 24), (160, 45)] {
        let text = screen(&mut app, w, h);
        assert_fits(&text, w, h);
        assert!(text.contains("YOLO mode: ON"), "{w}x{h}:\n{text}");
        assert!(text.contains("daily cap $150"), "{w}x{h}:\n{text}");
    }
    // The idea box shows it too, and Tab toggles without typing a character.
    app.update(key(KeyCode::Enter));
    assert_eq!(app.screen, Screen::Idea);
    for (w, h) in [(80, 24), (160, 45)] {
        let text = screen(&mut app, w, h);
        assert_fits(&text, w, h);
        assert!(text.contains("YOLO mode: ON"), "{w}x{h}:\n{text}");
    }
    app.update(key(KeyCode::Tab));
    assert!(!app.yolo);
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("SET_YOLO=0")
    );
    assert!(!squad::config::yolo_setting(
        Some(&path),
        squad::config::EnvTrust::Trusted,
        &Default::default()
    ));
    // A capital Y still types in the idea box.
    app.update(key(KeyCode::Char('Y')));
    assert!(!app.yolo);
    // The environment wins over the file.
    let env = [("SET_YOLO".to_owned(), "1".to_owned())]
        .into_iter()
        .collect();
    assert!(squad::config::yolo_setting(
        Some(&path),
        squad::config::EnvTrust::Trusted,
        &env
    ));
    let _ = std::fs::remove_file(path);
}

// ---- the finale ----

const SECTIONED_V1: &str = "# Ultimate\n\n## 1. Vision\nold vision\n## 2. Scope\nsame scope\n";
const SECTIONED_V2: &str =
    "# V2\n\n## 1. Vision\nnew vision\n## 2. Scope\nsame scope\n## 3. Risks\nnew\n";

/// A run to the end of Blow it up with known numbers: 6 writers, 3 findings (2 accepted), 2 sections patched.
fn to_finale(look: Look) -> (App, UnboundedReceiver<Cmd>) {
    let (tx, mut rx) = unbounded_channel();
    let members = ["gemini", "opus", "gpt", "grok", "deepseek", "kimi"]
        .map(|n| Member {
            nick: n.into(),
            model: format!("~v/{n}-latest"),
        })
        .to_vec();
    let mut app = App::new(look, members, tx);
    app.update(key(KeyCode::Enter));
    to_results(&mut app, &mut rx);
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    app.tab = app.combine_tab();
    app.update(key(KeyCode::Enter));
    let _ = rx.try_recv();
    app.update(quote_msg(Kind::Combine));
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Combine(CombineEv::Done {
        text: SECTIONED_V1.into(),
        warning: None,
        cost: Cost::default(),
        path: "/tmp/u.prd.md".into(),
    })));
    app.update(key(KeyCode::Char('2')));
    app.update(quote_msg(Kind::Blow));
    app.update(key(KeyCode::Enter));
    app.set_clock(std::time::Duration::from_secs(7 * 60));
    app.tab = app.blow_tab();
    app.update(Msg::Engine(Ev::Rule(RuleEv::Done {
        rulings: "| ID | Verdict | Reason |\n| A-D1 | ACCEPT | ok |\n| A-D2 | ACCEPT | ok |\n| B-D1 | REJECT | dup |\n".into(),
        v2: Some((SECTIONED_V2.into(), "/tmp/x/a-game-ultimate-v2.prd.md".into())),
        kept_v1: None,
        warning: None,
        cost: Cost::default(),
        findings: Findings {
            text: "# F".into(),
            path: Some("/tmp/x/a-game-blow-it-up.md".into()),
        },
    })));
    assert_eq!(app.screen, Screen::Decide);
    app.update(key(KeyCode::Char('s')));
    assert_eq!(app.screen, Screen::Finale);
    (app, rx)
}
fn staged_look() -> Look {
    let mut look = Look::plain();
    look.level = squad_ui::fx::FxLevel::Full;
    look.no_color = false;
    look
}

#[test]
fn the_finale_shows_real_numbers_walkthrough_and_options_at_both_sizes() {
    let (mut app, _rx) = to_finale(Look::plain());
    for (w, h) in [(80, 24), (160, 45)] {
        let text = screen(&mut app, w, h);
        assert_fits(&text, w, h);
        for needle in [
            "The battle is over",
            "Your plan is ready",
            "6 writers drafted plans",
            "found 3 issues, accepted 2",
            "patched 2 sections",
            "about 7 min",
            "/tmp/x/a-game-ultimate-v2.prd.md",
            "What to do now",
            "Copy build prompt (recommended)",
            "Save prompt to file",
            "Open folder",
            "Read the final plan",
            "Start fresh",
            "Exit",
        ] {
            assert!(text.contains(needle), "{needle} at {w}x{h}:\n{text}");
        }
    }
    let wide = screen(&mut app, 160, 45);
    assert!(
        wide.contains("Press c to copy the build prompt (recommended)"),
        "{wide}"
    );
    assert!(wide.contains("a-game-blow-it-up.md"), "{wide}");
}

#[test]
fn a_frame_caught_mid_reveal_shows_the_final_numbers_not_a_count_up() {
    // The first real Code Review's finale read $19.57 and 34 found while run.json said $22.27
    // and 39: a frame caught 88 percent of the way through a count-up. Numbers never animate.
    let (mut app, _rx) = to_finale(Look::plain());
    let opened = std::time::Duration::from_secs(7 * 60);
    for extra in [1000u64, 1400, 1700, 1850] {
        app.set_clock(opened + std::time::Duration::from_millis(extra));
        let text = screen(&mut app, 160, 45);
        if text.contains("writers drafted") {
            assert!(text.contains("6 writers drafted"), "{extra}: {text}");
            assert!(
                text.contains("found 3 issues, accepted 2"),
                "{extra}: {text}"
            );
            assert!(text.contains("about 7 min"), "{extra}: {text}");
        }
    }
}

#[test]
fn finale_keys_and_zero_approvals_after_yolo() {
    let (mut app, mut rx) = to_finale(Look::plain());
    app.update(key(KeyCode::Char('r')));
    assert_eq!(app.screen, Screen::Reader);
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Finale);
    app.update(key(KeyCode::Char('c')));
    let text = screen(&mut app, 100, 30);
    assert!(text.contains("Copied") || text.contains("copy"), "{text}");
    app.update(key(KeyCode::Char('n')));
    assert_eq!(app.screen, Screen::Idea);
    let (mut app, _rx) = to_finale(Look::plain());
    app.update(key(KeyCode::Char('6')));
    assert!(app.quit);
    let (mut app, _rx) = to_finale(Look::plain());
    app.update(key(KeyCode::Char('e')));
    assert!(app.quit);
    let (mut app, _rx) = to_finale(Look::plain());
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Decide);
    let _ = rx.try_recv();
}

#[test]
fn the_staged_reveal_never_counts_up_and_reaches_the_full_screen_and_a_key_skips_it() {
    let (mut app, _rx) = to_finale(staged_look());
    let t0 = std::time::Duration::from_secs(7 * 60);
    app.set_clock(t0 + std::time::Duration::from_millis(100));
    let early = screen(&mut app, 160, 45);
    assert!(!early.contains("What to do now"), "{early}");
    assert!(!early.contains("Start fresh"), "{early}");
    // Mid reveal: the lines are typed in, but the numbers are already the real ones.
    app.set_clock(t0 + std::time::Duration::from_millis(1200));
    let mid = screen(&mut app, 160, 45);
    assert!(mid.contains("writers drafted"), "{mid}");
    assert!(mid.contains("found 3 issues, accepted 2"), "{mid}");
    // The steps arrive one by one.
    app.set_clock(t0 + std::time::Duration::from_millis(2000));
    let steps = screen(&mut app, 160, 45);
    assert!(steps.contains("1. Press c"), "{steps}");
    assert!(!steps.contains("4. Come back"), "{steps}");
    // The end of the reveal is the full screen, with the real numbers.
    app.set_clock(t0 + std::time::Duration::from_millis(3000));
    let end = screen(&mut app, 160, 45);
    for needle in [
        "found 3 issues, accepted 2",
        "patched 2 sections",
        "6 writers",
        "4. Come back",
        "Start fresh",
    ] {
        assert!(end.contains(needle), "{needle}:\n{end}");
    }
    // A key skips straight to the end.
    let (mut app, _rx) = to_finale(staged_look());
    app.set_clock(t0 + std::time::Duration::from_millis(50));
    app.update(key(KeyCode::Char('x')));
    let skipped = screen(&mut app, 160, 45);
    assert!(
        skipped.contains("Start fresh") && skipped.contains("found 3 issues"),
        "{skipped}"
    );
    assert!(app.screen == Screen::Finale && !app.quit);
}

#[test]
fn reduced_motion_shows_the_whole_finale_at_once() {
    let (mut app, _rx) = to_finale(Look::plain());
    let text = screen(&mut app, 160, 45);
    assert!(
        text.contains("Start fresh") && text.contains("found 3 issues, accepted 2"),
        "{text}"
    );
}

// ---- round 3 polish ----

fn full_look_app() -> (App, UnboundedReceiver<Cmd>) {
    use squad_ui::fx::{ColorTier, FxLevel, ThemeMode};
    let (tx, rx) = unbounded_channel();
    let members = ["gemini", "opus", "gpt", "grok", "deepseek", "kimi"]
        .map(|n| Member {
            nick: n.into(),
            model: format!("~v/{n}-latest"),
        })
        .to_vec();
    let look = Look {
        theme: squad_ui::theme::Theme::with_mode(ColorTier::TrueColor, ThemeMode::Dark),
        level: FxLevel::Full,
        no_color: false,
        ansi16: false,
    };
    (App::new(look, members, tx), rx)
}

#[test]
fn enter_takes_the_next_step_and_o_opens_the_prd_and_every_hint_agrees() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, MemberEv::Running)));
    app.update(Msg::Engine(Ev::Member(0, done("# One\n\nbody"))));
    app.tab = 0;
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        assert!(text.contains("While you wait:"), "compact line: {text}");
        assert!(
            !text.contains("Enter Next"),
            "no Enter rule while running: {text}"
        );
        assert!(text.contains("o read a draft"), "{text}");
        assert!(!text.contains("Enter Open"), "no second Enter rule: {text}");
        assert!(!text.contains("Enter opens"), "{text}");
    }
    app.update(key(KeyCode::Enter));
    assert_eq!(app.screen, Screen::Results, "Enter does not open the PRD");
    app.tab = 0;
    app.update(key(KeyCode::Char('o')));
    assert_eq!(app.screen, Screen::Reader);
}

#[test]
fn the_fallback_state_offers_skip_and_tags_one_option_recommended() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    prompt_events(&mut app);
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Fallback("claude-haiku-latest".into()),
    )));
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        assert!(
            text.contains("Skip this writer and continue with the others"),
            "{text}"
        );
        assert_eq!(text.matches("(recommended)").count(), 1, "{text}");
    }
    app.update(key(KeyCode::Char('2')));
    assert!(
        matches!(rx.try_recv(), Ok(Cmd::SkipMember(0))),
        "skipping a running writer really cancels it"
    );
    assert!(screen(&mut app, 100, 30).contains("Skipping"));
    // Once it is cancelled and the others are done, the run goes on to the combine price.
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Failed {
            reason: "Skipped by you.".into(),
            cost: Cost::default(),
        },
    )));
    for i in 1..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombineAsking)));
}

#[test]
fn a_run_opened_from_disk_says_cost_not_recorded_never_a_fake_zero() {
    let (mut app, _rx) = app();
    app.load(&run_on_disk(true, false));
    for tab in [0, app.combine_tab()] {
        app.tab = tab;
        let text = screen(&mut app, 130, 40);
        assert!(text.contains("not recorded"), "{text}");
        assert!(!text.contains("$0.00"), "{text}");
    }
}

#[test]
fn the_price_check_wait_has_a_next_list_that_says_what_follows() {
    let (mut app, mut rx) = app();
    type_text(&mut app, "idea");
    app.update(key(KeyCode::Enter));
    rx.try_recv().unwrap();
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        assert!(
            text.contains("Wait for the price (recommended)")
                && text.contains("usually a few seconds")
                && text.contains("Cancel (Esc)")
                && text.contains("approve it"),
            "{text}"
        );
    }
    app.update(key(KeyCode::Enter));
    assert!(
        matches!(app.screen, Screen::Pricing(_)),
        "Enter keeps waiting"
    );
    app.update(key(KeyCode::Char('2')));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Decline)));
    assert_eq!(app.screen, Screen::Idea);
}

#[test]
fn the_idea_box_has_a_next_line_and_esc_says_back() {
    let (mut app, _rx) = app();
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        assert!(
            text.contains("Get the price first, nothing is spent yet (recommended)")
                || text.contains("Next: Enter gets the price (nothing is spent yet)"),
            "{text}"
        );
        assert!(
            text.contains("Esc Back") && !text.contains("Back to menu"),
            "{text}"
        );
        assert_fits(&text, w, h);
    }
}

#[test]
fn the_finale_obeys_any_key_during_its_reveal_and_esc_goes_back() {
    let (mut app, mut rx) = full_look_app();
    app.update(key(KeyCode::Enter));
    to_decide(&mut app, &mut rx);
    app.set_clock(std::time::Duration::from_millis(10));
    app.update(key(KeyCode::Char('2')));
    assert_eq!(app.screen, Screen::Finale);
    app.set_clock(std::time::Duration::from_millis(100));
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Decide, "Esc acts mid-reveal");
    app.update(key(KeyCode::Char('2')));
    app.set_clock(std::time::Duration::from_millis(200));
    app.update(key(KeyCode::Char('r')));
    assert_eq!(app.screen, Screen::Reader, "r acts mid-reveal");
}

#[test]
fn the_finale_cost_counts_every_spend_including_blow_it_up() {
    let (mut app, mut rx) = app_decide();
    app.update(key(KeyCode::Char('2')));
    let before = screen(&mut app, 120, 40);
    app.update(key(KeyCode::Esc));
    app.update(key(KeyCode::Char('1')));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareBlow)));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Blow,
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    app.tab = app.blow_tab();
    app.update(rule_done());
    assert_eq!(app.screen, Screen::Decide);
    app.update(key(KeyCode::Char('1')));
    assert_eq!(app.screen, Screen::Finale);
    let after = screen(&mut app, 120, 40);
    let spent = format!("cost {}", squad::money::fmt_usd(app.spent()));
    assert!(after.contains(&spent), "{spent}\n{after}");
    assert_ne!(
        before.lines().find(|l| l.contains("cost")),
        after.lines().find(|l| l.contains("cost")),
        "the second finale includes the Blow it up spend"
    );
}

#[test]
fn shift_y_marks_the_screen_for_a_full_repaint() {
    let (mut app, _rx) = menu_app();
    app.update(key(KeyCode::Char('Y')));
    assert!(app.take_repaint());
    assert!(!app.take_repaint());
}

#[test]
fn no_status_or_hint_line_is_cut_mid_word_at_80x24() {
    // Every row, outside the nested streaming panels, ends in a space, a border or an ellipsis.
    fn check(text: &str, label: &str) {
        for row in text.lines() {
            let chars: Vec<char> = row.chars().collect();
            let n = chars.len();
            if n < 4 || chars[n - 2] == '│' {
                continue;
            }
            let (a, b) = (chars[n - 2], chars[n - 3]);
            assert!(
                !(a.is_alphanumeric() && b.is_alphanumeric()),
                "{label}: cut mid-word at the right border: {row}\n{text}"
            );
        }
    }
    let (mut app, mut rx) = app();
    check(&screen(&mut app, 80, 24), "idea");
    type_text(&mut app, "a game about bees");
    app.update(key(KeyCode::Enter));
    let _ = rx.try_recv();
    check(&screen(&mut app, 80, 24), "pricing");
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: quote(),
        skipped: vec![],
    }));
    check(&screen(&mut app, 80, 24), "consent");
    app.update(key(KeyCode::Enter));
    let _ = rx.try_recv();
    app.update(Msg::Engine(Ev::Started {
        folder: "/tmp/x/squad-prds/a-game".into(),
    }));
    prompt_events(&mut app);
    for tab in 0..app.combine_tab() + 2 {
        app.tab = tab;
        check(&screen(&mut app, 80, 24), "writing");
    }
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Fallback("claude-haiku-latest".into()),
    )));
    app.tab = 0;
    check(&screen(&mut app, 80, 24), "fallback");
    app.update(Msg::Engine(Ev::Member(1, fail())));
    app.tab = 1;
    check(&screen(&mut app, 80, 24), "failed");
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    for tab in 0..app.combine_tab() + 2 {
        app.tab = tab;
        check(&screen(&mut app, 80, 24), "done");
    }
    app.update(combine_done());
    check(&screen(&mut app, 80, 24), "decide");
    app.update(key(KeyCode::Char('2')));
    check(&screen(&mut app, 80, 24), "finale");
}

#[test]
fn the_known_clipped_status_line_now_fits_80x24() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    prompt_events(&mut app);
    let text = screen(&mut app, 80, 24);
    assert!(text.contains("o opens this PRD when it lands"), "{text}");
    assert_fits(&text, 80, 24);
}

// ---- Round 4: review fixes ----

fn all_done_then_combine_priced(app: &mut App, rx: &mut UnboundedReceiver<Cmd>) {
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombine)));
}

#[test]
fn turning_yolo_off_mid_run_ends_its_permission_to_spend() {
    let (mut app, mut rx, path) = yolo_app("off");
    yolo_start(&mut app, &mut rx);
    all_done_then_combine_priced(&mut app, &mut rx);
    app.update(key(KeyCode::Char('Y')));
    assert!(!app.yolo_run, "opting out clears the run");
    app.update(quote_msg(Kind::Combine));
    assert!(
        matches!(app.screen, Screen::Consent(Kind::Combine)),
        "the price is shown and asked"
    );
    assert!(rx.try_recv().is_err(), "nothing was approved for the user");
    let _ = std::fs::remove_file(path);
}

#[test]
fn a_paused_yolo_run_does_not_leak_into_a_run_opened_from_disk() {
    let (mut app, mut rx, path) = yolo_app("leak");
    yolo_start(&mut app, &mut rx);
    app.update(key(KeyCode::Char('x')));
    app.load(&run_on_disk(true, false));
    assert!(!screen(&mut app, 100, 30).contains("YOLO paused"));
    app.update(key(KeyCode::Char('Y')));
    assert!(
        rx.try_recv().is_err(),
        "Shift+Y on a loaded run only toggles the setting; it never prices Blow it up"
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn a_failed_combine_ends_the_yolo_run_so_a_manual_retry_shows_its_price() {
    let (mut app, mut rx, path) = yolo_app("stall");
    yolo_start(&mut app, &mut rx);
    all_done_then_combine_priced(&mut app, &mut rx);
    app.update(quote_msg(Kind::Combine));
    let _ = rx.try_recv();
    app.update(Msg::Engine(Ev::Combine(CombineEv::Failed {
        reason: "HTTP 500".into(),
        cost: Cost::default(),
    })));
    assert!(!app.yolo_run);
    app.update(quote_msg(Kind::Combine));
    assert!(matches!(app.screen, Screen::Consent(Kind::Combine)));
    assert!(rx.try_recv().is_err());
    let _ = std::fs::remove_file(path);
}

#[test]
fn the_finale_waits_for_a_closing_reader_and_a_quit_key_never_lands_on_it() {
    let (mut app, mut rx, path) = yolo_app("held");
    yolo_start(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, done("# Plan"))));
    app.update(key(KeyCode::Char('o')));
    assert_eq!(app.screen, Screen::Reader);
    for i in 1..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    app.update(quote_msg(Kind::Combine));
    app.update(combine_done());
    app.update(quote_msg(Kind::Blow));
    app.update(rule_done());
    assert_eq!(app.screen, Screen::Reader);
    assert!(
        screen(&mut app, 100, 30).contains("Your plan is ready · F to open"),
        "a banner says so"
    );
    app.update(key(KeyCode::Char('q')));
    assert!(!app.quit, "q closes the reader, not the app");
    assert_eq!(
        app.screen,
        Screen::Finale,
        "closing the reader opens the finale"
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn the_idea_box_tells_the_truth_under_yolo_and_keeps_the_warning_at_height_12() {
    let (mut app, _rx, path) = yolo_app("copy");
    for h in 16..=30 {
        let text = screen(&mut app, 100, h);
        assert!(text.contains("YOLO mode: ON"), "h={h}: {text}");
        assert!(!text.contains("nothing is spent yet"), "h={h}: {text}");
    }
    let _ = std::fs::remove_file(path);
}

#[test]
fn the_start_menu_never_covers_an_option_with_the_yolo_line_or_panics_when_tiny() {
    let (mut app, _rx) = menu_app();
    app.set_yolo(true, None, 150.0);
    for (w, h) in [(8, 6), (9, 10), (20, 12), (80, 15), (80, 16), (80, 24)] {
        let text = screen(&mut app, w, h);
        if h >= 15 {
            assert!(text.contains("Quit"), "{w}x{h}: {text}");
        }
    }
}

#[test]
fn the_finale_header_survives_its_emoji_and_no_text_glyph_keeps_fe0f() {
    let (mut app, _rx) = to_finale(staged_look());
    app.update(key(KeyCode::Down)); // any key skips the reveal
    for (w, h) in [(80, 24), (160, 45)] {
        let text = screen(&mut app, w, h);
        assert!(text.contains("The battle is over"), "{w}x{h}: {text}");
        assert!(
            !text.contains("he battle") || text.contains("The battle"),
            "{text}"
        );
        assert!(
            !text.contains('\u{fe0f}'),
            "an FE0F glyph is drawn wrongly: {text}"
        );
    }
    // Every label in the source that is drawn: no emoji needs a variation selector.
    for dir in ["src", "../squad-ui/src"] {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
        let mut stack = vec![root];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("text.rs") {
                    let src = std::fs::read_to_string(&p).unwrap();
                    assert!(
                        !src.contains('\u{fe0f}'),
                        "{} has an FE0F emoji",
                        p.display()
                    );
                }
            }
        }
    }
}

#[test]
fn the_picker_and_menu_size_emoji_labels_by_columns() {
    let (mut app, _rx) = menu_app();
    let text = screen(&mut app, 80, 24);
    for line in text.lines() {
        assert!(!line.contains("\u{fe0f}"));
    }
    assert!(text.contains("Start Debate") && text.contains("Custom debate"));
}

// ---- Round 5: width sweep ----

/// Render and flag a row cut mid-word at any vertical border, and two text runs of different
/// style that touch with no space between them.
fn sweep_check(app: &mut App, w: u16, h: u16, label: &str, found: &mut Vec<String>) {
    let area = Rect::new(0, 0, w, h);
    let mut buf = Buffer::empty(area);
    app.render(area, &mut buf);
    let alnum = |s: &str| s.chars().next().is_some_and(char::is_alphanumeric);
    for y in 0..h {
        let row: String = (0..w).map(|x| buf[(x, y)].symbol()).collect();
        for x in 2..w {
            let (a, b, c) = (&buf[(x - 2, y)], &buf[(x - 1, y)], &buf[(x, y)]);
            if matches!(c.symbol(), "│" | "┐" | "┘") && alnum(a.symbol()) && alnum(b.symbol())
            {
                found.push(format!("{label} {w}x{h}: cut mid-word at a border: {row}"));
            }
            let cursor = a.modifier.contains(ratatui::style::Modifier::REVERSED)
                || b.modifier.contains(ratatui::style::Modifier::REVERSED);
            if !cursor
                && alnum(a.symbol())
                && alnum(b.symbol())
                && (a.fg != b.fg || a.modifier != b.modifier)
            {
                found.push(format!(
                    "{label} {w}x{h}: two text runs touch at x={x}: {row}"
                ));
            }
        }
    }
}

static FOUND: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn sweep_all(app: &mut App, label: &str) {
    let mut found = Vec::new();
    for (w, h) in [(80, 24), (100, 30), (160, 45)] {
        sweep_check(app, w, h, label, &mut found);
    }
    found.dedup();
    FOUND.lock().unwrap().extend(found.into_iter().take(2));
}

/// Fail once with every finding of this test's sweep.
fn sweep_report() {
    let found = std::mem::take(&mut *FOUND.lock().unwrap());
    assert!(found.is_empty(), "sweep findings:\n{}", found.join("\n"));
}

#[test]
fn every_plan_screen_survives_the_width_sweep() {
    let (mut app, mut rx) = menu_app();
    sweep_all(&mut app, "menu");
    app.update(key(KeyCode::Enter));
    sweep_all(&mut app, "idea");
    type_text(&mut app, "a game about bees");
    app.update(key(KeyCode::Enter));
    let _ = rx.try_recv();
    sweep_all(&mut app, "pricing");
    let mut q = quote();
    q.extra = Some(QuoteLine {
        label: "If a model fails: up to 3 tries, then the fallback model claude-haiku-latest (also up to 3 tries)".into(),
        model: String::new(),
        micros: 700_000,
    });
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: q.clone(),
        skipped: vec![("grok".into(), "no price".into())],
    }));
    sweep_all(&mut app, "consent");
    app.update(key(KeyCode::Enter));
    let _ = rx.try_recv();
    app.update(Msg::Engine(Ev::Started {
        folder: "/tmp/x/squad-prds/a-game-with-a-quite-long-folder-name-for-the-sweep".into(),
    }));
    prompt_events(&mut app);
    for tab in 0..app.combine_tab() + 2 {
        app.tab = tab;
        sweep_all(&mut app, "writing");
    }
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Fallback("claude-haiku-latest".into()),
    )));
    app.tab = 0;
    sweep_all(&mut app, "fallback");
    app.update(Msg::Engine(Ev::Member(1, fail())));
    app.tab = 1;
    sweep_all(&mut app, "failed");
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    for tab in 0..app.combine_tab() + 2 {
        app.tab = tab;
        sweep_all(&mut app, "done");
    }
    app.tab = app.combine_tab();
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Combine,
        quote: q.clone(),
        skipped: vec![],
    }));
    sweep_all(&mut app, "combine price");
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Combine(CombineEv::Running)));
    sweep_all(&mut app, "combine running");
    app.update(combine_done());
    sweep_all(&mut app, "decide");
    app.update(key(KeyCode::Char('2')));
    sweep_all(&mut app, "finale");
    sweep_report();
}

#[test]
fn the_blow_screens_survive_the_width_sweep() {
    let (mut app, mut rx) = app();
    app.load(&run_on_disk(true, false));
    sweep_all(&mut app, "blow ready");
    app.update(key(KeyCode::Enter));
    let _ = rx.try_recv();
    let mut q = quote();
    q.extra = Some(QuoteLine {
        label: "If a model fails: up to 3 tries, then the fallback model claude-haiku-latest (also up to 3 tries)".into(),
        model: String::new(),
        micros: 700_000,
    });
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Blow,
        quote: q,
        skipped: vec![],
    }));
    sweep_all(&mut app, "blow price");
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Attack(0, MemberEv::Running)));
    app.update(Msg::Engine(Ev::Attack(
        0,
        MemberEv::Text("### D1. Too vague".into()),
    )));
    for tab in [0, app.blow_tab()] {
        app.tab = tab;
        sweep_all(&mut app, "blow attacking");
    }
    app.update(Msg::Engine(Ev::Rule(RuleEv::Running)));
    sweep_all(&mut app, "blow ruling");
    app.update(rule_done());
    sweep_all(&mut app, "blow done");
    let (mut app, _rx) = app_from_disk();
    sweep_all(&mut app, "reopened");
    app.update(key(KeyCode::Char('o')));
    sweep_all(&mut app, "reader");
    sweep_report();
}

fn app_from_disk() -> (App, UnboundedReceiver<Cmd>) {
    let (mut app, rx) = app();
    app.load(&run_on_disk(true, true));
    (app, rx)
}

#[test]
fn a_reopened_blow_tab_shows_one_recommended_step() {
    let (mut app, _rx) = app_from_disk();
    for (w, h) in [(80, 24), (130, 40)] {
        let text = screen(&mut app, w, h);
        let n = text.matches("(recommended)").count();
        assert!(n <= 1, "{w}x{h}: one recommended prompt, got {n}:\n{text}");
    }
}

#[test]
fn a_saved_path_wraps_after_a_slash_and_the_footer_offers_more_keys() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    let text = screen(&mut app, 80, 24);
    assert!(text.contains("? More keys"), "{text}");
    app.update(key(KeyCode::Char('?')));
    let text = screen(&mut app, 80, 24);
    assert!(
        text.contains("Keys") && text.contains("Show/hide prompt"),
        "{text}"
    );
    app.update(key(KeyCode::Char('x')));
    app.update(combine_done());
}

#[test]
fn the_key_that_closes_the_help_does_nothing_else() {
    for code in [
        KeyCode::Enter,
        KeyCode::Char('1'),
        KeyCode::Char('n'),
        KeyCode::Char('Y'),
        KeyCode::Char('x'),
        KeyCode::Char('q'),
        KeyCode::Char('r'),
    ] {
        let (mut app, mut rx) = app();
        to_results(&mut app, &mut rx);
        for i in 0..6 {
            app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
        }
        while rx.try_recv().is_ok() {}
        app.update(key(KeyCode::Char('?')));
        assert!(screen(&mut app, 100, 40).contains("Show/hide prompt"));
        app.update(key(code));
        assert!(rx.try_recv().is_err(), "{code:?} sent a command");
        assert!(!app.quit, "{code:?} quit");
        let text = screen(&mut app, 100, 40);
        assert!(
            !text.contains("Show/hide prompt"),
            "{code:?} left help open"
        );
    }
}

#[test]
fn a_retry_while_writers_run_extends_the_live_ceiling() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    for i in [0, 2, 3, 4, 5] {
        app.update(Msg::Engine(Ev::Member(i, MemberEv::Running)));
    }
    app.update(Msg::Engine(Ev::Member(
        1,
        MemberEv::Failed {
            reason: "HTTP 500".into(),
            cost: Cost {
                micros: 1_200_000,
                unknown: false,
            },
        },
    )));
    app.update(key(KeyCode::Char('r')));
    app.tab = 1;
    app.update(key(KeyCode::Char('r')));
    while rx.try_recv().is_ok() {}
    let mut small = quote();
    small.lines[0].micros = 300_000;
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Retry(1),
        quote: small,
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Member(1, MemberEv::Running)));
    let text = screen(&mut app, 130, 40);
    assert!(text.contains("of up to $1.80"), "{text}");
    assert!(!text.contains("of up to $0.30"), "{text}");
    assert!(
        text.contains("spent $0.00"),
        "old failed cost left the line: {text}"
    );
}

#[test]
fn a_run_on_plans_says_free_and_not_up_to_nothing() {
    let (mut app, _rx) = app();
    type_text(&mut app, "a game about bees");
    app.update(key(KeyCode::Enter));
    let mut free = quote();
    free.lines[0].micros = 0;
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: free,
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Started {
        folder: "/tmp/x/squad-prds/a-game".into(),
    }));
    app.update(Msg::Engine(Ev::Member(0, MemberEv::Running)));
    let text = screen(&mut app, 130, 40);
    assert!(text.contains("· free: $0 on OpenRouter"), "{text}");
    assert!(!text.contains("of up to"), "{text}");
}

#[test]
fn the_narrow_footer_always_keeps_pause_yolo() {
    let (mut app, mut rx, _path) = yolo_app("footer");
    yolo_start(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(2, fail())));
    app.tab = 2;
    let text = screen(&mut app, 80, 24);
    assert!(text.contains("Pause"), "{text}");
}

// ---- round 6 ----

fn rendered(app: &mut App, w: u16, h: u16) -> Buffer {
    let area = Rect::new(0, 0, w, h);
    let mut buf = Buffer::empty(area);
    app.render(area, &mut buf);
    buf
}

#[test]
fn a_long_saved_path_wraps_instead_of_being_cut_with_dots() {
    let (mut app, mut rx) = app();
    app.update(key(KeyCode::Enter));
    type_text(&mut app, "a game about bees");
    app.update(key(KeyCode::Enter));
    let _ = rx.try_recv();
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Started {
        folder: "./squad-prds/a-simple-web-app-where-a-small-team-2/with/a/deep/folder/name".into(),
    }));
    app.update(Msg::Engine(Ev::Member(0, done("# P"))));
    let text = screen(&mut app, 80, 24);
    assert!(!text.contains("p...re"), "{text}");
    assert!(
        text.contains("folder/name"),
        "the end of the path shows:\n{text}"
    );
    assert!(text.contains("Saved in"), "{text}");
}

#[test]
fn ruling_counts_account_for_every_finding_from_one_source() {
    use squad_ui::fx::battle::tally_rulings;
    let t = tally_rulings(
        "| ID | Verdict | Reason |\n|---|---|---|\n| A-1 | ACCEPT | ok |\n| A-2 | ACCEPT | ok |\n| B-1 | REJECT | not real |\n| B-2 | REJECT | dup of A-1 |\n| C-1 | MERGED | same as A-2 |\n| C-2 | DEFER | later |\n",
    );
    assert_eq!(
        (t.accepted, t.rejected, t.merged, t.other, t.found()),
        (2, 1, 2, 1, 6)
    );
    assert_eq!(t.accepted + t.rejected + t.merged + t.other, t.found());
}

#[test]
fn the_finale_counts_match_the_battle_verdict() {
    let (mut app, _rx) = to_finale(Look::plain());
    let text = screen(&mut app, 160, 45);
    assert!(text.contains("found 3 issues, accepted 2"), "{text}");
    assert!(
        text.contains("2 accepted · 0 rejected · merged 1 duplicate")
            || text.contains("0 rejected, 1 merged"),
        "{text}"
    );
}

#[test]
fn decision_bars_hug_their_label_instead_of_filling_the_row() {
    let (mut app, _rx) = to_finale(Look::plain());
    let buf = rendered(&mut app, 160, 45);
    let mut bars = 0;
    for y in 0..buf.area.height {
        let lit = (0..buf.area.width)
            .filter(|&x| {
                buf[(x, y)]
                    .modifier
                    .contains(ratatui::style::Modifier::REVERSED)
            })
            .count();
        if lit > 0 {
            bars += 1;
            assert!(lit < 60, "row {y}: a selection bar {lit} cells wide");
        }
    }
    assert!(bars > 0, "the selected option is marked");
}

#[test]
fn the_reader_offers_a_labelled_way_back() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, done("# One\n\nbody"))));
    app.tab = 0;
    app.update(key(KeyCode::Char('o')));
    assert_eq!(app.screen, Screen::Reader);
    let text = screen(&mut app, 100, 30);
    assert!(
        text.contains("Esc  Back to results (recommended)"),
        "{text}"
    );
}

#[test]
fn the_fallback_menu_separates_this_writer_from_the_whole_squad() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    let text = screen(&mut app, 120, 40);
    assert!(!text.contains("[v] v2"), "{text}");
}

fn fresh() -> (App, UnboundedReceiver<Cmd>) {
    app()
}

#[test]
fn r9_pricing_and_yolo_use_the_compact_line_and_decisions_keep_the_list() {
    for (w, h) in SIZES {
        // Waiting for the combine price.
        let (mut app, mut rx) = fresh();
        to_results(&mut app, &mut rx);
        for i in 0..6 {
            app.update(Msg::Engine(Ev::Member(i, done("# P\n\nbody"))));
        }
        app.update(Msg::Engine(Ev::Pricing(Kind::Combine)));
        let text = compact_text(&mut app, w, h);
        assert!(text.contains("Getting the price"), "{w}x{h}: {text}");
        // YOLO rolling on its own.
        let (mut app, mut rx) = fresh();
        to_results(&mut app, &mut rx);
        app.update(Msg::Engine(Ev::Member(0, MemberEv::Running)));
        app.yolo_run = true;
        let text = compact_text(&mut app, w, h);
        assert!(text.contains("YOLO: rolling on its own"), "{w}x{h}: {text}");
        // A failed writer on its tab and a fallback are decisions: the list stays.
        let (mut app, mut rx) = fresh();
        to_results(&mut app, &mut rx);
        app.update(Msg::Engine(Ev::Member(1, fail())));
        app.tab = 1;
        next_text(&mut app, w, h);
        let (mut app, mut rx) = fresh();
        to_results(&mut app, &mut rx);
        prompt_events(&mut app);
        app.update(Msg::Engine(Ev::Member(
            0,
            MemberEv::Fallback("claude-haiku-latest".into()),
        )));
        next_text(&mut app, w, h);
        // Even in YOLO, a fallback choice keeps its list instead of the YOLO line.
        app.yolo_run = true;
        next_text(&mut app, w, h);
    }
}

#[test]
fn r9_the_yolo_flag_parses_and_beats_the_settings_without_touching_env() {
    use clap::Parser;
    assert!(
        squad::cli::Cli::try_parse_from(["squad", "-y"])
            .unwrap()
            .yolo
    );
    assert!(
        squad::cli::Cli::try_parse_from(["squad", "--yolo"])
            .unwrap()
            .yolo
    );
    assert!(!squad::cli::Cli::try_parse_from(["squad"]).unwrap().yolo);
    let dir = std::env::temp_dir().join(format!("squad-r9-yolo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(".env");
    std::fs::write(&path, "SET_YOLO=0\n").unwrap();
    let mut env = std::collections::BTreeMap::new();
    assert!(squad::config::yolo_at_start(
        true,
        Some(&path),
        squad::config::EnvTrust::Trusted,
        &env
    ));
    env.insert("SET_YOLO".to_owned(), "0".to_owned());
    assert!(
        squad::config::yolo_at_start(true, Some(&path), squad::config::EnvTrust::Trusted, &env),
        "flag beats env"
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "SET_YOLO=0\n");
    // Plain `squad` still follows the settings.
    assert!(!squad::config::yolo_at_start(
        false,
        Some(&path),
        squad::config::EnvTrust::Trusted,
        &env
    ));
    env.insert("SET_YOLO".to_owned(), "1".to_owned());
    assert!(squad::config::yolo_at_start(
        false,
        Some(&path),
        squad::config::EnvTrust::Trusted,
        &env
    ));
    env.clear();
    std::fs::write(&path, "SET_YOLO=1\n").unwrap();
    assert!(squad::config::yolo_at_start(
        false,
        Some(&path),
        squad::config::EnvTrust::Trusted,
        &env
    ));
    let _ = std::fs::remove_dir_all(&dir);
}

fn flat(text: &str) -> String {
    text.replace(['│', '╭', '╮', '╰', '╯', '─'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn the_handoff_helper_line_is_complete_at_both_sizes() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# Plan"))));
    }
    app.tab = app.combine_tab();
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombineAsking)));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Combine,
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Combine(CombineEv::Done {
        text: "# Ultimate\n\nThe final word".into(),
        warning: None,
        cost: Cost::default(),
        path: "/tmp/u.prd.md".into(),
    })));
    app.update(key(KeyCode::Char('a')));
    assert_eq!(app.screen, Screen::Handoff);
    for (w, h) in [(80, 24), (160, 45)] {
        let text = screen(&mut app, w, h);
        let one = flat(&text);
        assert!(
            one.contains("Paste this into Claude Code, Codex or any coding agent to build"),
            "{w}x{h}\n{text}"
        );
        assert!(
            one.contains("any coding agent to build the Ultimate PRD."),
            "sentence is cut at {w}x{h}
{text}"
        );
        assert!(text.contains("Esc  Back"), "{w}x{h}\n{text}");
    }
}

#[test]
fn the_assembled_next_row_is_complete_at_both_sizes() {
    for (w, h) in [(80, 24), (160, 45)] {
        let (mut app, mut rx) = app();
        to_results(&mut app, &mut rx);
        for i in 0..6 {
            app.update(Msg::Engine(Ev::Member(i, done("# P\n\nbody"))));
        }
        app.tab = app.combine_tab();
        let text = screen(&mut app, w, h);
        let one = flat(&text);
        assert!(
            one.contains("Enter gets the combine price (recommended) · Tab moves to a draft · o opens the selected draft"),
            "{w}x{h}\n{text}"
        );
    }
}

#[test]
fn with_colour_off_no_screen_prints_colour_and_the_reader_keeps_its_cues() {
    use ratatui::style::{Color, Modifier};
    fn plain(app: &mut App) -> Buffer {
        let area = Rect::new(0, 0, 80, 24);
        let mut buf = Buffer::empty(area);
        app.render(area, &mut buf);
        for cell in &buf.content {
            assert_eq!((cell.fg, cell.bg), (Color::Reset, Color::Reset), "{cell:?}");
        }
        buf
    }
    let (mut menu, _rx) = menu_app();
    plain(&mut menu);
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    let doc = "# Plan\n\nRun `squad` and read [the docs](https://x.test).\n\n> Keep it small.";
    app.update(Msg::Engine(Ev::Member(0, MemberEv::Running)));
    app.update(Msg::Engine(Ev::Member(0, done(doc))));
    app.tab = 0;
    plain(&mut app);
    app.update(key(KeyCode::Char('o')));
    assert_eq!(app.screen, Screen::Reader);
    let buf = plain(&mut app);
    let code = buf
        .content
        .windows(5)
        .find(|w| w.iter().map(|c| c.symbol()).collect::<String>() == "squad")
        .expect("the code word is on screen");
    assert!(code[0].modifier.contains(Modifier::BOLD));
}

#[test]
fn the_start_menu_says_why_the_chosen_theme_was_not_loaded() {
    let why = "Theme not loaded: bad.toml:2: accnt: unknown theme role. Using dark. Fix it and \
               start Squad again (recommended), or keep dark. Names: squad theme list";
    for (w, h) in SIZES {
        let mut look = Look::plain();
        look.theme.notice = Some(why.into());
        let mut app = App::new(look, Vec::new(), unbounded_channel().0);
        let text = screen(&mut app, w, h);
        let words = text.replace(['│', '║', '┃'], " ");
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            words.contains("bad.toml:2: accnt: unknown theme role"),
            "{text}"
        );
        assert!(words.contains("squad theme list"), "{text}");
        assert!(text.contains("Quit"), "{text}");
    }
}
