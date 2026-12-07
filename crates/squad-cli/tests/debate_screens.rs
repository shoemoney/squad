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
    app.update(key(KeyCode::Char('2')));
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
    app.update(key(KeyCode::Char('2')));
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
        "A · GPT · Tabs",
        "B · Gemini · spaces",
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
        assert!(t.contains("<prompt>") && t.contains("p to show"), "{t}");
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
    assert!(t.contains("GPT opens round 1"), "{t}");
    turn(&mut app, 0, "one");
    turn(&mut app, 1, "two");
    assert!(text(&mut app, 100, 30).contains("Round 1 over!"));
    ev(&mut app, DebateEv::Turn(2, TurnEv::Running));
    let t = text(&mut app, 100, 30);
    assert!(
        t.contains("Round 2 of 3") && t.contains("Gemini opens round 2"),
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
        for want in ["Debater A was GPT", "Debater B was Gemini", "Total"] {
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
            "Debater A (GPT) won",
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
