//! Milestone effects on the real screens: each event starts its cue, the cue draws only in the
//! allowed cells, and the text the user needs is untouched. Time is the app clock, stepped here.
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use squad::{
    app::{App, Look, Msg, Screen},
    config::Member,
    engine::{Cmd, CombineEv, Ev, Findings, Kind, MemberEv, RuleEv},
    money::{Cost, Quote, QuoteLine},
};
use squad_ui::fx::{ColorTier, FxLevel, ThemeMode};
use squad_ui::theme::Theme;
use std::time::Duration;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

fn key(code: KeyCode) -> Msg {
    Msg::Key(KeyEvent {
        code,
        modifiers: KeyModifiers::NONE,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    })
}
fn look(level: FxLevel, mono: bool) -> Look {
    if mono {
        let mut look = Look::plain();
        look.level = level;
        look
    } else {
        Look {
            theme: Theme::with_mode(ColorTier::TrueColor, ThemeMode::Dark),
            level,
            no_color: false,
            ansi16: false,
        }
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
fn done() -> MemberEv {
    MemberEv::Done {
        text: "# PRD".into(),
        warning: None,
        cost: Cost::default(),
    }
}
fn at(app: &mut App, ms: u64) -> Buffer {
    let area = Rect::new(0, 0, 110, 30);
    let mut buf = Buffer::empty(area);
    app.set_clock(Duration::from_millis(ms));
    app.render(area, &mut buf);
    buf
}
fn row(buf: &Buffer, y: u16) -> String {
    (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
}
fn rows(buf: &Buffer) -> Vec<String> {
    (0..buf.area.height).map(|y| row(buf, y)).collect()
}

/// A results screen with all writers waiting, at clock 0.
fn start(level: FxLevel, mono: bool) -> (App, UnboundedReceiver<Cmd>) {
    let (tx, mut rx) = unbounded_channel();
    let members = ["gemini", "opus", "gpt", "grok", "deepseek", "kimi"]
        .map(|n| Member {
            nick: n.into(),
            model: format!("~v/{n}-latest"),
        })
        .to_vec();
    let mut app = App::new(look(level, mono), members, tx);
    app.update(key(KeyCode::Enter));
    for c in "a game about bees".chars() {
        app.update(key(KeyCode::Char(c)));
    }
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Started {
        folder: "/tmp/x/squad-prds/a-game".into(),
    }));
    while rx.try_recv().is_ok() {}
    assert_eq!(app.screen, Screen::Results);
    (app, rx)
}

/// The cells the cue may never change: everything except the border row, blank cells and the
/// tab chips' styling. Returns the positions of cells whose symbol differs.
fn glyph_changes(plain: &Buffer, cued: &Buffer) -> Vec<(u16, u16, String, String)> {
    let mut out = Vec::new();
    for y in 0..plain.area.height {
        for x in 0..plain.area.width {
            if plain[(x, y)].symbol() != cued[(x, y)].symbol() {
                out.push((
                    x,
                    y,
                    plain[(x, y)].symbol().to_owned(),
                    cued[(x, y)].symbol().to_owned(),
                ));
            }
        }
    }
    out
}
/// Assert a cue only wrote a banner over top-border dashes or a spark over a blank cell.
fn assert_allowed(changes: &[(u16, u16, String, String)], what: &str) {
    for (x, y, was, now) in changes {
        let banner = *y == 0 && was == "─";
        // Sparks, flow arrows and title-card letters all land on blank cells.
        let spark = was == " "
            && now.chars().count() == 1
            && now.chars().all(|c| c.is_ascii_graphic() || c == ' ');
        // The live "elapsed" counter ticks with the clock; that is the screen, not the cue.
        let tick = |t: &str| {
            t.chars()
                .all(|c| c.is_ascii_digit() || ('\u{2800}'..='\u{28ff}').contains(&c))
        };
        let ticking = tick(was) && tick(now);
        // The live "thinking" dots breathe on their own clock too.
        let ticking = ticking
            || (matches!(was.as_str(), "." | "·" | "…" | " ")
                && matches!(now.as_str(), "." | "·" | "…" | " "));
        assert!(
            banner || spark || ticking,
            "{what}: {was:?} became {now:?} at ({x},{y})"
        );
    }
}

/// Render the same state with and without the cue (a second app that never saw the event).
fn plain_twin(app_state: impl Fn(&mut App), level: FxLevel, mono: bool) -> Buffer {
    let (mut twin, _rx) = start(level, mono);
    app_state(&mut twin);
    // Drain the cues without drawing them.
    let _ = at(&mut twin, 60_000);
    let _ = at(&mut twin, 61_000);
    at(&mut twin, 66_000)
}

fn land_writer(app: &mut App, i: usize) {
    app.update(Msg::Engine(Ev::Member(i, MemberEv::Running)));
    app.update(Msg::Engine(Ev::Member(i, done())));
}

#[test]
fn each_milestone_starts_a_cue_that_ends_and_leaves_text_alone() {
    for (level, mono) in [
        (FxLevel::Full, false),
        (FxLevel::Lite, false),
        (FxLevel::Off, true),
        (FxLevel::Full, true),
    ] {
        let (mut app, mut rx) = start(level, mono);
        let name = format!("{level:?}/mono={mono}");

        // 1. A writer lands: its chip flashes. Same state without the cue is the reference.
        land_writer(&mut app, 2);
        let cued = at(&mut app, 1000);
        let twin = plain_twin(|a| land_writer(a, 2), level, mono);
        assert_allowed(&glyph_changes(&twin, &cued), &format!("{name} writer"));
        assert_ne!(cued, twin, "{name}: the writer cue is visible");
        let typed = at(&mut app, 1400);
        assert!(
            row(&typed, 0).contains("A writer finished"),
            "{name}: {}",
            row(&typed, 0)
        );
        assert!(app.animating(), "{name}: keeps drawing while the cue lasts");
        assert_eq!(at(&mut app, 3000), twin, "{name}: the writer cue is over");
        assert!(!app.animating() || level != FxLevel::Off);

        // 2. All writers done: banner in the top border.
        for i in [0, 1, 3, 4, 5] {
            land_writer(&mut app, i);
        }
        let _ = at(&mut app, 10_000);
        let cued = at(&mut app, 10_000 + 400);
        assert!(
            row(&cued, 0).contains("Squad assembled, ready to combine"),
            "{name}: {}",
            row(&cued, 0)
        );
        let twin = plain_twin(
            |a| {
                for i in 0..6 {
                    land_writer(a, i);
                }
            },
            level,
            mono,
        );
        assert_allowed(&glyph_changes(&twin, &cued), &format!("{name} all done"));
        assert_eq!(rows(&at(&mut app, 12_500))[1..], rows(&twin)[1..]);
        assert!(!row(&at(&mut app, 12_500), 0).contains("All drafts in"));

        // 3. Combine starts: the star chip flashes.
        app.update(key(KeyCode::Tab));
        app.tab = app.combine_tab();
        app.update(key(KeyCode::Enter));
        let _ = rx.try_recv();
        app.update(Msg::Engine(Ev::Quote {
            requires_price_approval: false,
            kind: Kind::Combine,
            quote: quote(),
            skipped: vec![],
        }));
        app.update(key(KeyCode::Enter));
        app.update(Msg::Engine(Ev::Combine(CombineEv::Running)));
        let cued = at(&mut app, 20_000);
        let mid = at(&mut app, 20_700);
        let after = at(&mut app, 22_500);
        assert_allowed(&glyph_changes(&after, &cued), &format!("{name} combine"));
        assert_ne!(cued, after, "{name}: combine cue visible");
        assert_ne!(mid, after);
        assert!(
            row(&mid, 0).contains("Combine started"),
            "{name}: {}",
            row(&mid, 0)
        );
        assert_allowed(
            &glyph_changes(&after, &at(&mut app, 23_000)),
            "combine after",
        );

        // 4. Ultimate lands: banner, on the reader the app opens.
        app.update(Msg::Engine(Ev::Combine(CombineEv::Done {
            text: "# Ultimate\n\nThe final word".into(),
            warning: None,
            cost: Cost::default(),
            path: "/tmp/u.prd.md".into(),
        })));
        let _ = at(&mut app, 30_000);
        let cued = at(&mut app, 30_000 + 400);
        assert!(
            row(&cued, 0).contains("Ultimate PRD ready"),
            "{name}: {}",
            row(&cued, 0)
        );
        assert!(rows(&cued).iter().any(|r| r.contains("has spoken")));
        let later = at(&mut app, 33_500);
        assert!(!row(&later, 0).contains("Ultimate PRD ready"));
        assert!(rows(&later).iter().any(|r| r.contains("has spoken")));

        // 5. Blow it up starts, 6. v2 lands.
        app.update(key(KeyCode::Esc));
        app.update(key(KeyCode::Esc));
        app.tab = app.blow_tab();
        app.update(key(KeyCode::Enter));
        let _ = rx.try_recv();
        app.update(Msg::Engine(Ev::Quote {
            requires_price_approval: false,
            kind: Kind::Blow,
            quote: quote(),
            skipped: vec![],
        }));
        app.update(key(KeyCode::Enter));
        let _ = at(&mut app, 40_000);
        let cued = at(&mut app, 40_000 + 400);
        assert!(
            row(&cued, 0).contains("Blow it up started"),
            "{name}: {}",
            row(&cued, 0)
        );
        let early = at(&mut app, 40_100);
        let after = at(&mut app, 42_000);
        assert_allowed(&glyph_changes(&after, &early), &format!("{name} blow"));
        assert!(!row(&after, 0).contains("Blow it up started"));

        app.update(Msg::Engine(Ev::Rule(RuleEv::Running)));
        app.update(Msg::Engine(Ev::Rule(RuleEv::Done {
            rulings: "r".into(),
            v2: Some(("# v2\n\nrevised".into(), "/tmp/v2.prd.md".into())),
            kept_v1: None,
            warning: None,
            cost: Cost::default(),
            findings: Findings {
                text: "f".into(),
                path: None,
            },
        })));
        let _ = at(&mut app, 50_000);
        let cued = at(&mut app, 50_000 + 400);
        assert!(
            row(&cued, 0).contains("v2 ready"),
            "{name}: {}",
            row(&cued, 0)
        );
        let _ = at(&mut app, 53_500);
        assert!(
            !app.animating() || level != FxLevel::Off,
            "{name}: all cues ended"
        );
    }
}

#[test]
fn reduced_motion_cue_is_static_and_mono_uses_no_colour() {
    let (mut app, _rx) = start(FxLevel::Off, true);
    for i in 0..6 {
        land_writer(&mut app, i);
    }
    let _ = at(&mut app, 10_000);
    let a = at(&mut app, 10_100);
    let b = at(&mut app, 10_700);
    assert_eq!(a, b, "static cue: identical frames");
    assert!(row(&a, 0).contains("Squad assembled, ready to combine"));
    assert!(
        a.content
            .iter()
            .all(|c| matches!(c.fg, ratatui::style::Color::Reset)),
        "mono has no colour"
    );
}

#[test]
fn animated_cue_moves_between_frames() {
    let (mut app, _rx) = start(FxLevel::Full, false);
    land_writer(&mut app, 2);
    let frames: Vec<Buffer> = [1000, 1120, 1240, 1400, 1600]
        .map(|ms| at(&mut app, ms))
        .into();
    let distinct = frames
        .iter()
        .enumerate()
        .filter(|(i, f)| frames[..*i].iter().all(|g| g != *f))
        .count();
    assert!(distinct >= 3, "{distinct} distinct frames");
}

#[test]
fn opening_a_saved_run_starts_no_effect() {
    let (mut app, _rx) = start(FxLevel::Full, false);
    let before = at(&mut app, 1000);
    assert!(!app.animating(), "no event, no cue");
    let after = at(&mut app, 1100);
    assert_eq!(before, after);
}
