//! Model Debate screens at 80x24 and 160x45, driven as a state machine with injected engine events.
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use squad::{
    app::{App, Look, Msg, Screen},
    config::Member,
    debate::{
        Phase,
        rules::{self, JUDGE, MODEL_A, MODEL_B},
        runner::{DebateCmd, DebateEv, ModelRow, TurnEv},
    },
    engine::{Cmd, Ev},
    money::{Cost, Quote, QuoteLine},
};
use squad_ui::{
    fx::{ColorTier, FxLevel, ThemeMode},
    theme::Theme,
};
use std::time::Duration;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

const SIZES: [(u16, u16); 2] = [(80, 24), (160, 45)];
const VERDICT: &str = "WINNER: A\nROUND 1: A=8 B=6\nROUND 2: A=7 B=7\nROUND 3: A=9 B=5\nSTRONGEST_A: Tabs respect every reader's width.\nSTRONGEST_B: Spaces never drift.\nWOULD_CHANGE: Data on editor defaults.\nREASON: A answered each rebuttal.";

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

fn look(level: FxLevel) -> Look {
    if level == FxLevel::Off {
        return Look::plain();
    }
    Look {
        theme: Theme::with_mode(ColorTier::TrueColor, ThemeMode::Dark),
        level,
        no_color: false,
        ansi16: false,
    }
}

fn debate_app(level: FxLevel) -> (App, UnboundedReceiver<Cmd>) {
    let (tx, rx) = unbounded_channel();
    let members = vec![Member {
        nick: "gpt".into(),
        model: MODEL_A.into(),
    }];
    let mut app = App::new(look(level), members, tx);
    app.update(key(KeyCode::Char('6')));
    assert_eq!(app.screen, Screen::Debate);
    (app, rx)
}

fn row(id: &str, p: f64, o: f64) -> ModelRow {
    ModelRow {
        id: id.into(),
        label: rules::label(id),
        prompt_m: p,
        output_m: o,
        context: 1_000_000,
    }
}

fn catalog() -> DebateEv {
    DebateEv::Catalog(vec![
        row("~anthropic/claude-haiku-latest", 1.0, 5.0),
        row(JUDGE, 5.0, 25.0),
        row(MODEL_B, 2.0, 12.0),
        row(MODEL_A, 2.5, 10.0),
        row("~x-ai/grok-latest", 0.2, 0.5),
        row("~meta/free-latest", 0.0, 0.0),
    ])
}

fn text(app: &mut App, width: u16, height: u16) -> String {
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

fn ev(app: &mut App, event: DebateEv) {
    app.update(Msg::Engine(Ev::Debate(event)));
}

fn phase(app: &App) -> Phase {
    app.debate().unwrap().phase
}

fn type_text(app: &mut App, s: &str) {
    for c in s.chars() {
        app.update(key(KeyCode::Char(c)));
    }
}

/// Through the three picks and the rounds, to the question box.
fn to_prompt(app: &mut App) {
    ev(app, catalog());
    for _ in 0..3 {
        app.update(key(KeyCode::Enter));
    }
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(app), Phase::Prompt);
}

fn quote() -> Quote {
    Quote {
        title: "Model Debate: 3 rounds, GPT vs Gemini".into(),
        lines: vec![
            QuoteLine {
                label: "Debater A · 3 turns".into(),
                model: MODEL_A.into(),
                micros: 300_000,
            },
            QuoteLine {
                label: "Debater B · 3 turns".into(),
                model: MODEL_B.into(),
                micros: 200_000,
            },
            QuoteLine {
                label: "Judge".into(),
                model: JUDGE.into(),
                micros: 400_000,
            },
        ],
        contingent: vec![],
        extra: None,
    }
}

fn done(text: &str, model: &str) -> TurnEv {
    TurnEv::Done {
        text: text.into(),
        model: model.into(),
        cost: Cost {
            micros: 1000,
            unknown: false,
        },
        warning: None,
    }
}

fn turn(app: &mut App, i: usize, body: &str) {
    let model = if rules::speaker(i) == rules::Side::A {
        MODEL_A
    } else {
        MODEL_B
    };
    ev(app, DebateEv::Turn(i, TurnEv::Running));
    ev(
        app,
        DebateEv::Turn(
            i,
            TurnEv::Prompt {
                label: format!("Round {}", rules::round_of(i)),
                model: model.into(),
                system: Some("You are a debater.".into()),
                user: format!("THE DEBATE SO FAR: turn {i}"),
            },
        ),
    );
    ev(app, DebateEv::Turn(i, TurnEv::Text(body.into())));
    ev(app, DebateEv::Turn(i, done(body, model)));
}

/// To the live screen, with the question typed and approved.
fn to_live(app: &mut App) {
    to_prompt(app);
    type_text(app, "Tabs or spaces?");
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(app), Phase::Pricing { summary: false });
    ev(
        app,
        DebateEv::Quote {
            quote: quote(),
            summary: false,
        },
    );
    assert_eq!(phase(app), Phase::Consent { summary: false });
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(app), Phase::Live);
}

#[test]
fn the_menu_item_opens_the_picker_with_recommended_defaults_marked() {
    for (w, h) in SIZES {
        let (mut app, mut rx) = debate_app(FxLevel::Off);
        assert!(matches!(rx.try_recv(), Ok(Cmd::Debate(DebateCmd::Catalog))));
        assert!(text(&mut app, w, h).contains("Loading the model list"));
        ev(&mut app, catalog());
        let t = text(&mut app, w, h);
        for want in [
            "Pick model 1 of 3",
            "GPT Sol (recommended)",
            "Gemini Neon",
            "in /",
        ] {
            assert!(t.contains(want), "{w}x{h} {want}\n{t}");
        }
        assert!(t.contains("▸ GPT Sol"), "the default is preselected\n{t}");
        // Type-ahead narrows the list.
        type_text(&mut app, "grok");
        let t = text(&mut app, w, h);
        assert!(t.contains("Grok") && !t.contains("Gemini Neon"), "{t}");
        type_text(&mut app, "zzz");
        assert!(text(&mut app, w, h).contains("No model matches"));
    }
}

#[test]
fn model_two_never_offers_model_one_and_the_judge_defaults_to_opus() {
    for (w, h) in SIZES {
        let (mut app, _rx) = debate_app(FxLevel::Off);
        ev(&mut app, catalog());
        app.update(key(KeyCode::Enter));
        assert_eq!(phase(&app), Phase::Pick(1));
        let t = text(&mut app, w, h);
        assert!(
            t.contains("Pick model 2 of 3") && t.contains("Gemini Neon (recommended)"),
            "{t}"
        );
        assert!(!t.contains("openai/gpt-sol"), "model 1 is excluded\n{t}");
        app.update(key(KeyCode::Enter));
        let t = text(&mut app, w, h);
        assert!(
            t.contains("Pick the judge") && t.contains("Claude Opus (recommended)"),
            "{t}"
        );
        assert!(t.contains("third company"), "{t}");
        // Esc steps back one pick.
        app.update(key(KeyCode::Esc));
        assert_eq!(phase(&app), Phase::Pick(1));
    }
}

#[test]
fn rounds_default_to_three_and_go_up_to_ten() {
    for (w, h) in SIZES {
        let (mut app, _rx) = debate_app(FxLevel::Off);
        ev(&mut app, catalog());
        for _ in 0..3 {
            app.update(key(KeyCode::Enter));
        }
        assert_eq!(phase(&app), Phase::Rounds);
        let t = text(&mut app, w, h);
        assert!(
            t.contains("How many rounds?") && t.contains("▸ 3 rounds (recommended)"),
            "{t}"
        );
        assert!(t.contains("1 round") && t.contains("10 rounds"), "{t}");
        type_text(&mut app, "10");
        let t = text(&mut app, w, h);
        assert!(t.contains("▸ 10 rounds") && !t.contains("3 rounds"), "{t}");
        app.update(key(KeyCode::Enter));
        assert_eq!(app.debate().unwrap().rounds, 10);
        assert_eq!(phase(&app), Phase::Prompt);
    }
}

#[test]
fn the_prompt_box_shows_a_faded_hint_that_rotates_while_empty() {
    for (w, h) in SIZES {
        let (mut app, _rx) = debate_app(FxLevel::Full);
        to_prompt(&mut app);
        app.set_clock(Duration::ZERO);
        let t = text(&mut app, w, h);
        assert!(t.contains("What should they debate?"), "{t}");
        let first = app.debate().unwrap().hint();
        assert!(t.contains(first), "{first}\n{t}");
        assert!(app.animating(), "the hint rotates by itself");
        app.set_clock(Duration::from_secs(rules::HINT_SECONDS + 1));
        let t = text(&mut app, w, h);
        let second = app.debate().unwrap().hint();
        assert_ne!(first, second);
        assert!(t.contains(second) && !t.contains(first), "{second}\n{t}");
        // Typing replaces the hint; Enter sends the question for pricing.
        type_text(&mut app, "Cats or dogs at the office?");
        let t = text(&mut app, w, h);
        assert!(
            t.contains("Cats or dogs at the office?") && !t.contains(second),
            "{t}"
        );
        assert!(!app.animating(), "a typed question stops the rotation");
    }
}

#[test]
fn reduced_motion_keeps_the_first_hint_still() {
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_prompt(&mut app);
    assert!(!app.animating());
    let first = app.debate().unwrap().hint();
    assert!(text(&mut app, 80, 24).contains(first));
}

#[test]
fn the_question_is_priced_then_approved_and_yolo_skips_the_screen() {
    let (mut app, mut rx) = debate_app(FxLevel::Off);
    let _ = rx.try_recv();
    to_prompt(&mut app);
    type_text(&mut app, "  Tabs or spaces?  ");
    app.update(key(KeyCode::Enter));
    let Ok(Cmd::Debate(DebateCmd::Prepare(setup, _))) = rx.try_recv() else {
        panic!("a price was asked for")
    };
    assert_eq!(setup.prompt, "Tabs or spaces?");
    assert_eq!(
        (setup.a.as_str(), setup.b.as_str(), setup.judge.as_str()),
        (MODEL_A, MODEL_B, JUDGE)
    );
    assert_eq!(setup.rounds, 3);
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: false,
        },
    );
    for (w, h) in SIZES {
        let t = text(&mut app, w, h);
        for want in [
            "Worst-case total",
            "Judge",
            "Approve this price and start (recommended)",
            "Esc",
        ] {
            assert!(t.contains(want), "{w}x{h} {want}\n{t}");
        }
    }
    assert!(rx.try_recv().is_err(), "nothing is approved yet");
    app.update(key(KeyCode::Esc));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Debate(DebateCmd::Decline))));
    assert_eq!(phase(&app), Phase::Prompt);

    // With YOLO on, the same quote is approved on its own.
    let (tx, mut rx) = unbounded_channel();
    let mut app = App::new(look(FxLevel::Off), vec![], tx);
    app.set_yolo(true, None, 150.0);
    app.update(key(KeyCode::Char('6')));
    let _ = rx.try_recv();
    to_prompt(&mut app);
    type_text(&mut app, "Tabs or spaces?");
    app.update(key(KeyCode::Enter));
    assert!(matches!(
        rx.try_recv(),
        Ok(Cmd::Debate(DebateCmd::Prepare(_, _)))
    ));
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: false,
        },
    );
    assert_eq!(phase(&app), Phase::Live);
    assert!(matches!(rx.try_recv(), Ok(Cmd::Debate(DebateCmd::Approve))));
}

#[test]
fn the_live_debate_shows_both_sides_wide_and_one_side_narrow() {
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_live(&mut app);
    turn(&mut app, 0, "Tabs are accessible to everyone.");
    ev(&mut app, DebateEv::Turn(1, TurnEv::Running));
    ev(
        &mut app,
        DebateEv::Turn(1, TurnEv::Text("Spaces never drift.".into())),
    );
    let wide = text(&mut app, 160, 45);
    for want in [
        "Round 1 of 3",
        "A · GPT Sol · Tabs",
        "B · Gemini Neon · spaces",
        "Tabs are accessible to everyone.",
        "Spaces never drift.",
        "fires back",
    ] {
        assert!(wide.contains(want), "{want}\n{wide}");
    }
    // Narrow: the side that speaks is shown, Tab flips to the other.
    let narrow = text(&mut app, 80, 24);
    assert!(
        narrow.contains("Spaces never drift.") && !narrow.contains("Tabs are accessible"),
        "{narrow}"
    );
    assert!(narrow.contains("Tab for the other side"), "{narrow}");
    app.update(key(KeyCode::Tab));
    let narrow = text(&mut app, 80, 24);
    assert!(
        narrow.contains("Tabs are accessible") && !narrow.contains("Spaces never drift."),
        "{narrow}"
    );
}

#[test]
fn every_prompt_is_folded_and_p_shows_it() {
    for (w, h) in SIZES {
        let (mut app, _rx) = debate_app(FxLevel::Off);
        to_live(&mut app);
        turn(&mut app, 0, "Tabs are accessible to everyone.");
        let t = text(&mut app, w, h);
        assert!(
            t.contains("prompt: ") && t.contains("p to show") && !t.contains("</prompt>"),
            "{t}"
        );
        assert!(!t.contains("THE DEBATE SO FAR: turn 0"));
        app.update(key(KeyCode::Char('p')));
        let t = text(&mut app, w, h);
        assert!(
            t.contains("THE DEBATE SO FAR: turn 0") && t.contains("You are a debater."),
            "{t}"
        );
    }
}

#[test]
fn the_round_counter_and_battle_cues_follow_the_debate() {
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_live(&mut app);
    ev(&mut app, DebateEv::Turn(0, TurnEv::Running));
    let t = text(&mut app, 100, 30);
    assert!(t.contains("GPT Sol opens round 1"), "{t}");
    turn(&mut app, 0, "one");
    turn(&mut app, 1, "two");
    assert!(text(&mut app, 100, 30).contains("Round 1 over!"));
    ev(&mut app, DebateEv::Turn(2, TurnEv::Running));
    let t = text(&mut app, 100, 30);
    assert!(
        t.contains("Round 2 of 3") && t.contains("GPT Sol opens round 2"),
        "{t}"
    );
}

#[test]
fn esc_offers_to_keep_going_and_a_failure_offers_the_ways_forward() {
    let (mut app, mut rx) = debate_app(FxLevel::Off);
    to_live(&mut app);
    while rx.try_recv().is_ok() {}
    ev(&mut app, DebateEv::Turn(0, TurnEv::Running));
    app.update(key(KeyCode::Esc));
    let t = text(&mut app, 100, 30);
    for want in [
        "Stop the debate?",
        "Keep going (recommended)",
        "Finish this turn, then judge what exists",
    ] {
        assert!(t.contains(want), "{want}\n{t}");
    }
    app.update(key(KeyCode::Enter));
    assert!(rx.try_recv().is_err());
    ev(
        &mut app,
        DebateEv::Turn(
            0,
            TurnEv::Failed {
                seat: None,
                reason: "OpenRouter returned HTTP 503: down".into(),
                cost: Cost::default(),
                can_fallback: true,
            },
        ),
    );
    for (w, h) in SIZES {
        let t = text(&mut app, w, h);
        for want in [
            "could not answer",
            "Try again (recommended)",
            "Swap in the fallback model",
            "judge what exists",
        ] {
            assert!(t.contains(want), "{w}x{h} {want}\n{t}");
        }
    }
    app.update(key(KeyCode::Char('2')));
    assert!(matches!(
        rx.try_recv(),
        Ok(Cmd::Debate(DebateCmd::Decide(
            squad::debate::runner::Decision::Fallback
        )))
    ));
}

#[test]
fn the_verdict_reveals_the_winner_then_who_they_were_then_the_end_options() {
    let (mut app, _rx) = debate_app(FxLevel::Full);
    to_live(&mut app);
    for i in 0..6 {
        turn(&mut app, i, &format!("argument {i}"));
    }
    ev(&mut app, DebateEv::Judge(TurnEv::Running));
    assert!(text(&mut app, 100, 30).contains("the judge is ruling"));
    ev(&mut app, DebateEv::Judge(done(VERDICT, JUDGE)));
    app.set_clock(Duration::from_secs(10));
    ev(&mut app, DebateEv::Finished);
    assert_eq!(phase(&app), Phase::Ruling);
    // 0.0 s: the judge has ruled, nothing named yet.
    let t = text(&mut app, 100, 30);
    assert!(
        t.contains("The judge has ruled") && !t.contains("wins"),
        "{t}"
    );
    // 1.5 s: the winner, fireworks, identities still hidden.
    app.set_clock(Duration::from_millis(11_500));
    let t = text(&mut app, 100, 30);
    assert!(
        t.contains("Debater A wins!") && t.contains("Revealing") && !t.contains("Debater A was"),
        "{t}"
    );
    // 3 s: who was who, plus the scores and arguments.
    app.set_clock(Duration::from_millis(13_100));
    for (w, h) in SIZES {
        let t = text(&mut app, w, h);
        for want in [
            "Debater A was GPT Sol",
            "Debater B was Gemini Neon",
            "Total",
        ] {
            assert!(t.contains(want), "{w}x{h} {want}\n{t}");
        }
    }
    let t = text(&mut app, 100, 30);
    for want in [
        "Strongest argument, Debater A",
        "What would change the outcome",
        "A answered each rebuttal.",
    ] {
        assert!(t.contains(want), "{want}\n{t}");
    }
    // The judge's own call is viewable, prompt folded.
    app.update(key(KeyCode::Char('t')));
    assert!(text(&mut app, 100, 30).contains("The judge's call"));
    app.update(key(KeyCode::Char('t')));
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(&app), Phase::End);
}

#[test]
fn enter_during_the_reveal_skips_to_the_names_first() {
    let (mut app, _rx) = debate_app(FxLevel::Full);
    to_live(&mut app);
    turn(&mut app, 0, "x");
    ev(&mut app, DebateEv::Judge(done(VERDICT, JUDGE)));
    app.set_clock(Duration::from_secs(5));
    ev(&mut app, DebateEv::Finished);
    app.update(key(KeyCode::Enter));
    assert_eq!(
        phase(&app),
        Phase::Ruling,
        "the first Enter finishes the reveal"
    );
    assert!(text(&mut app, 100, 30).contains("Debater A was GPT"));
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(&app), Phase::End);
}

#[test]
fn the_end_screen_has_the_four_options_with_summarize_recommended() {
    for (w, h) in SIZES {
        let (mut app, mut rx) = debate_app(FxLevel::Off);
        to_live(&mut app);
        for i in 0..6 {
            turn(&mut app, i, &format!("argument {i}"));
        }
        ev(&mut app, DebateEv::Judge(done(VERDICT, JUDGE)));
        ev(&mut app, DebateEv::Finished);
        app.update(key(KeyCode::Enter));
        assert_eq!(phase(&app), Phase::End);
        let t = text(&mut app, w, h);
        for want in [
            "Debater A (GPT Sol) won",
            "Start Fresh",
            "Save Log",
            "▸ 3",
            "Summarize and Save Log (recommended)",
            "Exit",
        ] {
            assert!(t.contains(want), "{w}x{h} {want}\n{t}");
        }
        while rx.try_recv().is_ok() {}
        // Summarize asks for a price first.
        app.update(key(KeyCode::Enter));
        assert!(matches!(
            rx.try_recv(),
            Ok(Cmd::Debate(DebateCmd::PrepareSummary(_, _)))
        ));
        assert_eq!(phase(&app), Phase::Pricing { summary: true });
        ev(
            &mut app,
            DebateEv::Quote {
                quote: quote(),
                summary: true,
            },
        );
        assert!(text(&mut app, w, h).contains("Before the summary is spent"));
        app.update(key(KeyCode::Esc));
        assert_eq!(phase(&app), Phase::End);
        // Start Fresh returns to the start menu.
        app.update(key(KeyCode::Char('1')));
        assert_eq!(app.screen, Screen::Menu);
        assert!(app.debate().is_none());
    }
}

#[test]
fn a_judge_answer_in_the_wrong_format_is_shown_whole() {
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_live(&mut app);
    turn(&mut app, 0, "x");
    ev(
        &mut app,
        DebateEv::Judge(done("Honestly both were fine.", JUDGE)),
    );
    ev(&mut app, DebateEv::Finished);
    let t = text(&mut app, 100, 30);
    assert!(
        t.contains("not in the requested format") && t.contains("Honestly both were fine."),
        "{t}"
    );
}

#[test]
fn a_failed_model_list_says_so_plainly_and_offers_a_retry() {
    let (mut app, mut rx) = debate_app(FxLevel::Off);
    let _ = rx.try_recv();
    ev(
        &mut app,
        DebateEv::CatalogFailed("OpenRouter returned HTTP 401".into()),
    );
    for (w, h) in SIZES {
        let t = text(&mut app, w, h);
        assert!(
            t.contains("could not load OpenRouter's model list")
                && t.contains("Try again (recommended)"),
            "{t}"
        );
    }
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Debate(DebateCmd::Catalog))));
}

/// The id of the last price asked for.
fn last_prepare_id(rx: &mut UnboundedReceiver<Cmd>) -> u64 {
    let mut id = 0;
    while let Ok(cmd) = rx.try_recv() {
        if let Cmd::Debate(DebateCmd::Prepare(_, i) | DebateCmd::PrepareSummary(_, i)) = cmd {
            id = i;
        }
    }
    assert_ne!(id, 0, "a price was asked for");
    id
}

fn stamped(id: u64, event: DebateEv) -> DebateEv {
    DebateEv::For(id, Box::new(event))
}

#[test]
fn a_late_quote_from_a_cancelled_price_is_never_shown_for_the_next_question() {
    let (mut app, mut rx) = debate_app(FxLevel::Off);
    to_prompt(&mut app);
    type_text(&mut app, "Tabs or spaces?");
    app.update(key(KeyCode::Enter));
    let first = last_prepare_id(&mut rx);
    app.update(key(KeyCode::Esc));
    assert_eq!(phase(&app), Phase::Prompt);
    app.update(key(KeyCode::Enter));
    let second = last_prepare_id(&mut rx);
    assert_ne!(first, second);
    let q = |summary| DebateEv::Quote {
        quote: quote(),
        summary,
    };
    ev(&mut app, stamped(first, q(false)));
    assert_eq!(
        phase(&app),
        Phase::Pricing { summary: false },
        "the old price is dropped"
    );
    ev(&mut app, stamped(second, q(false)));
    assert_eq!(phase(&app), Phase::Consent { summary: false });
}

#[test]
fn a_summary_that_was_stopped_never_saves_and_never_leaks_into_the_screen() {
    let (mut app, mut rx) = debate_app(FxLevel::Off);
    to_live(&mut app);
    for i in 0..6 {
        turn(&mut app, i, &format!("argument {i}"));
    }
    ev(&mut app, DebateEv::Judge(done(VERDICT, JUDGE)));
    ev(&mut app, DebateEv::Finished);
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(&app), Phase::End);
    app.update(key(KeyCode::Enter));
    let id = last_prepare_id(&mut rx);
    ev(
        &mut app,
        stamped(
            id,
            DebateEv::Quote {
                quote: quote(),
                summary: true,
            },
        ),
    );
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(&app), Phase::Summarizing);
    app.update(key(KeyCode::Esc));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Debate(DebateCmd::Approve))));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Debate(DebateCmd::Stop))));
    assert_eq!(phase(&app), Phase::End);
    // The summary lands after the Esc: it is dropped, nothing is saved.
    ev(
        &mut app,
        stamped(id, DebateEv::Summary(done("## Late", JUDGE))),
    );
    assert_eq!(phase(&app), Phase::End);
    assert!(app.debate().unwrap().saved.is_empty());
}

#[test]
fn a_failure_overlay_goes_away_when_the_judge_starts() {
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_live(&mut app);
    turn(&mut app, 0, "argument 0");
    ev(
        &mut app,
        DebateEv::Turn(
            1,
            TurnEv::Failed {
                seat: None,
                reason: "HTTP 500".into(),
                cost: Cost::default(),
                can_fallback: false,
            },
        ),
    );
    assert!(
        app.debate()
            .unwrap()
            .live
            .as_ref()
            .unwrap()
            .overlay
            .is_some()
    );
    ev(&mut app, DebateEv::Judge(TurnEv::Running));
    assert!(
        app.debate()
            .unwrap()
            .live
            .as_ref()
            .unwrap()
            .overlay
            .is_none(),
        "a stale failure panel must not stay up over the judge"
    );
}

// ---- Start Debate, the question box, saved debates, YOLO, the end screen ----

fn ctrl(c: char) -> Msg {
    Msg::Key(KeyEvent {
        code: KeyCode::Char(c),
        modifiers: KeyModifiers::CONTROL,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    })
}

fn shift_y() -> Msg {
    Msg::Key(KeyEvent {
        code: KeyCode::Char('Y'),
        modifiers: KeyModifiers::SHIFT,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    })
}

/// The app on the menu with a private working folder, so no real `.env` or saved debate leaks in.
fn quick_app(base: &std::path::Path) -> (App, UnboundedReceiver<Cmd>) {
    let (tx, rx) = unbounded_channel();
    let mut app = App::new(look(FxLevel::Off), vec![], tx);
    app.set_base(base.to_path_buf());
    app.update(key(KeyCode::Char('5')));
    assert_eq!(app.screen, Screen::Debate);
    (app, rx)
}

fn no_glitches(t: &str, ctx: &str) {
    assert!(!t.contains('\u{fe0f}'), "{ctx}: FE0F\n{t}");
    assert!(!t.contains('—'), "{ctx}: em dash\n{t}");
}

#[test]
fn start_debate_opens_the_question_box_with_the_defaults_at_both_sizes() {
    let tmp = tempfile::tempdir().unwrap();
    for (w, h) in SIZES {
        let (mut app, _rx) = quick_app(tmp.path());
        assert_eq!(phase(&app), Phase::Loading);
        ev(&mut app, catalog());
        assert_eq!(phase(&app), Phase::Prompt);
        let t = text(&mut app, w, h);
        for want in [
            "What should they debate?",
            "GPT Sol vs Gemini Neon",
            "judged by Opus",
            "3 rounds · all on low reasoning",
            "Get the price, then start (recommended)",
            "Ctrl+O",
            "Change models or rounds",
            "Back to the start menu",
        ] {
            assert!(t.contains(want), "{w}x{h} {want}\n{t}");
        }
        // The faded rotating example is still there while the box is empty.
        let hint = app.debate().unwrap().hint();
        assert!(t.contains(&hint[..hint.len().min(20)]), "{w}x{h} hint\n{t}");
        no_glitches(&t, "question box");
        assert_eq!(
            app.debate().unwrap().picks,
            [MODEL_A.to_owned(), MODEL_B.to_owned(), JUDGE.to_owned()]
        );
    }
}

#[test]
fn the_env_file_overrides_the_defaults() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(
        tmp.path().join(".env"),
        "SQUAD_DEBATE_ROUNDS=5\nSQUAD_DEBATE_MODEL_A=~x-ai/grok-latest\n",
    )
    .unwrap();
    let (mut app, _rx) = quick_app(tmp.path());
    ev(&mut app, catalog());
    let t = text(&mut app, 160, 45);
    assert!(
        t.contains("Grok vs Gemini Neon") && t.contains("5 rounds"),
        "{t}"
    );
}

#[test]
fn change_models_is_prefilled_and_returns_to_the_box_with_the_question_kept() {
    let tmp = tempfile::tempdir().unwrap();
    for (w, h) in SIZES {
        let (mut app, _rx) = quick_app(tmp.path());
        ev(&mut app, catalog());
        type_text(&mut app, "Tabs or spaces?");
        app.update(ctrl('o'));
        assert_eq!(phase(&app), Phase::Pick(0));
        let t = text(&mut app, w, h);
        assert!(t.contains("▸ GPT Sol (recommended)"), "prefilled\n{t}");
        // Pick Grok as model 1, keep the rest, rounds 3.
        type_text(&mut app, "grok");
        app.update(key(KeyCode::Enter));
        assert_eq!(phase(&app), Phase::Pick(1));
        app.update(key(KeyCode::Enter));
        app.update(key(KeyCode::Enter));
        assert_eq!(phase(&app), Phase::Rounds);
        app.update(key(KeyCode::Down));
        app.update(key(KeyCode::Enter));
        assert_eq!(phase(&app), Phase::Prompt);
        let t = text(&mut app, w, h);
        assert!(
            t.contains("Tabs or spaces?")
                && t.contains("Grok vs Gemini Neon")
                && t.contains("4 rounds"),
            "{w}x{h}\n{t}"
        );
        // Esc on the first pick goes back to the box, not the menu.
        app.update(ctrl('o'));
        app.update(key(KeyCode::Esc));
        assert_eq!(phase(&app), Phase::Prompt);
        assert_eq!(app.screen, Screen::Debate);
    }
}

#[test]
fn a_default_missing_from_the_catalog_never_dead_ends() {
    let tmp = tempfile::tempdir().unwrap();
    for (w, h) in SIZES {
        let (mut app, _rx) = quick_app(tmp.path());
        // Gemini Neon is not listed.
        ev(
            &mut app,
            DebateEv::Catalog(vec![
                row(MODEL_A, 2.5, 10.0),
                row(JUDGE, 5.0, 25.0),
                row("~google/gemini-flash-latest", 0.3, 2.0),
            ]),
        );
        assert_eq!(phase(&app), Phase::Prompt);
        type_text(&mut app, "Tabs or spaces?");
        let t = text(&mut app, w, h);
        for want in [
            "Model 2 (Gemini Neon) is not on OpenRouter right now",
            "Pick a replacement model (recommended)",
            "Change models or rounds",
        ] {
            assert!(t.contains(want), "{w}x{h} {want}\n{t}");
        }
        no_glitches(&t, "missing default");
        // Enter does not start a debate; it opens the replacement picker on model 2.
        app.update(key(KeyCode::Enter));
        assert_eq!(phase(&app), Phase::Pick(1));
        let t = text(&mut app, w, h);
        assert!(
            t.contains("not on OpenRouter right now. Pick a replacement"),
            "{t}"
        );
        type_text(&mut app, "flash");
        app.update(key(KeyCode::Enter)); // Gemini Flash
        app.update(key(KeyCode::Enter)); // judge
        app.update(key(KeyCode::Enter)); // rounds
        assert_eq!(phase(&app), Phase::Prompt);
        let t = text(&mut app, w, h);
        assert!(
            t.contains("Gemini Flash") && !t.contains("is not on OpenRouter"),
            "{t}"
        );
        app.update(key(KeyCode::Enter));
        assert_eq!(phase(&app), Phase::Pricing { summary: false });
    }
}

#[test]
fn the_picker_filter_only_says_recommended_first_when_it_is_visible() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut app, _rx) = quick_app(tmp.path());
    ev(&mut app, catalog());
    app.update(ctrl('o'));
    assert!(text(&mut app, 100, 30).contains("recommended model is first"));
    type_text(&mut app, "grok");
    let t = text(&mut app, 100, 30);
    assert!(!t.contains("recommended model is first"), "{t}");
}

fn saved_debate(base: &std::path::Path, name: &str, summary: bool) -> std::path::PathBuf {
    let dir = base.join("squad-debates").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let q = "Tabs or spaces?";
    let turns: Vec<rules::Turn> = (0..6)
        .map(|i| rules::Turn {
            backend: None,
            round: rules::round_of(i),
            side: rules::speaker(i),
            text: format!("Argument number {i}."),
        })
        .collect();
    let md = rules::log_markdown(
        q,
        [MODEL_A, MODEL_B],
        &rules::positions(q),
        JUDGE,
        3,
        &turns,
        Some(&rules::parse_verdict(VERDICT)),
    );
    std::fs::write(dir.join(format!("{name}-debate-log.md")), md).unwrap();
    if summary {
        std::fs::write(
            dir.join(format!("{name}-debate-summary.md")),
            "# Debate summary\n\nThe short version.\n",
        )
        .unwrap();
    }
    dir
}

#[test]
fn saved_debates_are_listed_tagged_and_reopen_in_the_reader() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = saved_debate(tmp.path(), "tabs-or-spaces", false);
    for (w, h) in SIZES {
        let (tx, mut rx) = unbounded_channel();
        let mut app = App::new(look(FxLevel::Off), vec![], tx);
        app.set_base(tmp.path().to_path_buf());
        app.update(key(KeyCode::Char('7')));
        assert_eq!(app.screen, Screen::Saved);
        let t = text(&mut app, w, h);
        assert!(
            t.contains("🥊") && t.contains("tabs-or-spaces") && t.contains("debate"),
            "{t}"
        );
        no_glitches(&t, "picker");
        app.update(key(KeyCode::Enter));
        assert_eq!(app.screen, Screen::Debate);
        assert_eq!(phase(&app), Phase::Saved);
        let t = text(&mut app, w, h);
        for want in [
            "Log",
            "no summary yet",
            "Argument number 0.",
            "Summarize and save (recommended)",
            "Start a new debate on the same question",
            "Back",
        ] {
            assert!(t.contains(want), "{w}x{h} {want}\n{t}");
        }
        no_glitches(&t, "saved reader");
        // Summarize is priced first.
        app.update(key(KeyCode::Enter));
        assert!(matches!(
            rx.try_recv(),
            Ok(Cmd::Debate(DebateCmd::PrepareSummary(job, _))) if job.transcript.len() == 6 && job.rounds == 3
        ));
        assert_eq!(phase(&app), Phase::Pricing { summary: true });
        ev(
            &mut app,
            DebateEv::Quote {
                quote: quote(),
                summary: true,
            },
        );
        assert_eq!(phase(&app), Phase::Consent { summary: true });
        assert!(text(&mut app, w, h).contains("Before the summary is spent"));
        // Esc cancels back to the reader.
        app.update(key(KeyCode::Esc));
        assert_eq!(phase(&app), Phase::Saved);
        // Approve for real, then the summary lands beside the log.
        app.update(key(KeyCode::Enter));
        ev(
            &mut app,
            DebateEv::Quote {
                quote: quote(),
                summary: true,
            },
        );
        app.update(key(KeyCode::Enter));
        assert_eq!(phase(&app), Phase::Summarizing);
        let log_before = std::fs::read_to_string(dir.join("tabs-or-spaces-debate-log.md")).unwrap();
        ev(
            &mut app,
            DebateEv::Summary(done("# Summary\n\nWhat was argued.", JUDGE)),
        );
        assert_eq!(phase(&app), Phase::Saved);
        let summary = dir.join("tabs-or-spaces-debate-summary.md");
        assert!(
            std::fs::read_to_string(&summary)
                .unwrap()
                .contains("What was argued.")
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("tabs-or-spaces-debate-log.md")).unwrap(),
            log_before,
            "the log is not rewritten"
        );
        let t = text(&mut app, w, h);
        assert!(
            t.contains("Saved the summary") && t.contains("What was argued."),
            "{w}x{h}\n{t}"
        );
        assert!(!t.contains("Summarize and save"), "{t}");
        assert!(
            t.contains("Start a new debate on the same question (recommended)"),
            "{t}"
        );
        // Tab flips between the summary and the log.
        app.update(key(KeyCode::Tab));
        assert!(text(&mut app, w, h).contains("Argument number 0."));
        // Esc goes back to the list.
        app.update(key(KeyCode::Esc));
        assert_eq!(app.screen, Screen::Saved);
        std::fs::remove_file(summary).unwrap();
    }
}

#[test]
fn a_saved_debate_can_start_again_on_the_same_question() {
    let tmp = tempfile::tempdir().unwrap();
    saved_debate(tmp.path(), "tabs-or-spaces", true);
    let (mut app, _rx) = quick_app(tmp.path());
    app.update(key(KeyCode::Esc));
    app.update(key(KeyCode::Char('7')));
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(&app), Phase::Saved);
    let t = text(&mut app, 80, 24);
    assert!(
        t.contains("Summary") && !t.contains("no summary yet"),
        "{t}"
    );
    app.update(key(KeyCode::Char('1')));
    assert_eq!(phase(&app), Phase::Loading);
    ev(&mut app, catalog());
    let t = text(&mut app, 160, 45);
    assert!(
        t.contains("Tabs or spaces?") && t.contains("GPT Sol vs Gemini Neon"),
        "{t}"
    );
}

#[test]
fn yolo_flips_on_every_debate_screen_and_shows_in_the_header() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut app, _rx) = quick_app(tmp.path());
    ev(&mut app, catalog());
    assert!(!text(&mut app, 100, 30).contains("YOLO on"));
    // On the question box a capital Y is text; Ctrl+Y and Tab flip it.
    app.update(shift_y());
    assert!(!app.debate().unwrap().yolo);
    assert_eq!(app.debate().unwrap().prompt, "Y");
    app.update(key(KeyCode::Backspace));
    app.update(ctrl('y'));
    assert!(app.debate().unwrap().yolo);
    assert!(text(&mut app, 100, 30).contains("YOLO on"));
    app.update(key(KeyCode::Tab));
    assert!(!app.debate().unwrap().yolo);
    // Shift+Y on a price screen: off means the next price is shown.
    app.update(ctrl('y'));
    type_text(&mut app, "Tabs or spaces?");
    app.update(key(KeyCode::Enter));
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: false,
        },
    );
    assert_eq!(
        phase(&app),
        Phase::Live,
        "YOLO approved its own price screen"
    );
    for (w, h) in SIZES {
        assert!(text(&mut app, w, h).contains("YOLO on"));
    }
    app.update(shift_y());
    assert!(!app.debate().unwrap().yolo);
    for i in 0..6 {
        turn(&mut app, i, &format!("argument {i}"));
    }
    ev(&mut app, DebateEv::Judge(done(VERDICT, JUDGE)));
    ev(&mut app, DebateEv::Finished);
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(&app), Phase::End);
    assert!(!text(&mut app, 100, 30).contains("YOLO on"));
    // YOLO is off, so the summary shows its price.
    app.update(key(KeyCode::Char('3')));
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: true,
        },
    );
    assert_eq!(phase(&app), Phase::Consent { summary: true });
}

#[test]
fn the_end_screen_marks_what_is_saved_and_moves_the_recommendation() {
    let tmp = tempfile::tempdir().unwrap();
    for (w, h) in SIZES {
        let (mut app, _rx) = quick_app(tmp.path());
        ev(&mut app, catalog());
        type_text(&mut app, "Tabs or spaces?");
        app.update(key(KeyCode::Enter));
        ev(
            &mut app,
            DebateEv::Quote {
                quote: quote(),
                summary: false,
            },
        );
        app.update(key(KeyCode::Enter));
        for i in 0..6 {
            turn(&mut app, i, &format!("argument {i}"));
        }
        ev(&mut app, DebateEv::Judge(done(VERDICT, JUDGE)));
        ev(&mut app, DebateEv::Finished);
        app.update(key(KeyCode::Enter));
        let t = text(&mut app, w, h);
        for want in [
            "Start Fresh",
            "Save Log",
            "Summarize and Save Log (recommended)",
            "Exit",
            "r Read the ruling",
        ] {
            assert!(t.contains(want), "{w}x{h} {want}\n{t}");
        }
        assert!(t.contains("▸ 3"), "{t}");
        // Save Log: the path is absolute, Save Log is ticked, Summarize stays recommended.
        app.update(key(KeyCode::Char('2')));
        let t = text(&mut app, w, h);
        assert!(t.contains("Save Log ✓ saved"), "{t}");
        assert!(t.contains("Summarize and Save Log (recommended)"), "{t}");
        let root = tmp.path().to_str().unwrap();
        let folder = app.debate().unwrap().saved[0].clone();
        assert!(
            folder.is_absolute() && folder.starts_with(root),
            "{folder:?}"
        );
        // Summarize reuses the same folder and does not copy the log.
        app.update(key(KeyCode::Char('3')));
        ev(
            &mut app,
            DebateEv::Quote {
                quote: quote(),
                summary: true,
            },
        );
        app.update(key(KeyCode::Enter));
        ev(
            &mut app,
            DebateEv::Summary(TurnEv::Done {
                text: "# Summary\n\nBody.".into(),
                model: JUDGE.into(),
                cost: Cost {
                    micros: 5000,
                    unknown: false,
                },
                warning: None,
            }),
        );
        assert_eq!(phase(&app), Phase::End);
        let t = text(&mut app, w, h);
        assert!(t.contains("Summarize and Save Log ✓ saved"), "{t}");
        assert!(!t.contains("Summarize and Save Log (recommended)"), "{t}");
        assert!(
            t.contains("Start Fresh (recommended)") && t.contains("▸ 1"),
            "{t}"
        );
        assert!(
            t.contains("Debate $") && t.contains("Summary $") && t.contains("Total $"),
            "{t}"
        );
        no_glitches(&t, "end screen");
        let dir = folder.parent().unwrap().to_path_buf();
        let files: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|f| f.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(files.len(), 2, "{files:?}");
        std::fs::remove_dir_all(dir).unwrap();
        // Start Fresh goes back to the start menu.
        app.update(key(KeyCode::Char('1')));
        assert_eq!(app.screen, Screen::Menu);
    }
}

#[test]
fn reasoning_is_folded_in_the_live_panes_and_t_shows_it() {
    let tmp = tempfile::tempdir().unwrap();
    for (w, h) in SIZES {
        let (mut app, _rx) = quick_app(tmp.path());
        ev(&mut app, catalog());
        type_text(&mut app, "Tabs or spaces?");
        app.update(key(KeyCode::Enter));
        ev(
            &mut app,
            DebateEv::Quote {
                quote: quote(),
                summary: false,
            },
        );
        app.update(key(KeyCode::Enter));
        ev(&mut app, DebateEv::Turn(0, TurnEv::Running));
        ev(
            &mut app,
            DebateEv::Turn(
                0,
                TurnEv::Prompt {
                    label: "Round 1".into(),
                    model: MODEL_A.into(),
                    system: None,
                    user: "x".into(),
                },
            ),
        );
        ev(
            &mut app,
            DebateEv::Turn(0, TurnEv::Think("I am now solidifying my plan".into())),
        );
        let t = text(&mut app, w, h);
        assert!(
            t.contains("thinking… ") && !t.contains("solidifying"),
            "{w}x{h}\n{t}"
        );
        app.update(key(KeyCode::Char('t')));
        assert!(text(&mut app, w, h).contains("solidifying"));
    }
}

#[test]
fn the_judges_wait_screen_shows_what_it_is_weighing() {
    let tmp = tempfile::tempdir().unwrap();
    for (w, h) in SIZES {
        let (mut app, _rx) = quick_app(tmp.path());
        ev(&mut app, catalog());
        type_text(&mut app, "Tabs or spaces?");
        app.update(key(KeyCode::Enter));
        ev(
            &mut app,
            DebateEv::Quote {
                quote: quote(),
                summary: false,
            },
        );
        app.update(key(KeyCode::Enter));
        for i in 0..6 {
            turn(&mut app, i, &format!("argument {i}"));
        }
        ev(&mut app, DebateEv::Judge(TurnEv::Running));
        let t = text(&mut app, w, h);
        for want in [
            "The judge is weighing the whole debate",
            "Question",
            "Debater A defended",
            "3 turns from A, 3 from B, over 3 rounds",
            "only Debater A and Debater B",
        ] {
            assert!(t.contains(want), "{w}x{h} {want}\n{t}");
        }
        assert!(
            !t.contains("GPT Sol is") && !t.contains("waiting for the first words"),
            "{t}"
        );
        no_glitches(&t, "judge wait");
    }
}

#[test]
fn no_debate_screen_draws_an_em_dash_or_fe0f() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut app, _rx) = quick_app(tmp.path());
    for (w, h) in SIZES {
        no_glitches(&text(&mut app, w, h), "loading");
    }
    ev(&mut app, catalog());
    type_text(&mut app, "Tabs or spaces?");
    app.update(key(KeyCode::Enter));
    for (w, h) in SIZES {
        no_glitches(&text(&mut app, w, h), "pricing");
    }
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: false,
        },
    );
    for (w, h) in SIZES {
        no_glitches(&text(&mut app, w, h), "consent");
    }
}

// ---- round 1 review fixes ----

/// A quick debate on the prompt screen, priced and at its consent screen (YOLO off).
fn to_consent(app: &mut App) {
    ev(app, catalog());
    type_text(app, "Tabs or spaces?");
    app.update(key(KeyCode::Enter));
    ev(
        app,
        DebateEv::Quote {
            quote: quote(),
            summary: false,
        },
    );
    assert_eq!(phase(app), Phase::Consent { summary: false });
}

fn drain(rx: &mut UnboundedReceiver<Cmd>) -> Vec<Cmd> {
    let mut out = Vec::new();
    while let Ok(c) = rx.try_recv() {
        out.push(c);
    }
    out
}

fn summaries_asked(cmds: &[Cmd]) -> usize {
    cmds.iter()
        .filter(|c| matches!(c, Cmd::Debate(DebateCmd::PrepareSummary(..))))
        .count()
}

#[test]
fn esc_during_a_summary_of_a_saved_debate_returns_to_the_reader() {
    let tmp = tempfile::tempdir().unwrap();
    saved_debate(tmp.path(), "tabs-or-spaces", false);
    let (tx, _rx) = unbounded_channel();
    let mut app = App::new(look(FxLevel::Off), vec![], tx);
    app.set_base(tmp.path().to_path_buf());
    app.update(key(KeyCode::Char('7')));
    app.update(key(KeyCode::Enter));
    app.update(key(KeyCode::Enter));
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: true,
        },
    );
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(&app), Phase::Summarizing);
    app.update(key(KeyCode::Esc));
    assert_eq!(phase(&app), Phase::Saved);
    let t = text(&mut app, 100, 30);
    assert!(!t.contains("The log is not saved yet"), "{t}");
}

#[test]
fn capital_y_on_the_price_screen_approves_and_never_flips_yolo() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = quick_app(tmp.path());
    to_consent(&mut app);
    let _ = drain(&mut rx);
    app.update(shift_y());
    assert_eq!(phase(&app), Phase::Live);
    assert!(!app.debate().unwrap().yolo, "YOLO stays off");
    assert!(
        drain(&mut rx)
            .iter()
            .any(|c| matches!(c, Cmd::Debate(DebateCmd::Approve)))
    );
}

#[test]
fn yolo_switched_on_after_a_run_started_does_not_skip_its_price_screen() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut app, _rx) = quick_app(tmp.path());
    ev(&mut app, catalog());
    type_text(&mut app, "Tabs or spaces?");
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(&app), Phase::Pricing { summary: false });
    app.update(shift_y());
    assert!(app.debate().unwrap().yolo);
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: false,
        },
    );
    assert_eq!(phase(&app), Phase::Consent { summary: false });
}

#[test]
fn a_second_paid_summary_is_never_started_by_a_plain_enter() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = quick_app(tmp.path());
    to_consent(&mut app);
    app.update(key(KeyCode::Enter));
    for i in 0..6 {
        turn(&mut app, i, &format!("argument {i}"));
    }
    ev(&mut app, DebateEv::Judge(done(VERDICT, JUDGE)));
    ev(&mut app, DebateEv::Finished);
    app.update(key(KeyCode::Enter));
    app.update(key(KeyCode::Char('3')));
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: true,
        },
    );
    app.update(key(KeyCode::Enter));
    ev(
        &mut app,
        DebateEv::Summary(done("# Summary\n\nBody.", JUDGE)),
    );
    assert_eq!(phase(&app), Phase::End);
    let _ = drain(&mut rx);
    // Read the ruling, come back, and press Enter and 3: nothing is asked for.
    app.update(key(KeyCode::Char('r')));
    assert_eq!(phase(&app), Phase::Ruling);
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(&app), Phase::End);
    assert_eq!(app.debate().unwrap().end_sel, 0, "Start Fresh is selected");
    app.update(key(KeyCode::Down));
    app.update(key(KeyCode::Down));
    app.update(key(KeyCode::Enter));
    app.update(key(KeyCode::Char('3')));
    assert_eq!(phase(&app), Phase::End);
    assert_eq!(summaries_asked(&drain(&mut rx)), 0);
    let t = text(&mut app, 100, 30);
    assert!(t.contains("Summary already saved at"), "{t}");
    // Only the explicit choice asks again, and it still shows a price.
    app.update(key(KeyCode::Char('S')));
    assert_eq!(summaries_asked(&drain(&mut rx)), 1);
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: true,
        },
    );
    assert_eq!(phase(&app), Phase::Consent { summary: true });
}

#[test]
fn the_same_model_on_both_sides_asks_for_a_different_model_two() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = quick_app(tmp.path());
    ev(&mut app, catalog());
    app.update(ctrl('o'));
    type_text(&mut app, "Gemini");
    app.update(key(KeyCode::Enter));
    app.update(key(KeyCode::Esc));
    app.update(key(KeyCode::Esc));
    assert_eq!(phase(&app), Phase::Prompt);
    let t = text(&mut app, 100, 30);
    assert!(t.contains("same as Model 1"), "{t}");
    type_text(&mut app, "Tabs or spaces?");
    let _ = drain(&mut rx);
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(&app), Phase::Pick(1), "no mirror debate starts");
    assert!(drain(&mut rx).is_empty());
}

#[test]
fn a_env_file_with_the_same_model_twice_keeps_the_built_in_model_two() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(
        tmp.path().join(".env"),
        "export SQUAD_DEBATE_MODEL_A=~x-ai/grok-latest\nSQUAD_DEBATE_MODEL_B=~x-ai/grok-latest # same\n",
    )
    .unwrap();
    let d = rules::Defaults::from_env(tmp.path(), None);
    assert_ne!(d.ids[0], d.ids[1]);
}

#[test]
fn toggles_from_the_turns_never_reveal_the_judges_raw_ruling() {
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_live(&mut app);
    for i in 0..6 {
        turn(&mut app, i, &format!("argument {i}"));
    }
    for c in ['t', 'p', 'd'] {
        app.update(key(KeyCode::Char(c)));
    }
    ev(&mut app, DebateEv::Judge(TurnEv::Running));
    ev(
        &mut app,
        DebateEv::Judge(TurnEv::Text("WINNER: B secret".into())),
    );
    let t = text(&mut app, 100, 30);
    assert!(
        !t.contains("WINNER: B secret") && !t.contains("raw ruling"),
        "{t}"
    );
    // p never opens it; only t does, while judging.
    app.update(key(KeyCode::Char('p')));
    assert!(!text(&mut app, 100, 30).contains("raw ruling"));
    app.update(key(KeyCode::Char('t')));
    assert!(text(&mut app, 100, 30).contains("raw ruling"));
}

#[test]
fn the_judges_retry_note_shows_while_it_weighs() {
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_live(&mut app);
    for i in 0..6 {
        turn(&mut app, i, &format!("argument {i}"));
    }
    ev(&mut app, DebateEv::Judge(TurnEv::Running));
    ev(
        &mut app,
        DebateEv::Judge(TurnEv::Retrying(
            "Rate limited, retrying in 7 s, attempt 2 of 3".into(),
        )),
    );
    let t = text(&mut app, 100, 30);
    assert!(t.contains("attempt 2 of 3"), "{t}");
}

#[test]
fn the_custom_path_question_box_lists_the_options_and_reopens_the_pickers() {
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_prompt(&mut app);
    type_text(&mut app, "Tabs or spaces?");
    for (w, h) in SIZES {
        let t = text(&mut app, w, h);
        for want in [
            "Get the price, then start (recommended)",
            "Ctrl+O",
            "Change models or rounds",
            "Back to the rounds",
        ] {
            assert!(t.contains(want), "{w}x{h} {want}\n{t}");
        }
    }
    app.update(ctrl('o'));
    assert_eq!(phase(&app), Phase::Pick(0));
    let t = text(&mut app, 80, 24);
    assert!(t.contains("▸ GPT Sol"), "prefilled\n{t}");
    app.update(key(KeyCode::Esc));
    assert_eq!(phase(&app), Phase::Prompt);
    let t = text(&mut app, 80, 24);
    assert!(t.contains("Tabs or spaces?"), "{t}");
}

#[test]
fn the_start_debate_question_box_keeps_its_option_list_at_80x24() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut app, _rx) = quick_app(tmp.path());
    ev(&mut app, catalog());
    type_text(&mut app, "Tabs or spaces?");
    let t = text(&mut app, 80, 24);
    for want in [
        "Get the price, then start (recommended)",
        "Ctrl+O",
        "Change models or rounds",
        "Back to the start menu",
    ] {
        assert!(t.contains(want), "{want}\n{t}");
    }
}

fn save_log_for(tmp: &std::path::Path, question: &str) -> std::path::PathBuf {
    let (mut app, _rx) = quick_app(tmp);
    ev(&mut app, catalog());
    type_text(&mut app, question);
    app.update(key(KeyCode::Enter));
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: false,
        },
    );
    app.update(key(KeyCode::Enter));
    for i in 0..6 {
        turn(&mut app, i, &format!("argument {i}"));
    }
    ev(&mut app, DebateEv::Judge(done(VERDICT, JUDGE)));
    ev(&mut app, DebateEv::Finished);
    app.update(key(KeyCode::Enter));
    app.update(key(KeyCode::Char('2')));
    app.debate().unwrap().saved[0].clone()
}

#[test]
fn a_long_question_keeps_about_sixty_characters_and_collisions_get_a_suffix() {
    let tmp = tempfile::tempdir().unwrap();
    let q = "Should a small team use Postgres or MongoDB for its first product?";
    let first = save_log_for(tmp.path(), q);
    let second = save_log_for(tmp.path(), q);
    let a = first
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy();
    let b = second
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy();
    assert_eq!(
        a,
        "should-a-small-team-use-postgres-or-mongodb-for-its-first"
    );
    assert_eq!(b, format!("{a}-2"));
}

#[test]
fn the_compact_end_screen_footer_keeps_move() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut app, _rx) = quick_app(tmp.path());
    ev(&mut app, catalog());
    type_text(&mut app, "Tabs or spaces?");
    app.update(key(KeyCode::Enter));
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: false,
        },
    );
    app.update(key(KeyCode::Enter));
    for i in 0..6 {
        turn(&mut app, i, &format!("argument {i}"));
    }
    ev(&mut app, DebateEv::Judge(done(VERDICT, JUDGE)));
    ev(&mut app, DebateEv::Finished);
    app.update(key(KeyCode::Enter));
    let t = text(&mut app, 80, 24);
    assert!(
        t.contains("↑/↓ Move") && t.contains("Esc Start fresh"),
        "{t}"
    );
}

#[test]
fn a_ruling_that_runs_past_the_screen_says_more_is_below_and_scrolls() {
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_live(&mut app);
    for i in 0..6 {
        turn(&mut app, i, &format!("argument {i}"));
    }
    let long = VERDICT.replace(
        "REASON: A answered each rebuttal.",
        &format!(
            "REASON: {}",
            "A answered each rebuttal in detail. ".repeat(12)
        ),
    );
    ev(&mut app, DebateEv::Judge(done(&long, JUDGE)));
    app.set_clock(Duration::from_secs(10));
    ev(&mut app, DebateEv::Finished);
    assert_eq!(phase(&app), Phase::Ruling);
    app.set_clock(Duration::from_millis(13_100));
    let t = text(&mut app, 80, 24);
    assert!(t.contains("↓ more below · ↑/↓ scroll"), "{t}");
    for _ in 0..30 {
        app.update(key(KeyCode::Down));
    }
    let t = text(&mut app, 80, 24);
    assert!(!t.contains("↓ more below"), "{t}");
}

#[test]
fn round_four_clarity_items_hold_at_both_sizes() {
    // Cue over the speaking pane, and a header that agrees with the pane.
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_live(&mut app);
    turn(&mut app, 0, "Tabs are accessible to everyone.");
    ev(&mut app, DebateEv::Turn(1, TurnEv::Running));
    let wide = text(&mut app, 160, 45);
    let cue = wide.lines().find(|l| l.contains("fires back")).unwrap();
    let col = cue.find("fires back").unwrap();
    assert!(col > 80, "the cue belongs over B's pane: {cue}");
    assert!(
        wide.contains("is up · waiting for the first words") && !wide.contains("is speaking"),
        "{wide}"
    );
    let small = text(&mut app, 80, 24);
    assert!(small.contains("fires back"), "{small}");
    ev(
        &mut app,
        DebateEv::Turn(1, TurnEv::Text("Spaces never drift.".into())),
    );
    assert!(text(&mut app, 160, 45).contains("Gemini Neon is speaking"));
    // Cue for A sits in the left half.
    turn(&mut app, 1, "done");
    ev(&mut app, DebateEv::Turn(2, TurnEv::Running));
    let wide = text(&mut app, 160, 45);
    let cue = wide.lines().find(|l| l.contains("opens round 2")).unwrap();
    assert!(cue.find("opens round 2").unwrap() < 80, "{cue}");

    // Price screen wording, ruling footer, end hint, question-box footer.
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_prompt(&mut app);
    type_text(&mut app, "Tabs or spaces?");
    app.update(key(KeyCode::Enter));
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: false,
        },
    );
    for (w, h) in [(80, 24), (160, 45)] {
        let t = text(&mut app, w, h);
        assert!(!t.contains("approved now"), "{t}");
        assert!(
            t.contains("the prompt plus every allowed output token"),
            "{t}"
        );
    }
    app.update(key(KeyCode::Enter));
    for i in 0..6 {
        turn(&mut app, i, &format!("argument {i}"));
    }
    ev(&mut app, DebateEv::Judge(done(VERDICT, JUDGE)));
    ev(&mut app, DebateEv::Finished);
    for (w, h) in [(80, 24), (160, 45)] {
        let t = text(&mut app, w, h);
        assert!(t.contains("Save, start fresh or exit"), "{t}");
    }
    app.update(key(KeyCode::Enter));
    for (w, h) in [(80, 24), (160, 45)] {
        let t = text(&mut app, w, h);
        assert!(t.contains("r Read the ruling again"), "{t}");
    }

    let tmp = tempfile::tempdir().unwrap();
    let (mut app, _rx) = quick_app(tmp.path());
    ev(&mut app, catalog());
    type_text(&mut app, "Tabs or spaces?");
    for (w, h) in [(80, 24), (160, 45)] {
        assert!(text(&mut app, w, h).contains("Shift+Enter New line"));
    }
}

#[test]
fn the_judging_cue_is_not_painted_in_a_debaters_colour() {
    let (mut app, _rx) = debate_app(FxLevel::Full);
    to_live(&mut app);
    for i in 0..6 {
        turn(&mut app, i, &format!("argument {i}"));
    }
    ev(&mut app, DebateEv::Judge(TurnEv::Running));
    let (w, h) = (120, 30);
    let area = Rect::new(0, 0, w, h);
    let mut buf = Buffer::empty(area);
    app.render(area, &mut buf);
    let success = Theme::with_mode(ColorTier::TrueColor, ThemeMode::Dark)
        .success()
        .fg;
    let mut found = false;
    for y in 0..h {
        let line: String = (0..w).map(|x| buf[(x, y)].symbol().to_owned()).collect();
        if let Some(at) = line.find("The judge is deliberating") {
            found = true;
            let x = line[..at].chars().count() as u16;
            assert_ne!(
                buf[(x, y)].fg,
                success.unwrap(),
                "judging cue took a side's colour"
            );
        }
    }
    assert!(found, "the deliberating cue is on screen");
}

/// The debate screen with every effect running, at every size: no panic, and no effect writes
/// on the outer ring (compared with the same screen at the same clock under Lite, which has no
/// particles).
/// Width and height axes for the render sweeps. The default run keeps the
/// boundary sizes (smallest, largest, odd, 80x24 and 160x45); the exhaustive
/// 10..=60 by 5..=30 grid runs from the `#[ignore]`d twin test.
fn sweep_axes(full: bool) -> (Vec<u16>, Vec<u16>) {
    if full {
        ((10..=60).collect(), (5..=30).collect())
    } else {
        (vec![10, 11, 33, 60, 80, 160], vec![5, 6, 17, 24, 30, 45])
    }
}

fn debate_effects_never_leave_their_area_or_touch_the_border_at_any_size_at(
    ws: &[u16],
    hs: &[u16],
) {
    let build = |level: FxLevel, ruling: bool| {
        let (mut app, rx) = debate_app(level);
        to_live(&mut app);
        for i in 0..6 {
            turn(&mut app, i, &format!("argument {i}"));
        }
        ev(&mut app, DebateEv::Judge(TurnEv::Running));
        if ruling {
            ev(&mut app, DebateEv::Judge(done(VERDICT, JUDGE)));
            app.set_clock(Duration::from_secs(10));
            ev(&mut app, DebateEv::Finished);
        }
        (app, rx)
    };
    for ruling in [false, true] {
        let (mut full, _r1) = build(FxLevel::Full, ruling);
        let (mut lite, _r2) = build(FxLevel::Lite, ruling);
        for &w in ws {
            for &h in hs {
                let area = Rect::new(0, 0, w, h);
                for ms in [10_000u64, 10_400, 11_500, 12_300, 13_100] {
                    let (mut a, mut b) = (Buffer::empty(area), Buffer::empty(area));
                    full.set_clock(Duration::from_millis(ms));
                    lite.set_clock(Duration::from_millis(ms));
                    full.render(area, &mut a);
                    lite.render(area, &mut b);
                    for y in 0..h {
                        for x in 0..w {
                            if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                                assert_eq!(
                                    a[(x, y)].symbol(),
                                    b[(x, y)].symbol(),
                                    "ruling={ruling} {w}x{h} at {ms} ms: an effect wrote the ring at ({x},{y})"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn debate_effects_never_leave_their_area_or_touch_the_border_at_any_size() {
    let (ws, hs) = sweep_axes(false);
    debate_effects_never_leave_their_area_or_touch_the_border_at_any_size_at(&ws, &hs);
}

#[test]
#[ignore = "exhaustive 10..=60 by 5..=30 sweep; run with --ignored (nightly CI)"]
fn debate_effects_never_leave_their_area_or_touch_the_border_at_any_size_exhaustive() {
    let (ws, hs) = sweep_axes(true);
    debate_effects_never_leave_their_area_or_touch_the_border_at_any_size_at(&ws, &hs);
}
