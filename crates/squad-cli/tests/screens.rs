//! Keyboard flow of the screens, driven as a state machine and read back from the rendered buffer.
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use squad::{
    app::{App, Look, Msg, Screen},
    config::Member,
    engine::{Cmd, CombineEv, Ev, Kind, MemberEv},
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
fn app() -> (App, UnboundedReceiver<Cmd>) {
    let (tx, rx) = unbounded_channel();
    let members = ["gemini", "opus", "gpt", "grok", "deepseek", "kimi"]
        .map(|n| Member {
            nick: n.into(),
            model: format!("~v/{n}-latest"),
        })
        .to_vec();
    (App::new(Look::plain(), members, tx), rx)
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
    assert!(text.contains("What do you want to build?"), "{text}");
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
        app.combine_tab(),
        "left of the first tab wraps to Combine"
    );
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
    app.update(key(KeyCode::Enter));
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
    app.update(key(KeyCode::Enter));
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
    app.update(key(KeyCode::Enter));
    assert!(rx.try_recv().is_err(), "locked: Enter sends nothing");
    assert!(screen(&mut app, 100, 30).contains("Locked"));
    app.update(Msg::Engine(Ev::Member(5, fail())));
    assert!(app.combine_unlocked());
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombine)));
    // Priced, approved, and the Ultimate PRD opens by itself when it lands.
    app.update(Msg::Engine(Ev::Quote {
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
    assert_eq!(app.screen, Screen::Reader);
    assert!(screen(&mut app, 100, 30).contains("The final word"));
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
