//! Width sweep and debate-money tests: every debate screen at three sizes, with long names.
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use squad::{
    app::{App, Look, Msg, Screen},
    config::Member,
    debate::{
        Phase,
        rules::{self, JUDGE, MODEL_A, MODEL_B},
        runner::{DebateEv, ModelRow, TurnEv},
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

const LONG_A: &str = "~google/gemini-hydrogen-latest";
const LONG_B: &str = "~deepseek/deepseek-v4-flash-latest";
const SIZES: [(u16, u16); 3] = [(80, 24), (100, 30), (160, 45)];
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
    app.update(key(KeyCode::Char('3')));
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
        row(LONG_A, 0.3, 1.2),
        row(LONG_B, 0.1, 0.4),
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

/// Through the three picks (long names on both sides) and the rounds, to the question box.
fn to_prompt(app: &mut App) {
    ev(app, catalog());
    type_text(app, "hydrogen");
    app.update(key(KeyCode::Enter));
    type_text(app, "deepseek");
    app.update(key(KeyCode::Enter));
    app.update(key(KeyCode::Enter));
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

fn quick_app(base: &std::path::Path) -> (App, UnboundedReceiver<Cmd>) {
    let (tx, rx) = unbounded_channel();
    let mut app = App::new(look(FxLevel::Off), vec![], tx);
    app.set_base(base.to_path_buf());
    app.update(key(KeyCode::Char('2')));
    (app, rx)
}

fn ctrl(c: char) -> Msg {
    Msg::Key(KeyEvent {
        code: KeyCode::Char(c),
        modifiers: KeyModifiers::CONTROL,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    })
}

/// Two failures a screen can show: a row cut by the frame with no ellipsis, and two runs of text
/// pushed together with no space.
fn clipped_or_touching(t: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for line in t.lines() {
        let chars: Vec<char> = line.chars().collect();
        for (i, c) in chars.iter().enumerate() {
            let next = chars.get(i + 1).copied().unwrap_or(' ');
            if c.is_alphanumeric() && matches!(next, '│' | '┃' | '|') {
                bad.push(format!("clipped at the border: {line}"));
                break;
            }
            if matches!(c, ')' | ']') && next.is_alphanumeric() {
                bad.push(format!("runs touch: {line}"));
                break;
            }
        }
    }
    bad
}

fn sweep(app: &mut App, what: &str) {
    for (w, h) in SIZES {
        let t = text(app, w, h);
        let bad = clipped_or_touching(&t);
        assert!(bad.is_empty(), "{what} at {w}x{h}: {bad:?}\n{t}");
        assert!(
            !t.contains('\u{fe0f}') && !t.contains('—'),
            "{what} {w}x{h}\n{t}"
        );
    }
}

fn judge_to_ruling(app: &mut App, verdict: &str) {
    for i in 0..6 {
        turn(app, i, &format!("argument number {i} about cats and dogs"));
    }
    ev(app, DebateEv::Judge(TurnEv::Running));
    ev(app, DebateEv::Judge(done(verdict, JUDGE)));
    app.set_clock(Duration::from_secs(10));
    ev(app, DebateEv::Finished);
}

#[test]
fn every_debate_screen_is_clean_at_three_sizes() {
    // Loading, then the pickers, rounds and the question box.
    let (mut app, _rx) = debate_app(FxLevel::Off);
    sweep(&mut app, "loading");
    ev(&mut app, catalog());
    sweep(&mut app, "picker 1");
    type_text(&mut app, "hydrogen");
    sweep(&mut app, "picker filtered");
    app.update(key(KeyCode::Enter));
    sweep(&mut app, "picker 2");
    type_text(&mut app, "deepseek");
    app.update(key(KeyCode::Enter));
    sweep(&mut app, "picker 3");
    app.update(key(KeyCode::Enter));
    sweep(&mut app, "rounds");
    app.update(key(KeyCode::Enter));
    sweep(&mut app, "question box (custom)");
    type_text(
        &mut app,
        "Should a small team use Postgres or MongoDB for a new SaaS app?",
    );
    sweep(&mut app, "question typed");
    app.update(key(KeyCode::Enter));
    sweep(&mut app, "pricing");
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: false,
        },
    );
    sweep(&mut app, "consent");
    app.update(key(KeyCode::Enter));
    sweep(&mut app, "live, nothing yet");
    turn(
        &mut app,
        0,
        "Tabs are accessible to every reader and respect their width settings.",
    );
    sweep(&mut app, "live, one turn");
    app.update(key(KeyCode::Tab));
    sweep(&mut app, "live, other side");
    for i in 1..6 {
        turn(
            &mut app,
            i,
            &format!("argument number {i} about cats and dogs"),
        );
    }
    ev(&mut app, DebateEv::Judge(TurnEv::Running));
    sweep(&mut app, "judge waiting");
    ev(
        &mut app,
        DebateEv::Judge(TurnEv::Text("WINNER: A\nROUND 1: A=".into())),
    );
    sweep(&mut app, "judge streaming");
    ev(&mut app, DebateEv::Judge(done(VERDICT, JUDGE)));
    app.set_clock(Duration::from_secs(10));
    ev(&mut app, DebateEv::Finished);
    for ms in [10_000, 11_500, 13_100, 20_000] {
        app.set_clock(Duration::from_millis(ms));
        sweep(&mut app, &format!("ruling at {ms}"));
    }
    app.update(key(KeyCode::Char('t')));
    sweep(&mut app, "judge's call");
    app.update(key(KeyCode::Char('t')));
    app.update(key(KeyCode::Enter));
    assert_eq!(phase(&app), Phase::End);
    sweep(&mut app, "end screen");
    app.update(key(KeyCode::Enter));
    app.update(key(KeyCode::Enter));
    sweep(&mut app, "end screen, moved");
}

#[test]
fn the_quick_path_and_yolo_and_the_summary_screens_are_clean() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut app, _rx) = quick_app(tmp.path());
    sweep(&mut app, "quick loading");
    ev(&mut app, catalog());
    sweep(&mut app, "quick box");
    app.update(ctrl('y'));
    sweep(&mut app, "quick box yolo");
    app.update(ctrl('y'));
    app.update(ctrl('o'));
    sweep(&mut app, "quick change models");
    ev(&mut app, DebateEv::CatalogFailed("HTTP 503: down".into()));
    let (mut app, _rx) = debate_app(FxLevel::Off);
    ev(&mut app, DebateEv::CatalogFailed("HTTP 503: down".into()));
    sweep(&mut app, "catalog failed");
}

#[test]
fn the_summary_and_the_end_screen_sweep_with_long_names_and_a_tie() {
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_live(&mut app);
    judge_to_ruling(
        &mut app,
        "WINNER: TIE\nROUND 1: A=6 B=6\nROUND 2: A=7 B=7\nROUND 3: A=5 B=5\nSTRONGEST_A: Cats sleep most of the day.\nSTRONGEST_B: Dog walks are built-in breaks.\nWOULD_CHANGE: Data.\nREASON: Even.",
    );
    app.set_clock(Duration::from_secs(20));
    sweep(&mut app, "tie ruling");
    app.update(key(KeyCode::Enter));
    sweep(&mut app, "end after tie");
    app.update(key(KeyCode::Enter));
    app.update(key(KeyCode::Enter));
    ev(
        &mut app,
        DebateEv::Quote {
            quote: quote(),
            summary: true,
        },
    );
    sweep(&mut app, "summary consent");
    app.update(key(KeyCode::Enter));
    sweep(&mut app, "summarizing");
    ev(
        &mut app,
        DebateEv::Summary(TurnEv::Text(
            "# Debate summary\n\nPoints both sides accepted: none.".into(),
        )),
    );
    sweep(&mut app, "summarizing, text");
}

#[test]
fn the_score_table_never_runs_names_together_at_80_columns() {
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_live(&mut app);
    judge_to_ruling(&mut app, VERDICT);
    app.set_clock(Duration::from_secs(20));
    let t = text(&mut app, 80, 24);
    assert!(
        t.contains("Gemini Hydrogen") && t.contains("Deepseek v4 Flash"),
        "{t}"
    );
    for line in t.lines().filter(|l| l.contains("Scores out of 10")) {
        assert!(
            !line.contains("Hydrogen)Debater") && !line.contains(")Debater"),
            "{line}"
        );
        assert!(line.contains("B"), "{line}");
    }
}

#[test]
fn the_judge_stays_a_secret_until_t_is_pressed() {
    for (w, h) in SIZES {
        let (mut app, _rx) = debate_app(FxLevel::Off);
        to_live(&mut app);
        for i in 0..6 {
            turn(&mut app, i, &format!("argument {i}"));
        }
        ev(&mut app, DebateEv::Judge(TurnEv::Running));
        ev(
            &mut app,
            DebateEv::Judge(TurnEv::Text("WINNER: A\nROUND 1: A=8 B=6".into())),
        );
        let t = text(&mut app, w, h);
        assert!(
            !t.contains("WINNER: A") && !t.contains("ROUND 1"),
            "{w}x{h}\n{t}"
        );
        assert!(
            t.contains("writing its ruling") && t.contains("words"),
            "{w}x{h}\n{t}"
        );
        app.update(key(KeyCode::Char('t')));
        let t = text(&mut app, w, h);
        assert!(
            t.contains("WINNER: A") && t.contains("raw ruling, spoilers"),
            "{w}x{h}\n{t}"
        );
    }
}

#[test]
fn displayed_totals_are_the_sum_of_the_displayed_parts() {
    use squad::debate::shown_micros;
    use squad::money::fmt_usd;
    // $0.0046 + $0.0091 must show $0.0137, never the exact-sum $0.0136.
    let (a, b) = (4_550, 9_050);
    assert_eq!(fmt_usd(a), "$0.0046");
    assert_eq!(fmt_usd(b), "$0.0091");
    assert_eq!(fmt_usd(shown_micros(a) + shown_micros(b)), "$0.0137");
    assert_eq!(fmt_usd(a + b), "$0.0136");
    for x in [1u64, 99, 100, 101, 4_550, 999_000, 1_000_001, 157_100_001] {
        let shown = shown_micros(x);
        assert!(shown >= x && fmt_usd(shown) == fmt_usd(x), "{x}");
    }
}

#[test]
fn the_consent_total_adds_up_to_its_listed_lines() {
    let (mut app, _rx) = debate_app(FxLevel::Off);
    to_prompt(&mut app);
    type_text(&mut app, "q");
    app.update(key(KeyCode::Enter));
    let mut q = quote();
    for (l, m) in q.lines.iter_mut().zip([4_550, 9_050, 1_550]) {
        l.micros = m;
    }
    ev(
        &mut app,
        DebateEv::Quote {
            quote: q,
            summary: false,
        },
    );
    // 0.0046 + 0.0091 + 0.0016 = 0.0153
    let t = text(&mut app, 100, 30);
    assert!(
        t.contains("Worst-case total") && t.contains("$0.0153"),
        "{t}"
    );
}

#[test]
fn zz_debug() {
    let (mut app, _rx) = debate_app(FxLevel::Off);
    ev(&mut app, catalog());
    type_text(&mut app, "hydrogen");
    println!("{}", text(&mut app, 100, 20));
    app.update(key(KeyCode::Enter));
    println!("{:?}", app.debate().unwrap().picks);
}
