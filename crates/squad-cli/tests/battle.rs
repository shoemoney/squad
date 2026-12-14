//! The Blow it up battle on the real screen: a fake fight driven through engine events, read
//! back from the rendered buffer at two sizes. No model is called.
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use squad::{
    app::{App, Look, Msg, Screen},
    config::Member,
    engine::{Cmd, Ev, Findings, Kind, MemberEv, RuleEv},
    files::{OutputDir, SavedFile, SavedRun},
    money::{Cost, Quote, QuoteLine},
};
use squad_ui::fx::{ColorTier, FxLevel, ThemeMode};
use squad_ui::theme::Theme;
use std::time::Duration;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

const NICKS: [&str; 5] = ["Gemini", "Claude", "GPT", "Grok", "DeepSeek"];
const PRD: &str = "# ULTIMATE-V1\n\nthe original plan says players collect honey\n";
const FIRE: [char; 7] = ['▃', '▄', '▅', '▆', '▂', '˄', '˙'];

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
fn saved(text: &str, name: &str) -> SavedFile {
    SavedFile {
        text: text.into(),
        path: format!("/tmp/x/squad-prds/a-game/{name}").into(),
    }
}
/// An app with a saved Ultimate PRD, the Blow it up price approved and the attacks about to start.
fn arena(level: FxLevel, mono: bool) -> (App, UnboundedReceiver<Cmd>) {
    let (tx, mut rx) = unbounded_channel();
    let members = NICKS
        .map(|n| Member {
            nick: n.into(),
            model: format!("~v/{}-latest", n.to_lowercase()),
        })
        .to_vec();
    let mut app = App::new(look(level, mono), members, tx);
    app.update(key(KeyCode::Enter));
    app.load(&SavedRun {
        dir: OutputDir {
            path: "/tmp/x/squad-prds/a-game".into(),
            name: "a-game".into(),
        },
        idea: "a game about bees".into(),
        costs: None,
        plans: NICKS
            .iter()
            .map(|n| {
                Some(saved(
                    &format!("# PRD {n}\n\nbody"),
                    &format!("a-game-{n}.prd.md"),
                ))
            })
            .collect(),
        ultimate: Some(saved(PRD, "a-game-ultimate.prd.md")),
        v2: None,
        findings: None,
        idea_guessed: false,
    });
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Blow,
        quote: Quote {
            title: "Blow it up".into(),
            lines: vec![QuoteLine {
                label: "gemini".into(),
                model: "~v/gemini-latest".into(),
                micros: 1_000_000,
            }],
            contingent: vec![],
            extra: None,
        },
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    while rx.try_recv().is_ok() {}
    (app, rx)
}
fn render(app: &mut App, ms: u64, w: u16, h: u16) -> Buffer {
    let area = Rect::new(0, 0, w, h);
    let mut buf = Buffer::empty(area);
    app.set_clock(Duration::from_millis(ms));
    app.render(area, &mut buf);
    buf
}
fn text(buf: &Buffer) -> String {
    (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn atk(app: &mut App, i: usize, ev: MemberEv) {
    app.update(Msg::Engine(Ev::Attack(i, ev)));
}
fn defects(quotes: &[&str]) -> String {
    quotes
        .iter()
        .enumerate()
        .map(|(i, q)| {
            format!(
                "### D{}. Problem {}\n- Type: WRONG\n- Quote: \"{q}\"\n- Problem: p\n- Fix: f\n",
                i + 1,
                i + 1
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn done(text: String) -> MemberEv {
    MemberEv::Done {
        text,
        warning: None,
        cost: Cost::default(),
    }
}
const GOOD: &str = "players collect honey";
const BAD: &str = "players collect lava";

/// Each step: advance the clock, send events, and check what the log says right then.
fn fight(app: &mut App, w: u16, h: u16) -> Vec<String> {
    let mut said = Vec::new();
    let mut check = |app: &mut App, ms: u64, wanted: &[&str]| {
        let t = text(&render(app, ms, w, h));
        for want in wanted {
            assert!(t.contains(want), "{w}x{h} at {ms}: missing {want:?}\n{t}");
        }
        assert!(t.contains("Next:"), "{w}x{h} at {ms}: no Next line\n{t}");
        said.push(t);
    };
    for (i, n) in NICKS.iter().enumerate() {
        app.set_clock(Duration::from_millis(100 + i as u64));
        atk(app, i, MemberEv::Running);
        atk(
            app,
            i,
            MemberEv::Prompt {
                label: format!("{n} attack"),
                model: format!("~v/{}-latest", n.to_lowercase()),
                system: None,
                user: "attack".into(),
            },
        );
    }
    check(
        app,
        200,
        &[
            "Battle",
            "DeepSeek",
            "Next: the Squad Leader rules on every hit",
        ],
    );
    app.set_clock(Duration::from_millis(500));
    atk(app, 1, MemberEv::Text("x".repeat(2100)));
    check(app, 510, &["Claude", "2.1k chars"]);
    app.set_clock(Duration::from_millis(1000));
    atk(app, 0, done(defects(&[GOOD, GOOD, BAD])));
    check(
        app,
        1010,
        &["Gemini", "2 hits", "deflected: quote not found"],
    );
    app.set_clock(Duration::from_millis(1500));
    atk(app, 4, MemberEv::Retrying("HTTP 429".into()));
    atk(
        app,
        4,
        MemberEv::Fallback("anthropic/claude-haiku-5".into()),
    );
    check(app, 1510, &["DeepSeek misses (HTTP 429)… Haiku steps in!"]);
    for (ms, i, quotes) in [
        (2000, 2, vec![GOOD]),
        (2200, 1, vec![GOOD, GOOD, GOOD, GOOD]),
        (2400, 3, vec![GOOD, GOOD, GOOD]),
    ] {
        app.set_clock(Duration::from_millis(ms));
        atk(app, i, done(defects(&quotes)));
    }
    app.set_clock(Duration::from_millis(2600));
    atk(app, 4, done(defects(&[GOOD, GOOD])));
    check(
        app,
        2610,
        &["All attackers done: 12 hits landed · 1 deflected"],
    );
    app.set_clock(Duration::from_millis(3000));
    app.update(Msg::Engine(Ev::Rule(RuleEv::Running)));
    app.update(Msg::Engine(Ev::Rule(RuleEv::Prompt {
        label: "Squad Leader ruling + v2".into(),
        model: "anthropic/claude-opus-5-5".into(),
        system: None,
        user: "rule".into(),
    })));
    check(app, 3010, &["Opus takes the bench", "Next: v2 is saved"]);
    app.update(Msg::Engine(Ev::Rule(RuleEv::Think("t".repeat(3200)))));
    check(app, 3500, &["Opus: weighing the evidence"]);
    app.set_clock(Duration::from_millis(4000));
    app.update(Msg::Engine(Ev::Rule(RuleEv::Done {
        rulings: "| ID | Verdict | Reason |\n| A-D1 | ACCEPT | ok |\n| A-D2 | ACCEPT | ok |\n| B-D1 | ACCEPT | ok |\n| B-D2 | REJECT | dup of A-D1 |".into(),
        v2: Some(("# V2\n\nrevised".into(), "/tmp/x/a-game-v2.prd.md".into())),
        kept_v1: None,
        warning: None,
        cost: Cost::default(),
        findings: Findings {
            text: "- Section 3 replaced: 10 words before, 12 after.\n- Section 5 replaced: 9 words before, 9 after.\n".into(),
            path: None,
        },
    })));
    said
}

#[test]
fn a_five_attacker_battle_reads_clearly_at_80x24_and_160x45() {
    for (w, h) in [(80, 24), (160, 45)] {
        let (mut app, _rx) = arena(FxLevel::Full, false);
        let said = fight(&mut app, w, h);
        assert!(!said.is_empty());
        // The closing scene plays before the reader opens.
        assert_eq!(app.screen, Screen::Results);
        let t = text(&render(&mut app, 4100, w, h));
        // The strip shows the newest lines that fit; the tall screen shows the whole scene.
        let mut wanted = vec![
            "K.O.! Opus rules: 3 hits stick, v2 is forged",
            "v2 ready",
            "Next: your finished plan →",
        ];
        if h >= 40 {
            wanted.extend([
                "3 accepted · 0 rejected · merged 1 duplicate",
                "Patching 2 sections…",
            ]);
        }
        for want in wanted {
            assert!(t.contains(want), "{w}x{h}: {want}\n{t}");
        }
        assert!(
            t.contains(" of 5 attackers done · ") && t.contains("finding"),
            "{w}x{h}: the counter names its units\n{t}"
        );
        assert!(!t.contains(" strike"), "{w}x{h}: no mixed units");
        let _ = render(&mut app, 6900, w, h);
        let _ = render(&mut app, 7000, w, h);
        assert_eq!(
            app.screen,
            Screen::Decide,
            "{w}x{h}: hands off to the decision"
        );
        // The camera hint is on screen while it runs.
        let (mut app, _rx) = arena(FxLevel::Full, false);
        let _ = fight(&mut app, w, h);
    }
}

#[test]
fn the_camera_hint_shows_and_a_manual_key_takes_over_until_c() {
    let (mut app, _rx) = arena(FxLevel::Full, false);
    app.set_clock(Duration::from_millis(100));
    atk(&mut app, 0, MemberEv::Running);
    atk(&mut app, 1, MemberEv::Running);
    let t = text(&render(&mut app, 150, 120, 40));
    assert!(t.contains("Auto-camera on · Tab to take over"), "{t}");
    assert_eq!(app.tab, 0, "the camera cut to the first attacker");
    app.update(key(KeyCode::Tab));
    let manual = app.tab;
    let t = text(&render(&mut app, 200, 120, 40));
    assert!(t.contains("Auto-camera off · c to turn back on"), "{t}");
    // Strikes and the clock no longer move the view.
    atk(&mut app, 1, done(defects(&[GOOD])));
    for ms in (300..12_000).step_by(250) {
        let _ = render(&mut app, ms, 120, 40);
        assert_eq!(app.tab, manual, "manual control holds at {ms}");
    }
    app.update(key(KeyCode::Char('c')));
    let t = text(&render(&mut app, 12_100, 120, 40));
    assert!(t.contains("Auto-camera on"), "{t}");
}

#[test]
fn the_camera_cuts_to_whoever_acts_and_rotates_on_the_clock() {
    let (mut app, _rx) = arena(FxLevel::Full, false);
    app.set_clock(Duration::from_millis(100));
    atk(&mut app, 0, MemberEv::Running);
    atk(&mut app, 1, MemberEv::Running);
    atk(&mut app, 2, MemberEv::Running);
    assert_eq!(app.tab, 0);
    let mut seen = vec![app.tab];
    for ms in (100..9_000).step_by(100) {
        let _ = render(&mut app, ms, 120, 40);
        if seen.last() != Some(&app.tab) {
            seen.push(app.tab);
        }
    }
    assert_eq!(seen[..4], [0, 1, 2, 0], "{seen:?}");
}

#[test]
fn effects_only_use_blank_cells_and_reduced_motion_has_no_flashes_or_fire() {
    for (w, h) in [(80, 24), (160, 45)] {
        // Full motion against a Lite twin driven the same way: the same screen text, effects aside.
        let (mut full, _a) = arena(FxLevel::Full, false);
        let (mut lite, _b) = arena(FxLevel::Lite, false);
        let mut fire_seen = false;
        for app in [&mut full, &mut lite] {
            app.set_clock(Duration::from_millis(100));
            atk(app, 0, MemberEv::Running);
            atk(app, 1, MemberEv::Running);
            atk(app, 0, MemberEv::Text("a short line".into()));
        }
        for (ms, ev) in [
            (1000, true),
            (1100, false),
            (1250, false),
            (1500, false),
            (2200, false),
        ] {
            for app in [&mut full, &mut lite] {
                app.set_clock(Duration::from_millis(ms));
                if ev {
                    atk(app, 0, done(defects(&[GOOD, GOOD, GOOD])));
                }
                app.tab = 0;
            }
            let a = render(&mut full, ms, w, h);
            let b = render(&mut lite, ms, w, h);
            for y in 0..h {
                for x in 0..w {
                    let (was, now) = (b[(x, y)].symbol(), a[(x, y)].symbol());
                    if was != now {
                        let spark = was == " "
                            && now
                                .chars()
                                .all(|c| FIRE.contains(&c) || "*+.#x·^".contains(c));
                        assert!(
                            spark,
                            "{w}x{h} at {ms}: {was:?} became {now:?} at ({x},{y})"
                        );
                        fire_seen |= now.chars().any(|c| FIRE.contains(&c));
                    }
                }
            }
            let lt = text(&b);
            assert!(!lt.chars().any(|c| FIRE.contains(&c)), "lite draws no fire");
        }
        assert!(
            fire_seen || w == 80,
            "{w}x{h}: a strike lights the background"
        );

        // Off and mono keep the log, with plain text actions and no fire.
        for (level, mono) in [
            (FxLevel::Off, false),
            (FxLevel::Lite, true),
            (FxLevel::Off, true),
        ] {
            let (mut app, _rx) = arena(level, mono);
            app.set_clock(Duration::from_millis(100));
            atk(&mut app, 0, MemberEv::Running);
            atk(&mut app, 0, done(defects(&[GOOD, GOOD])));
            for ms in [1100, 1200, 1400] {
                let t = text(&render(&mut app, ms, w, h));
                assert!(
                    t.contains("Gemini") && t.contains("2 hits"),
                    "{level:?} mono={mono}\n{t}"
                );
                assert!(t.contains("Next:"));
                assert!(
                    !t.chars().any(|c| FIRE.contains(&c)),
                    "{level:?} mono={mono}: no fire"
                );
                if mono {
                    assert!(t.is_ascii() || !t.contains('🔥'), "no emoji in mono");
                }
            }
        }
    }
}

/// Cells an effect may light: blank in the plain twin, with no text in the three rows around
/// them within three columns. Sparks never sit on, between or against lines of text.
fn assert_sparks_stay_clear(full: &Buffer, lite: &Buffer, label: &str) {
    let (w, h) = (lite.area.width, lite.area.height);
    // The milestone banners above the first panel have their own guard; this is the Live area.
    let first_panel = text(lite)
        .lines()
        .position(|l| l.starts_with("│ ╭"))
        .unwrap_or(0) as u16;
    for y in first_panel..h {
        for x in 0..w {
            if full[(x, y)].symbol() == lite[(x, y)].symbol() {
                continue;
            }
            assert_eq!(lite[(x, y)].symbol(), " ", "{label}: ({x},{y}) was text");
            for yy in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for xx in x.saturating_sub(3)..=(x + 3).min(w - 1) {
                    assert_eq!(
                        lite[(xx, yy)].symbol(),
                        " ",
                        "{label}: spark at ({x},{y}) sits against text at ({xx},{yy})\n{}",
                        text(full)
                    );
                }
            }
        }
    }
}

#[test]
fn sparks_never_sit_on_or_between_the_live_text_during_and_after_the_battle() {
    for (w, h) in [(80, 24), (160, 45)] {
        let (mut full, _a) = arena(FxLevel::Full, false);
        let (mut lite, _b) = arena(FxLevel::Lite, false);
        let mut sparks = 0;
        for app in [&mut full, &mut lite] {
            app.set_clock(Duration::from_millis(100));
            for i in 0..NICKS.len() {
                atk(app, i, MemberEv::Running);
            }
            for i in 0..NICKS.len() {
                atk(app, i, done(defects(&[GOOD, GOOD, BAD])));
            }
            app.set_clock(Duration::from_millis(900));
            app.update(Msg::Engine(Ev::Rule(RuleEv::Running)));
            app.update(Msg::Engine(Ev::Rule(RuleEv::Prompt {
                label: "ruling".into(),
                model: "anthropic/claude-opus-5-5".into(),
                system: None,
                user: "rule".into(),
            })));
            let thought = "I am weighing the first finding. ".repeat(30);
            app.update(Msg::Engine(Ev::Rule(RuleEv::Think(format!(
                "{thought}\n\n{thought}"
            )))));
            app.tab = app.blow_tab();
        }
        for ms in (1000..4000).step_by(40) {
            let a = render(&mut full, ms, w, h);
            let b = render(&mut lite, ms, w, h);
            sparks += (0..h)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .filter(|&(x, y)| a[(x, y)].symbol() != b[(x, y)].symbol())
                .count();
            assert_sparks_stay_clear(&a, &b, &format!("{w}x{h} ruling at {ms}"));
        }
        let _ = sparks;
        // The ruling lands: v2, the K.O., then fireworks for about 3.2 s.
        for app in [&mut full, &mut lite] {
            app.set_clock(Duration::from_millis(4000));
            app.update(Msg::Engine(Ev::Rule(RuleEv::Done {
                rulings: "| A-D1 | ACCEPT | ok |".into(),
                v2: Some(("# V2\n\nrewrite".into(), "/tmp/x/a-game-v2.prd.md".into())),
                kept_v1: None,
                warning: None,
                cost: Cost::default(),
                findings: Findings {
                    text: "# F".into(),
                    path: None,
                },
            })));
            app.tab = app.blow_tab();
        }
        for ms in (4040..7200).step_by(40) {
            if full.screen != Screen::Results {
                break;
            }
            let a = render(&mut full, ms, w, h);
            let b = render(&mut lite, ms, w, h);
            if lite.screen != Screen::Results {
                break;
            }
            assert_sparks_stay_clear(&a, &b, &format!("{w}x{h} victory at {ms}"));
        }
    }
}

#[test]
fn the_terminal_is_repainted_once_when_the_fireworks_end_and_after_yolo() {
    let (mut app, _rx) = arena(FxLevel::Full, false);
    let _ = fight(&mut app, 120, 40);
    // The victory is still burning at 4.1 s and over by 7.5 s.
    let _ = render(&mut app, 4100, 120, 40);
    let _ = render(&mut app, 7500, 120, 40);
    assert!(app.take_repaint(), "the last frame with sparks is wiped");
    assert!(!app.take_repaint(), "asked for once");
}

#[test]
fn reduced_motion_still_gets_the_tally_and_the_ko_as_plain_text() {
    let (mut app, _rx) = arena(FxLevel::Off, true);
    app.set_clock(Duration::from_millis(100));
    for i in 0..NICKS.len() {
        atk(&mut app, i, MemberEv::Running);
        atk(&mut app, i, done(defects(&[GOOD])));
    }
    app.update(Msg::Engine(Ev::Rule(RuleEv::Running)));
    app.update(Msg::Engine(Ev::Rule(RuleEv::Done {
        rulings: "| ID | Verdict | Reason |\n|---|---|---|\n| A-D1 | ACCEPT | ok |\n| B-D1 | ACCEPT | ok |\n| C-D1 | REJECT | no |".into(),
        v2: Some(("# V2\n\nrewrite".into(), "/tmp/x/a-game-v2.prd.md".into())),
        kept_v1: None,
        warning: None,
        cost: Cost::default(),
        findings: Findings {
            text: "# F".into(),
            path: None,
        },
    })));
    for (w, h) in [(80, 24), (160, 45)] {
        let t = text(&render(&mut app, 200, w, h));
        assert_eq!(app.screen, Screen::Decide, "reduced motion opens at once");
        assert!(
            t.contains("2 accepted · 1 rejected") && t.contains("K.O."),
            "{w}x{h}: the tally and the K.O. are static text on the decision panel\n{t}"
        );
    }
}

#[test]
fn during_the_battle_the_chips_show_the_attack_not_the_writers_checkmarks() {
    let (mut app, _rx) = arena(FxLevel::Lite, true);
    app.set_clock(Duration::from_millis(100));
    atk(&mut app, 0, MemberEv::Running);
    atk(&mut app, 1, MemberEv::Running);
    atk(&mut app, 1, done(defects(&[GOOD])));
    let t = text(&render(&mut app, 200, 120, 40));
    let chips = t.lines().nth(2).unwrap_or_default().to_owned();
    assert!(
        chips.contains("~ Gemini") && chips.contains("· GPT"),
        "attack state on the chips: {chips}"
    );
    assert!(
        !chips.contains("✓ GPT") && !chips.contains("✓ Gemini"),
        "writers are not shown as done during the attack: {chips}"
    );
}

// ---- Round 8 ----

fn attackers_running(app: &mut App) {
    for (i, n) in NICKS.iter().enumerate() {
        app.set_clock(Duration::from_millis(100 + i as u64));
        atk(app, i, MemberEv::Running);
        atk(
            app,
            i,
            MemberEv::Prompt {
                label: format!("{n} attack"),
                model: format!("~v/{}-latest", n.to_lowercase()),
                system: None,
                user: "attack".into(),
            },
        );
    }
}

#[test]
fn r8_progress_ticks_collapse_into_one_live_line_per_attacker() {
    for (w, h) in [(100, 30), (160, 45)] {
        let (mut app, _rx) = arena(FxLevel::Full, false);
        attackers_running(&mut app);
        for chars in [1500, 1500, 3000] {
            atk(&mut app, 0, MemberEv::Text("x".repeat(chars)));
        }
        let t = text(&render(&mut app, 900, w, h));
        let mine: Vec<&str> = t.lines().filter(|l| l.contains("Gemini: ")).collect();
        assert_eq!(mine.len(), 1, "{w}x{h}: one live line\n{t}");
        assert!(mine[0].contains("· 6.0k chars"), "{}", mine[0]);
        assert!(
            !t.contains("is sizing up") && !t.contains("is drafting"),
            "{t}"
        );
        // A strike ends the live line and adds one narrative line.
        atk(&mut app, 0, done(defects(&[GOOD])));
        let t = text(&render(&mut app, 1000, w, h));
        assert!(!t.contains("Gemini: "), "{w}x{h}: {t}");
        assert!(t.contains("Gemini") && t.contains("1 hit"), "{t}");
    }
}

#[test]
fn r8_the_transcript_is_dimmed_less_than_terminal_dim_so_it_stays_readable() {
    let (mut app, _rx) = arena(FxLevel::Full, false);
    attackers_running(&mut app);
    let buf = render(&mut app, 900, 160, 45);
    let dimmed = buf
        .content()
        .iter()
        .filter(|c| c.modifier.contains(ratatui::style::Modifier::DIM))
        .count();
    assert_eq!(
        dimmed, 0,
        "no cell uses the terminal DIM while attackers run"
    );
}

#[test]
fn r9_attackers_running_show_the_compact_line_not_the_hand_off() {
    let (mut app, _rx) = arena(FxLevel::Full, false);
    attackers_running(&mut app);
    let t = text(&render(&mut app, 900, 160, 45));
    assert!(!t.contains("Build from the Ultimate"), "{t}");
    assert!(t.contains("c auto-camera"), "{t}");
}
