//! Ask me first: the price choice, the question pages, the review and every way out, driven by
//! feeding keys and engine events and read back from the rendered buffer.
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use squad::{
    app::{App, Look, Msg, Screen},
    ask::{Answer, AskOption, CUSTOM_CHARS, Question},
    config::Member,
    engine::{AskEv, Cmd, CombineEv, Ev, Kind, MemberEv},
    money::{Cost, Quote, QuoteLine},
};
use std::time::Duration;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

type Rx = UnboundedReceiver<Cmd>;

fn press(code: KeyCode, modifiers: KeyModifiers) -> Msg {
    Msg::Key(KeyEvent {
        code,
        modifiers,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    })
}
fn key(app: &mut App, code: KeyCode) {
    app.update(press(code, KeyModifiers::NONE));
}
fn ch(app: &mut App, c: char) {
    key(app, KeyCode::Char(c));
}
fn typed(app: &mut App, text: &str) {
    for c in text.chars() {
        ch(app, c);
    }
}
fn ask(app: &mut App, ev: AskEv) {
    app.update(Msg::Engine(Ev::Ask(ev)));
}
fn combine(app: &mut App, ev: CombineEv) {
    app.update(Msg::Engine(Ev::Combine(ev)));
}
fn buffer(app: &mut App, width: u16, height: u16) -> Buffer {
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    app.render(area, &mut buf);
    buf
}
/// The screen as text; the cell behind a wide glyph is skipped, as a terminal does.
fn screen_at(app: &mut App, width: u16, height: u16) -> String {
    let buf = buffer(app, width, height);
    (0..height)
        .map(|y| {
            let mut skip = 0;
            let mut row = String::new();
            for x in 0..width {
                if skip > 0 {
                    skip -= 1;
                    continue;
                }
                let symbol = buf[(x, y)].symbol();
                skip = squad_ui::text::display_width(symbol).saturating_sub(1);
                row.push_str(symbol);
            }
            row
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn screen(app: &mut App) -> String {
    screen_at(app, 80, 24)
}
fn money(micros: u64) -> Cost {
    Cost {
        micros,
        unknown: false,
    }
}
fn quote(lines: &[&str]) -> Quote {
    Quote {
        title: "Combine into the Ultimate PRD".into(),
        lines: lines
            .iter()
            .map(|label| QuoteLine {
                label: (*label).into(),
                model: "~v/opus-latest".into(),
                micros: 500_000,
            })
            .collect(),
        contingent: vec![],
        extra: None,
    }
}
fn price(app: &mut App, lines: &[&str]) {
    app.update(Msg::Engine(Ev::Pricing(Kind::Combine)));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Combine,
        quote: quote(lines),
        skipped: vec![],
    }));
}
fn app_with(look: Look) -> (App, Rx) {
    let (tx, mut rx) = unbounded_channel();
    let members = ["gemini", "opus", "gpt"]
        .map(|n| Member {
            nick: n.into(),
            model: format!("~v/{n}-latest"),
        })
        .to_vec();
    let mut app = App::new(look, members, tx);
    key(&mut app, KeyCode::Enter);
    typed(&mut app, "a game about bees");
    key(&mut app, KeyCode::Enter);
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: quote(&["gemini"]),
        skipped: vec![],
    }));
    key(&mut app, KeyCode::Enter);
    app.update(Msg::Engine(Ev::Started {
        folder: "/tmp/x/squad-prds/bees".into(),
    }));
    for i in 0..3 {
        app.update(Msg::Engine(Ev::Member(
            i,
            MemberEv::Done {
                text: "# Plan\n\nbody".into(),
                warning: None,
                cost: money(1000),
            },
        )));
    }
    while rx.try_recv().is_ok() {}
    (app, rx)
}
fn app() -> (App, Rx) {
    app_with(Look::plain())
}
/// Pick Combine, approve the price with questions.
fn approve_asking(app: &mut App, rx: &mut Rx) {
    app.tab = app.combine_tab();
    key(app, KeyCode::Enter);
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombineAsking)));
    price(app, &["Your questions", "Squad Leader"]);
    key(app, KeyCode::Enter);
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
}
fn question(n: usize, options: usize) -> Question {
    Question {
        question: format!("Who is question {n} for?"),
        options: (1..=options)
            .map(|i| AskOption {
                label: format!("Choice {i} of {n}"),
                means: format!("Picking {i} shapes the game, and costs more."),
                votes: options + 1 - i,
            })
            .collect(),
        why_first: "Most players are new to it.".into(),
    }
}
fn questions(app: &mut App, list: Vec<Question>) {
    ask(
        app,
        AskEv::Questions {
            questions: list,
            cost: money(70_000),
        },
    );
}
fn asked(n: usize) -> (App, Rx) {
    let (mut app, mut rx) = app();
    approve_asking(&mut app, &mut rx);
    ask(&mut app, AskEv::Running);
    questions(&mut app, (1..=n).map(|i| question(i, 2)).collect());
    assert_eq!(app.screen, Screen::Ask);
    (app, rx)
}
fn decided(rx: &mut Rx) -> Vec<Answer> {
    match rx.try_recv() {
        Ok(Cmd::Decide(answers)) => answers,
        other => panic!("expected the answers, got {other:?}"),
    }
}
fn option(index: usize) -> Answer {
    Answer::Option { index }
}

#[test]
fn the_price_screen_offers_asking_first_and_skipping_prices_a_plain_combine() {
    let (mut app, mut rx) = app();
    app.tab = app.combine_tab();
    key(&mut app, KeyCode::Enter);
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombineAsking)));
    price(&mut app, &["Your questions", "Squad Leader"]);
    let text = screen(&mut app);
    for want in [
        "▸ [Enter] Approve this price and ask me first (recommended)",
        "[s]     Skip the questions, just combine",
        "[Esc]   Cancel; nothing is sent",
        "about 30 seconds",
        "up to 5 questions",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
    ch(&mut app, 's');
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombine)));
    assert_eq!(app.screen, Screen::Pricing(Kind::Combine));
    price(&mut app, &["Squad Leader"]);
    let text = screen(&mut app);
    assert!(
        text.contains("Approve this price and start (recommended)") && !text.contains("Skip the"),
        "{text}"
    );
    key(&mut app, KeyCode::Enter);
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
    assert_eq!(app.screen, Screen::Results);
}

#[test]
fn escape_on_the_price_or_while_repricing_sends_nothing_further() {
    let (mut app, mut rx) = app();
    app.tab = app.combine_tab();
    key(&mut app, KeyCode::Enter);
    rx.try_recv().unwrap();
    price(&mut app, &["Your questions", "Squad Leader"]);
    key(&mut app, KeyCode::Esc);
    assert!(matches!(rx.try_recv(), Ok(Cmd::Decline)));
    assert_eq!(app.screen, Screen::Results);
    key(&mut app, KeyCode::Enter);
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombineAsking)));
    price(&mut app, &["Your questions", "Squad Leader"]);
    ch(&mut app, 's');
    rx.try_recv().unwrap();
    key(&mut app, KeyCode::Esc);
    assert!(matches!(rx.try_recv(), Ok(Cmd::Decline)));
    assert_eq!(app.screen, Screen::Results);
    assert!(screen(&mut app).contains("Combine into the Ultimate PRD"));
}

#[test]
fn a_quote_without_a_question_line_reads_as_today_and_still_takes_questions() {
    let (mut app, mut rx) = app();
    app.tab = app.combine_tab();
    key(&mut app, KeyCode::Enter);
    rx.try_recv().unwrap();
    price(&mut app, &["Squad Leader"]);
    let text = screen(&mut app);
    assert!(
        text.contains("Approve this price and start (recommended)") && !text.contains("ask me"),
        "{text}"
    );
    ch(&mut app, 's');
    assert!(rx.try_recv().is_err());
    key(&mut app, KeyCode::Enter);
    assert!(matches!(rx.try_recv(), Ok(Cmd::Approve)));
    assert!(!screen(&mut app).contains("disagreed"));
    // Should the engine ask all the same, the user can still answer.
    questions(&mut app, vec![question(1, 2)]);
    assert_eq!(app.screen, Screen::Ask);
}

#[test]
fn yolo_and_the_code_modes_combine_without_asking() {
    let (mut app, mut rx) = app();
    app.set_yolo(true, None, 5.0);
    app.tab = app.combine_tab();
    key(&mut app, KeyCode::Enter);
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombine)));

    for mode in [
        squad::modes::Mode::Review,
        squad::modes::Mode::Feature,
        squad::modes::Mode::Design,
    ] {
        let (mut app, mut rx) = app_with(Look::plain());
        app.mode = mode;
        app.tab = app.combine_tab();
        key(&mut app, KeyCode::Enter);
        assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombine)), "{mode:?}");
    }
}

#[test]
fn finding_shows_elapsed_time_and_a_skip_says_why_and_carries_on() {
    let (mut app, mut rx) = app();
    approve_asking(&mut app, &mut rx);
    ask(&mut app, AskEv::Running);
    app.set_clock(Duration::from_secs(12));
    let text = screen(&mut app);
    assert!(
        text.contains("finding where the writers disagreed") && text.contains("12s"),
        "{text}"
    );
    ask(&mut app, AskEv::Retrying("HTTP 429, retrying".into()));
    assert!(screen(&mut app).contains("429"));
    // Retrying a writer would drop the pending combine.
    ch(&mut app, 'r');
    ch(&mut app, 'n');
    assert!(rx.try_recv().is_err());
    ask(
        &mut app,
        AskEv::Skipped {
            reason: "The writers agreed on what matters.".into(),
            cost: money(70_000),
        },
    );
    assert_eq!(app.screen, Screen::Results);
    assert!(screen(&mut app).contains("The writers agreed on what matters."));
    combine(&mut app, CombineEv::Running);
    assert!(screen(&mut app).contains("The Squad Leader is writing"));
    assert!(rx.try_recv().is_err());
    assert_eq!(app.spent(), 3000 + 70_000);
}

#[test]
fn answering_in_order_reviews_and_sends_once() {
    let (mut app, mut rx) = asked(3);
    let text = screen(&mut app);
    for want in [
        "Question 1 of 3",
        "Who is question 1 for?",
        "▸ 1  Choice 1 of 1 (recommended) · 2 of 3 writers",
        "2  Choice 2 of 1 · 1 of 3 writers",
        "3  Something else (type it)",
        "4  Let the Squad Leader decide",
        "What it means: Picking 1",
        "Why the leader recommends it: Most players are new to it.",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
    key(&mut app, KeyCode::Down);
    assert!(screen(&mut app).contains("What it means: Picking 2"));
    key(&mut app, KeyCode::Enter);
    assert!(screen(&mut app).contains("Question 2 of 3"));
    // Left keeps the earlier answer.
    key(&mut app, KeyCode::Left);
    assert!(screen(&mut app).contains("▸ 2  Choice 2 of 1"));
    key(&mut app, KeyCode::Enter);
    ch(&mut app, '4');
    key(&mut app, KeyCode::Enter);
    // Up from the first row wraps to "Let the Squad Leader decide".
    key(&mut app, KeyCode::Up);
    assert!(screen(&mut app).contains("▸ 4  Let the Squad Leader decide"));
    ch(&mut app, '1');
    key(&mut app, KeyCode::Enter);
    let text = screen(&mut app);
    for want in [
        "Review your answers",
        "Choice 2 of 1",
        "The Squad Leader decides",
        "Choice 1 of 3",
        "▸ [Enter] Combine with these answers (recommended)",
        "Go back and change one",
        "Step out",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
    assert!(rx.try_recv().is_err());
    key(&mut app, KeyCode::Enter);
    assert_eq!(decided(&mut rx), [option(1), Answer::Leader, option(0)]);
    assert_eq!(app.screen, Screen::Results);
    assert_eq!(app.tab, app.combine_tab());
    assert!(screen(&mut app).contains("Your answers are sent"));
    key(&mut app, KeyCode::Enter);
    assert!(rx.try_recv().is_err(), "no second send");
    combine(&mut app, CombineEv::Running);
    assert!(screen(&mut app).contains("The Squad Leader is writing"));
}

#[test]
fn the_review_goes_back_to_change_one() {
    let (mut app, mut rx) = asked(3);
    ch(&mut app, 'a');
    key(&mut app, KeyCode::Left);
    assert!(screen(&mut app).contains("Question 3 of 3"));
    ch(&mut app, '2');
    key(&mut app, KeyCode::Enter);
    assert!(screen(&mut app).contains("Review your answers"));
    // A number jumps to that question and comes back to the review.
    ch(&mut app, '1');
    assert!(screen(&mut app).contains("Question 1 of 3"));
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    typed(&mut app, "bees only");
    key(&mut app, KeyCode::Enter);
    assert!(screen(&mut app).contains("\"bees only\""));
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        decided(&mut rx),
        [
            Answer::Custom {
                text: "bees only".into()
            },
            option(0),
            option(1)
        ]
    );
}

#[test]
fn a_takes_every_remaining_recommended_answer_and_keeps_the_given_ones() {
    let (mut app, mut rx) = asked(4);
    ch(&mut app, '2');
    key(&mut app, KeyCode::Enter);
    ch(&mut app, 'a');
    assert!(screen(&mut app).contains("Review your answers"));
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        decided(&mut rx),
        [option(1), option(0), option(0), option(0)]
    );
}

#[test]
fn typing_is_plain_text_editing_with_a_limit_and_paste() {
    let (mut app, mut rx) = asked(1);
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    let text = screen(&mut app);
    assert!(
        text.contains("your own answer") && text.contains("0 of 300 characters"),
        "{text}"
    );
    key(&mut app, KeyCode::Enter);
    assert!(screen(&mut app).contains("Type something first"));
    // Letters and digits are text: no shortcuts fire.
    typed(&mut app, "a q s 1 Y x?");
    assert!(!app.quit && !app.yolo && app.screen == Screen::Ask);
    app.update(press(KeyCode::Char('u'), KeyModifiers::CONTROL));
    typed(&mut app, "helo 🐝");
    key(&mut app, KeyCode::Left);
    key(&mut app, KeyCode::Left);
    key(&mut app, KeyCode::Left);
    ch(&mut app, 'l');
    key(&mut app, KeyCode::End);
    key(&mut app, KeyCode::Backspace);
    key(&mut app, KeyCode::Home);
    key(&mut app, KeyCode::Delete);
    ch(&mut app, 'H');
    app.update(Msg::Paste("\n蜂\tok".into()));
    assert!(screen(&mut app).contains("H 蜂 okello"));
    // Esc leaves typing, keeps the draft, and saves nothing.
    key(&mut app, KeyCode::Esc);
    assert!(screen(&mut app).contains("Something else (type it)"));
    assert_eq!(app.screen, Screen::Ask);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::End);
    app.update(Msg::Paste("z".repeat(1000)));
    ch(&mut app, '!');
    assert!(screen(&mut app).contains("300 of 300 characters"));
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    match &decided(&mut rx)[0] {
        Answer::Custom { text } => {
            assert_eq!(text.chars().count(), CUSTOM_CHARS);
            assert!(!text.contains('!') && !text.contains('\n'));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn stepping_out_loses_nothing_and_answer_brings_it_back() {
    let (mut app, mut rx) = asked(2);
    ch(&mut app, '2');
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.screen, Screen::Results);
    let text = screen(&mut app);
    for want in [
        "Waiting for your answers",
        "1 of 2 answered",
        "▸ 1  Answer the questions (recommended)",
        "2  Cancel the combine",
        "Quit",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
    // Later events do not yank the user back or replace the questions.
    questions(&mut app, vec![question(9, 2)]);
    ask(&mut app, AskEv::Running);
    ask(
        &mut app,
        AskEv::Skipped {
            reason: "late".into(),
            cost: money(9),
        },
    );
    assert_eq!(app.screen, Screen::Results);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Ask);
    assert!(screen(&mut app).contains("Question 2 of 2"));
    assert_eq!(app.spent(), 3000 + 70_000);
    assert!(rx.try_recv().is_err());
}

#[test]
fn cancelling_drops_the_combine_and_it_can_be_picked_again() {
    let (mut app, mut rx) = asked(2);
    key(&mut app, KeyCode::Esc);
    ch(&mut app, '2');
    assert!(matches!(rx.try_recv(), Ok(Cmd::Decline)));
    combine(
        &mut app,
        CombineEv::Failed {
            reason: "Cancelled before the combine. Only the question call was charged.".into(),
            cost: Cost::default(),
        },
    );
    let text = screen(&mut app);
    assert!(
        text.contains("Only the question call was charged") && !text.contains("failed"),
        "{text}"
    );
    assert_eq!(app.spent(), 3000 + 70_000);
    key(&mut app, KeyCode::Enter);
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombineAsking)));
    price(&mut app, &["Your questions", "Squad Leader"]);
    key(&mut app, KeyCode::Enter);
    rx.try_recv().unwrap();
    questions(&mut app, vec![question(1, 2)]);
    assert!(screen(&mut app).contains("Question 1 of 1"));
    // The first call's money stays counted beside the second's.
    assert_eq!(app.spent(), 3000 + 140_000);
}

#[test]
fn another_screen_gets_a_banner_and_opens_the_questions_when_left() {
    for leave in [KeyCode::Esc, KeyCode::Char('A')] {
        let (mut app, mut rx) = app();
        approve_asking(&mut app, &mut rx);
        ask(&mut app, AskEv::Running);
        app.tab = 0;
        ch(&mut app, 'o');
        assert_eq!(app.screen, Screen::Reader);
        questions(&mut app, vec![question(1, 2)]);
        assert_eq!(app.screen, Screen::Reader, "not yanked out");
        assert!(screen(&mut app).contains("Your questions are ready · Shift+A to answer"));
        ch(&mut app, 'j');
        assert_eq!(app.screen, Screen::Reader);
        key(&mut app, leave);
        assert_eq!(app.screen, Screen::Ask, "{leave:?}");
        assert!(!screen(&mut app).contains("Your questions are ready"));
    }
}

#[test]
fn yolo_turned_on_while_waiting_answers_nothing_and_quit_still_works() {
    let (mut app, mut rx) = asked(2);
    key(&mut app, KeyCode::Esc);
    ch(&mut app, 'Y');
    assert!(app.yolo);
    app.set_clock(Duration::from_secs(60));
    app.update(Msg::Tick);
    assert!(rx.try_recv().is_err());
    assert!(screen(&mut app).contains("Answer the questions"));
    ch(&mut app, 'q');
    assert!(app.quit);
    let (mut app, _rx) = asked(1);
    app.update(press(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(app.quit);
}

#[test]
fn a_new_plan_and_engine_failures_clear_the_questions() {
    let (mut app, _rx) = asked(2);
    combine(
        &mut app,
        CombineEv::Failed {
            reason: "HTTP 500".into(),
            cost: Cost::default(),
        },
    );
    assert_eq!(app.screen, Screen::Results);
    assert!(screen(&mut app).contains("The combine failed"));
    ch(&mut app, 'n');
    assert_eq!(app.screen, Screen::Idea);
    assert_eq!(app.spent(), 0);
    questions(&mut app, vec![question(1, 2)]);
    assert_eq!(app.screen, Screen::Idea, "a late event opens nothing");
}

#[test]
fn run_json_carries_the_question_call_as_its_own_stage() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().to_path_buf();
    let (mut app, mut rx) = app();
    app.update(Msg::Engine(Ev::Started {
        folder: folder.clone(),
    }));
    approve_asking(&mut app, &mut rx);
    app.set_clock(Duration::from_secs(25));
    questions(&mut app, vec![question(1, 2)]);
    app.set_clock(Duration::from_secs(600));
    ch(&mut app, 'a');
    key(&mut app, KeyCode::Enter);
    combine(&mut app, CombineEv::Running);
    app.set_clock(Duration::from_secs(700));
    combine(
        &mut app,
        CombineEv::Done {
            text: "# U".into(),
            warning: None,
            cost: money(200_000),
            path: folder.join("u.md"),
        },
    );
    let costs: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(folder.join("run.json")).unwrap()).unwrap();
    let stage = |name: &str| {
        costs["stages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["stage"] == name)
            .unwrap()
            .clone()
    };
    assert_eq!(stage("ask")["micros"], 70_000);
    assert_eq!(stage("ask")["secs"], 25);
    assert_eq!(stage("combine")["micros"], 200_000);
    assert_eq!(stage("combine")["secs"], 100, "waiting is not combining");
    assert_eq!(costs["total_micros"], 273_000);
}

/// The longest texts the parser lets through, in the given glyph.
fn longest(glyph: &str) -> Question {
    let fill = |head: &str, n: usize| {
        let mut s = head.to_owned();
        while s.chars().count() < n {
            s.push_str(glyph);
        }
        s.chars().take(n).collect::<String>()
    };
    Question {
        question: fill("Q? ", 300),
        options: (1..=4)
            .map(|i| AskOption {
                label: fill(&format!("L{i} "), 80),
                means: fill("M ", 300),
                votes: 3,
            })
            .collect(),
        why_first: fill("W ", 300),
    }
}

fn no_colour() -> Look {
    let mut look = Look::plain();
    look.no_color = true;
    look
}

#[test]
fn the_longest_texts_never_hide_a_choice_or_a_key() {
    for glyph in ["word ", "蜂蜜", "🐝", "x"] {
        for (w, h) in [(80, 24), (40, 24), (60, 20)] {
            let (mut app, mut rx) = app_with(no_colour());
            approve_asking(&mut app, &mut rx);
            let mut long = longest(glyph);
            long.why_first = long.why_first.chars().take(290).collect::<String>() + " ZZEND";
            questions(&mut app, vec![long; 5]);
            let see = |app: &mut App, what: &[&str]| {
                let text = screen_at(app, w, h);
                for want in what {
                    assert!(text.contains(want), "{glyph} {w}x{h} {want}:\n{text}");
                }
                for row in text.lines() {
                    assert!(
                        squad_ui::text::display_width(row) <= usize::from(w),
                        "{glyph} {w}x{h}: {row}"
                    );
                }
                text
            };
            let choices = [
                "1  L1",
                "2  L2",
                "3  L3",
                "4  L4",
                "5  Something else",
                "6  Let the Squad",
                "(recommended)",
                "Enter",
                "Esc",
                "Question 1 of 5",
                "Q?",
            ];
            let text = see(&mut app, &choices);
            assert!(text.contains("▸ 1  L1"), "{text}");
            assert!(text.contains("PgDn"), "more to read is said: {text}");
            assert!(!text.contains("ZZEND"), "{text}");
            // Scrolling reaches the reason, and the choices stay.
            for _ in 0..200 {
                key(&mut app, KeyCode::PageDown);
                see(&mut app, &["1  L1", "6  Let the Squad"]);
            }
            see(&mut app, &["ZZEND", "1  L1", "6  Let the Squad"]);
            for n in ['2', '5', '6'] {
                ch(&mut app, n);
                see(
                    &mut app,
                    &["1  L1", "5  Something else", "6  Let the Squad"],
                );
            }
            ch(&mut app, '5');
            key(&mut app, KeyCode::Enter);
            app.update(Msg::Paste(glyph.repeat(300)));
            see(
                &mut app,
                &["Type your answer", "characters", "Enter", "Esc"],
            );
            key(&mut app, KeyCode::Enter);
            see(&mut app, &["Question 2 of 5"]);
            ch(&mut app, 'a');
            let keys = ["[Enter] Combine", "[←]", "[Esc]", "1. Q?"];
            see(&mut app, &keys);
            for _ in 0..40 {
                key(&mut app, KeyCode::PageDown);
            }
            see(&mut app, &["[Enter] Combine", "[Esc]", "L1"]);
        }
    }
}

#[test]
fn a_short_terminal_keeps_every_choice() {
    let (mut app, mut rx) = app();
    approve_asking(&mut app, &mut rx);
    questions(&mut app, vec![longest("word ")]);
    let text = screen_at(&mut app, 60, 14);
    for want in ["▸ 1  L1", "4  L4", "5  Something", "6  Let", "Enter"] {
        assert!(text.contains(want), "{want}:\n{text}");
    }
}

#[test]
fn no_new_plan_while_the_combine_waits_on_questions() {
    for waiting in [false, true] {
        let (mut app, mut rx) = app();
        app.tab = app.combine_tab();
        key(&mut app, KeyCode::Enter);
        rx.try_recv().unwrap();
        // The price alone, with no "pricing" event before it: the ask phase has to hold by itself.
        app.update(Msg::Engine(Ev::Quote {
            requires_price_approval: false,
            kind: Kind::Combine,
            quote: quote(&["Your questions", "Squad Leader"]),
            skipped: vec![],
        }));
        key(&mut app, KeyCode::Enter);
        rx.try_recv().unwrap();
        if waiting {
            questions(&mut app, vec![question(1, 2)]);
            key(&mut app, KeyCode::Esc);
        }
        ch(&mut app, 'n');
        assert_eq!(app.screen, Screen::Results, "waiting {waiting}");
        let text = screen(&mut app);
        assert!(
            text.contains("Finish or cancel the combine first."),
            "waiting {waiting}: {text}"
        );
        assert!(rx.try_recv().is_err());
        ch(&mut app, 'q');
        assert!(app.quit);
    }
}

#[test]
fn cancel_while_finding_books_the_late_cost_and_combine_can_be_picked_again() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().to_path_buf();
    let (mut app, mut rx) = app();
    app.update(Msg::Engine(Ev::Started {
        folder: folder.clone(),
    }));
    approve_asking(&mut app, &mut rx);
    ask(&mut app, AskEv::Running);
    let text = screen(&mut app);
    for want in [
        "▸ 1  Keep waiting for the questions (recommended)",
        "2  Cancel the combine",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
    // Enter keeps waiting.
    key(&mut app, KeyCode::Enter);
    assert!(rx.try_recv().is_err());
    ch(&mut app, '2');
    assert!(matches!(rx.try_recv(), Ok(Cmd::Decline)));
    ask(
        &mut app,
        AskEv::Skipped {
            reason: "Cancelled.".into(),
            cost: money(40_000),
        },
    );
    combine(
        &mut app,
        CombineEv::Failed {
            reason: "Cancelled before the combine. Only the question call was charged.".into(),
            cost: Cost::default(),
        },
    );
    assert_eq!(app.spent(), 3000 + 40_000);
    let costs: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(folder.join("run.json")).unwrap()).unwrap();
    assert!(
        costs["stages"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["stage"] == "ask" && s["micros"] == 40_000),
        "{costs}"
    );
    assert_eq!(costs["total_micros"], 43_000);
    assert!(screen(&mut app).contains("Only the question call was charged"));
    key(&mut app, KeyCode::Enter);
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombineAsking)));
}

#[test]
fn a_very_short_terminal_still_shows_the_question_or_takes_no_answer() {
    let (mut app, mut rx) = app();
    approve_asking(&mut app, &mut rx);
    questions(&mut app, vec![question(1, 4)]);
    for h in [13, 12, 11] {
        let text = screen_at(&mut app, 60, h);
        assert!(text.contains("Who is question 1 for?"), "{h}:\n{text}");
        assert!(text.contains("▸ 1  Choice 1"), "{h}:\n{text}");
    }
    // The choices follow the highlighted one.
    ch(&mut app, '6');
    let text = screen_at(&mut app, 60, 11);
    assert!(
        text.contains("▸ 6  Let the Squad") && text.contains("Who is question 1"),
        "{text}"
    );
    ch(&mut app, '1');
    let text = screen_at(&mut app, 60, 5);
    assert!(text.contains("Make the window taller"), "{text}");
    key(&mut app, KeyCode::Enter);
    ch(&mut app, 'a');
    key(&mut app, KeyCode::Enter);
    assert!(rx.try_recv().is_err());
    assert!(screen(&mut app).contains("Question 1 of 1"));
    screen_at(&mut app, 60, 5);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.screen, Screen::Results);
}
