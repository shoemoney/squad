//! Round 7: the assembled summary, the battle's focus, reopened-plan costs, the fallback screen,
//! narrow headers, labelled options on the idea form and the picker, and one footer wording.
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect, style::Modifier};
use squad::{
    app::{App, Look, Msg, Screen},
    config::Member,
    engine::{Cmd, Ev, Kind, MemberEv},
    files::{OutputDir, RunCosts, SavedFile, SavedRun},
    money::{Cost, Quote, QuoteLine},
};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

fn key(code: KeyCode) -> Msg {
    Msg::Key(KeyEvent {
        code,
        modifiers: KeyModifiers::NONE,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    })
}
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
fn app() -> (App, UnboundedReceiver<Cmd>) {
    let (mut app, rx) = menu_app();
    app.update(key(KeyCode::Enter));
    (app, rx)
}
fn buffer(app: &mut App, w: u16, h: u16) -> Buffer {
    let area = Rect::new(0, 0, w, h);
    let mut buf = Buffer::empty(area);
    app.render(area, &mut buf);
    buf
}
fn screen(app: &mut App, w: u16, h: u16) -> String {
    let buf = buffer(app, w, h);
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| buf[(x, y)].symbol().to_owned())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn row_of(text: &str, needle: &str) -> Option<usize> {
    text.lines().position(|l| l.contains(needle))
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
fn done(text: &str, micros: u64) -> MemberEv {
    MemberEv::Done {
        text: text.into(),
        warning: None,
        cost: Cost {
            micros,
            unknown: false,
        },
    }
}
fn to_results(app: &mut App, rx: &mut UnboundedReceiver<Cmd>) {
    for c in "a game about bees".chars() {
        app.update(key(KeyCode::Char(c)));
    }
    app.update(key(KeyCode::Enter));
    let _ = rx.try_recv();
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    let _ = rx.try_recv();
    app.update(Msg::Engine(Ev::Started {
        folder: "/tmp/x/squad-prds/a-game".into(),
    }));
    assert_eq!(app.screen, Screen::Results);
}
fn saved(text: &str, name: &str) -> SavedFile {
    SavedFile {
        text: text.into(),
        path: format!("/tmp/x/squad-prds/a-game/{name}").into(),
    }
}
fn run_on_disk(total: u64) -> SavedRun {
    SavedRun {
        dir: OutputDir {
            path: "/tmp/x/squad-prds/a-game".into(),
            name: "a-game".into(),
        },
        idea: "a game about bees".into(),
        costs: Some(RunCosts {
            code: None,
            stages: vec![],
            total_micros: total,
            ..Default::default()
        }),
        plans: ["gemini", "opus", "gpt", "grok", "deepseek", "kimi"]
            .iter()
            .map(|n| {
                Some(saved(
                    &format!("# PRD from {n}\n\nbody"),
                    &format!("a-{n}.prd.md"),
                ))
            })
            .collect(),
        ultimate: Some(saved("# ULTIMATE-V1\n\nthe original", "a-ultimate.prd.md")),
        v2: None,
        findings: None,
        idea_guessed: false,
    }
}

#[test]
fn item1_all_writers_done_shows_the_assembled_summary_and_tab_still_reads_drafts() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, MemberEv::Running)));
    }
    for i in 0..5 {
        app.update(Msg::Engine(Ev::Member(
            i,
            done("# P\n\none two three", 1000),
        )));
    }
    app.update(Msg::Engine(Ev::Member(
        5,
        MemberEv::Failed {
            reason: "HTTP 500".into(),
            cost: Cost::default(),
        },
    )));
    assert_eq!(app.tab, app.combine_tab(), "the main view is the summary");
    for (w, h) in [(80, 24), (160, 45)] {
        let text = screen(&mut app, w, h);
        for needle in [
            "Squad assembled",
            "✓ Gemini",
            "✗ Kimi",
            "words",
            "Combine price",
            "Combine into the Ultimate PRD",
        ] {
            assert!(text.contains(needle), "{w}x{h} {needle}: {text}");
        }
    }
    app.update(key(KeyCode::Right));
    app.update(key(KeyCode::Right));
    assert_ne!(app.tab, app.combine_tab());
    app.tab = 0;
    assert!(screen(&mut app, 120, 40).contains("PRD ready"));
}

#[test]
fn item2_the_battle_panel_dominates_and_the_transcript_dims_while_attacks_run() {
    let (mut app, mut rx) = app();
    let mut look = Look::plain();
    look.no_color = false;
    app.load(&run_on_disk(0));
    let _ = rx.try_recv();
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Blow,
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Attack(0, MemberEv::Running)));
    app.update(Msg::Engine(Ev::Attack(
        0,
        MemberEv::Text("### D1. Too vague".into()),
    )));
    app.tab = 0;
    let text = screen(&mut app, 130, 50);
    let battle = row_of(&text, "Battle").expect("battle panel");
    let live = row_of(&text, "Live")
        .or_else(|| row_of(&text, "Transcript"))
        .expect("transcript");
    let next = row_of(&text, "While you wait:").expect("compact line");
    assert!(
        next - battle > battle - live,
        "battle {} rows vs transcript {} rows: {text}",
        next - battle,
        battle - live
    );
}

#[test]
fn item4_a_reopened_plan_says_what_it_cost_earlier_and_nothing_this_session() {
    let (mut app, _rx) = app();
    app.load(&run_on_disk(185_100));
    for (w, h) in [(80, 24), (130, 40), (160, 45)] {
        let text = screen(&mut app, w, h);
        assert!(!text.contains("Spent this run"), "{w}x{h}: {text}");
        assert!(
            text.contains("Spent on this plan earlier $0.1851"),
            "{w}x{h}: {text}"
        );
        assert!(text.contains("this session $0.0000"), "{w}x{h}: {text}");
        assert!(text.contains("nothing called yet"), "{w}x{h}: {text}");
    }
}

#[test]
fn item4_a_fresh_run_keeps_one_spent_number() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, done("# P\n\nbody", 2_000))));
    let text = screen(&mut app, 130, 40);
    assert!(
        text.contains("Spent this run") && !text.contains("this session"),
        "{text}"
    );
}

fn fallback_app() -> App {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, MemberEv::Running)));
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Fallback("claude-haiku-latest".into()),
    )));
    app.tab = 0;
    app
}

#[test]
fn item5_the_fallback_screen_explains_itself_and_nothing_truncates() {
    let mut app = fallback_app();
    let wide = screen(&mut app, 160, 45);
    assert!(
        wide.contains("Keep waiting for the fallback, claude-haiku-latest (recommended)"),
        "{wide}"
    );
    assert!(
        wide.contains("The fallback is a different model, so a provider error or a rejected answer from the first model does not repeat."),
        "{wide}"
    );
    for row in wide
        .lines()
        .filter(|r| r.contains("Keep waiting") || r.contains("The fallback is"))
    {
        assert!(!row.contains('…'), "{row}");
    }
    let narrow = screen(&mut app, 80, 24);
    assert!(narrow.contains("Keep waiting for the fallback"), "{narrow}");
    assert!(narrow.contains("different model"), "{narrow}");
    for row in narrow.lines() {
        assert_eq!(row.chars().count(), 80, "{row}");
    }
}

#[test]
fn item6_the_narrow_writer_header_keeps_name_state_and_elapsed() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, MemberEv::Running)));
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Text("hello there".into()),
    )));
    app.tab = 0;
    let text = screen(&mut app, 80, 24);
    let header = text
        .lines()
        .find(|l| l.contains("writing its PRD"))
        .unwrap_or_else(|| panic!("{text}"));
    assert!(
        header.contains("gemini") && header.contains("0:0") && header.contains("chars"),
        "{header}"
    );
    assert!(
        !header.contains("~v/gemini-latest"),
        "decorations go first: {header}"
    );
}

#[test]
fn item8_the_idea_form_and_the_picker_show_labelled_options() {
    let (mut app, _rx) = app();
    for (w, h) in [(80, 24), (160, 45)] {
        let text = screen(&mut app, w, h);
        assert!(text.contains("(recommended)"), "{w}x{h}: {text}");
        assert!(text.contains("Back to the menu"), "{w}x{h}: {text}");
    }
}

#[test]
fn item9_the_footer_matches_the_next_list_and_one_word_quits() {
    let (mut app, mut rx) = app();
    let _ = rx.try_recv();
    app.load(&run_on_disk(0));
    app.tab = 0;
    let text = screen(&mut app, 160, 45);
    assert!(!text.contains("Agent prompt"), "{text}");
    assert!(
        !text.contains("Stop and quit") && !text.contains("Exit ("),
        "{text}"
    );
    assert!(text.contains("Quit"), "{text}");
}

#[test]
fn item7_the_thinking_label_is_not_dimmed() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(0, MemberEv::Running)));
    app.tab = 0;
    let mut look = Look::plain();
    look.no_color = false;
    let buf = buffer(&mut app, 120, 40);
    for y in 0..40 {
        for x in 0..120 {
            assert!(
                !buf[(x, y)].modifier.contains(Modifier::DIM) || buf[(x, y)].symbol() == " ",
                "dim cell at {x},{y}"
            );
        }
    }
}

#[test]
fn item8_the_populated_saved_picker_lists_open_and_the_way_out() {
    let tmp = tempfile::tempdir().unwrap();
    for name in ["bee-game", "tax-tool"] {
        let dir = tmp.path().join("squad-prds").join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(format!("{name}-gemini.prd.md")),
            "# plan\n\nbody\n",
        )
        .unwrap();
        std::fs::write(dir.join("idea.txt"), format!("Idea for {name}\n")).unwrap();
    }
    let (mut app, _rx) = menu_app();
    app.set_base(tmp.path().to_path_buf());
    app.update(key(KeyCode::Char('7')));
    let text = screen(&mut app, 160, 45);
    assert!(
        text.contains("bee-game") && text.contains("tax-tool"),
        "{text}"
    );
    assert!(
        text.contains("Open the highlighted one (recommended)"),
        "{text}"
    );
    assert!(text.contains("Back to the menu"), "{text}");
    for row in screen(&mut app, 80, 24).lines() {
        assert_eq!(row.chars().count(), 80, "{row}");
    }
}

// ---- Review fixes (round 7b) ----

fn failed(micros: u64) -> MemberEv {
    MemberEv::Failed {
        reason: "HTTP 502".into(),
        cost: Cost {
            micros,
            unknown: false,
        },
    }
}

/// Six writers settled: five done and the last one failed, so the summary is open.
fn summary_with_one_failed() -> (App, UnboundedReceiver<Cmd>) {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    for i in 0..5 {
        app.update(Msg::Engine(Ev::Member(i, done("# P\n\nbody", 2_000))));
    }
    app.update(Msg::Engine(Ev::Member(5, failed(0))));
    while rx.try_recv().is_ok() {}
    (app, rx)
}

#[test]
fn review1_money_wording_is_true_through_reopen_retry_stream_fail_and_reopen_again() {
    let (mut app, mut rx) = app();
    for round in 0..2 {
        app.load(&run_on_disk(185_100));
        while rx.try_recv().is_ok() {}
        let text = screen(&mut app, 130, 40);
        assert!(text.contains("nothing called yet"), "round {round}: {text}");
        // A writer that failed before the plan was saved is retried and approved.
        app.update(Msg::Engine(Ev::Member(1, failed(0))));
        app.tab = 1;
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
        app.update(Msg::Engine(Ev::Member(1, MemberEv::Running)));
        for (w, h) in [(80, 24), (130, 40)] {
            let text = screen(&mut app, w, h);
            assert!(
                !text.contains("nothing called yet"),
                "streaming {w}x{h}: {text}"
            );
        }
        // The retry fails with no cost recorded: a call was still made.
        app.update(Msg::Engine(Ev::Member(1, failed(0))));
        for (w, h) in [(80, 24), (130, 40)] {
            let text = screen(&mut app, w, h);
            assert!(
                !text.contains("nothing called yet"),
                "failed {w}x{h}: {text}"
            );
            assert!(text.contains("this session $0.0000"), "{w}x{h}: {text}");
            assert!(text.contains("earlier $0.1851"), "{w}x{h}: {text}");
        }
    }
}

#[test]
fn review7_a_yolo_run_reopened_later_counts_only_this_sessions_money() {
    let (mut app, mut rx) = app();
    app.load(&run_on_disk(185_100));
    while rx.try_recv().is_ok() {}
    app.update(key(KeyCode::Char('2')));
    assert_eq!(app.screen, Screen::Finale);
    // Skip the staged reveal, then read the facts and the hand-off.
    app.update(key(KeyCode::Char(' ')));
    let finale = screen(&mut app, 130, 40);
    assert!(
        !finale.contains("cost $0.1851") && !finale.contains("and cost $0.1851."),
        "{finale}"
    );
    if finale.contains("took") {
        assert!(finale.contains("plus $0.1851 earlier"), "{finale}");
    }
    app.update(key(KeyCode::Char('p')));
    let text = screen(&mut app, 130, 40);
    assert!(
        text.contains("Spent this session $0.00 · earlier $0.1851"),
        "{text}"
    );
    assert!(!text.contains("Total spent this run"), "{text}");
}

#[test]
fn review2_every_footer_key_on_the_summary_works() {
    let (mut app, mut rx) = summary_with_one_failed();
    app.tab = app.combine_tab();
    let text = screen(&mut app, 160, 45);
    assert!(text.contains("Squad assembled"), "{text}");
    let footer = text
        .lines()
        .rev()
        .find(|l| l.contains("Quit"))
        .expect("footer")
        .trim_matches(|c| c == '│' || c == ' ')
        .to_owned();
    let mut seen = Vec::new();
    for part in footer.split(" · ") {
        let key_text = part.split("  ").next().unwrap_or(part);
        let first = part.split(' ').next().unwrap_or("");
        seen.push(first.to_owned());
        let _ = key_text;
    }
    for k in &seen {
        let tab = app.tab;
        match k.as_str() {
            "r" => {
                app.update(key(KeyCode::Char('r')));
                assert!(
                    matches!(rx.try_recv(), Ok(Cmd::PrepareRetry(5))),
                    "{footer}"
                );
            }
            "o" => {
                app.update(key(KeyCode::Char('o')));
                assert_eq!(app.screen, Screen::Reader, "{footer}");
                app.update(key(KeyCode::Esc));
                app.tab = tab;
            }
            "Tab/←/→" => {
                app.update(key(KeyCode::Tab));
                assert_ne!(app.tab, tab, "{footer}");
                app.tab = tab;
            }
            "Enter" | "1-4" | "1-3" | "1-2" | "1" | "p" | "d" | "n" | "q" | "x" | "Shift+Y"
            | "↑/↓" | "End" => {}
            other => panic!("unknown footer key {other:?} in {footer}"),
        }
    }
    assert!(
        seen.iter().any(|k| k == "r"),
        "the failed writer's retry key is advertised: {footer}"
    );
}

#[test]
fn review6_the_summary_does_not_pull_you_off_a_failed_tab_and_lists_every_retry() {
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Member(4, failed(0))));
    app.update(Msg::Engine(Ev::Member(5, failed(0))));
    app.tab = 5;
    for i in 0..4 {
        app.update(Msg::Engine(Ev::Member(i, done("# P\n\nbody", 2_000))));
    }
    assert_eq!(app.tab, 5, "stays on the failed writer's tab");
    app.tab = app.combine_tab();
    let text = screen(&mut app, 160, 45);
    assert!(
        text.contains("Retry deepseek first") && text.contains("Retry kimi first"),
        "{text}"
    );
}

#[test]
fn review5_the_summary_wording_follows_the_combine_state() {
    let (mut app, mut rx) = summary_with_one_failed();
    app.tab = app.combine_tab();
    let text = screen(&mut app, 160, 45);
    assert!(
        text.contains("Enter gets the combine price (recommended)"),
        "{text}"
    );
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombineAsking)));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Combine,
        quote: quote(),
        skipped: vec![],
    }));
    app.update(key(KeyCode::Esc));
    let text = screen(&mut app, 160, 45);
    assert!(
        !text.contains("Getting the combine price") && !text.contains("YOLO: combining now"),
        "{text}"
    );
}

#[test]
fn review4_the_fallback_money_note_survives_short_screens() {
    let (mut app, mut rx) = app();
    for c in "a game about bees".chars() {
        app.update(key(KeyCode::Char(c)));
    }
    app.update(key(KeyCode::Enter));
    let _ = rx.try_recv();
    let mut q = quote();
    q.extra = Some(QuoteLine {
        label: "fallbacks".into(),
        model: "extra".into(),
        micros: 600_000,
    });
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: q,
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    let _ = rx.try_recv();
    app.update(Msg::Engine(Ev::Started {
        folder: "/tmp/x/squad-prds/a-game".into(),
    }));
    app.update(Msg::Engine(Ev::Member(0, MemberEv::Running)));
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Fallback("claude-haiku-latest".into()),
    )));
    app.tab = 0;
    for (w, h) in [(80, 24), (80, 30), (100, 28), (130, 40), (160, 45)] {
        let text = screen(&mut app, w, h);
        assert!(
            text.contains("This writer: up to") || text.contains("This writer"),
            "{w}x{h}: {text}"
        );
    }
}

// ---- Round 8 ----

#[test]
fn r8_the_summary_has_no_nothing_to_open_warning_and_names_the_three_actions() {
    let (mut app, _rx) = summary_with_one_failed();
    app.tab = app.combine_tab();
    app.update(key(KeyCode::Char('o')));
    for (w, h) in [(80, 24), (160, 45)] {
        let text = screen(&mut app, w, h);
        assert!(!text.contains("Nothing to open"), "{w}x{h}: {text}");
    }
    let text = screen(&mut app, 160, 45);
    assert!(
        text.contains("Enter gets the combine price (recommended) · Tab moves to a draft · o opens the selected draft"),
        "{text}"
    );
}

#[test]
fn r8_the_approval_choice_is_the_same_inverse_bar_as_every_menu() {
    let (mut app, mut rx) = summary_with_one_failed();
    app.tab = app.combine_tab();
    app.update(key(KeyCode::Enter));
    assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareCombineAsking)));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Combine,
        quote: quote(),
        skipped: vec![],
    }));
    let text = screen(&mut app, 100, 30);
    assert!(!text.contains("> [Enter]"), "{text}");
    let buf = buffer(&mut app, 100, 30);
    let y = row_of(&text, "[Enter] Approve this price").expect("the approve row") as u16;
    let x = text
        .lines()
        .nth(y as usize)
        .unwrap()
        .find("[Enter]")
        .unwrap() as u16;
    assert!(
        buf[(x, y)].modifier.contains(Modifier::REVERSED),
        "the preselected row is an inverse bar"
    );
    let esc = row_of(&text, "[Esc]").unwrap() as u16;
    assert!(!buf[(x, esc)].modifier.contains(Modifier::REVERSED));
}

#[test]
fn r8_a_reopened_finale_reads_stored_times_and_counts_or_says_earlier_session() {
    use squad::files::{BlowTally, StageCost};
    let stage = |name: &str, secs: Option<u64>| StageCost {
        stage: name.into(),
        micros: 10,
        unknown: false,
        secs,
    };
    let mut run = run_on_disk(185_100);
    run.v2 = Some(saved("# V2\n\nrevised", "a-ultimate-v2.prd.md"));
    run.findings = Some(saved("# F", "a-blow-it-up.md"));
    run.costs = Some(RunCosts {
        cli: None,
        code: None,
        stages: ["gemini", "opus", "gpt", "grok", "deepseek", "kimi"]
            .iter()
            .map(|n| stage(&format!("writer:{n}"), Some(90)))
            .chain([stage("combine", Some(120)), stage("blow", Some(300))])
            .collect(),
        total_micros: 185_100,
        blow: Some(BlowTally {
            found: 26,
            accepted: 20,
            rejected: 4,
            merged: 2,
            other: 0,
            patched: 8,
        }),
    });
    let finale = |run: &SavedRun| {
        let (mut app, mut rx) = app();
        app.load(run);
        while rx.try_recv().is_ok() {}
        app.update(key(KeyCode::Char('1')));
        app.update(key(KeyCode::Char(' ')));
        let text = screen(&mut app, 130, 45);
        (text, app)
    };
    let (text, _) = finale(&run);
    assert!(text.contains("about 9 min"), "{text}");
    assert!(
        text.contains("found 26 issues, accepted 20, and patched 8 sections"),
        "{text}"
    );
    assert!(!text.contains("under a minute"), "{text}");
    // An old folder: no times, no counts.
    run.costs = Some(RunCosts {
        cli: None,
        code: None,
        stages: vec![],
        total_micros: 185_100,
        ..Default::default()
    });
    let (text, _) = finale(&run);
    assert!(text.contains("earlier session"), "{text}");
    assert!(
        !text.contains("under a minute") && !text.contains("min"),
        "{text}"
    );
    assert!(!text.contains("found "), "{text}");
}

#[test]
fn r8_stage_times_and_the_blow_tally_are_written_to_run_json() {
    use squad::engine::CombineEv;
    let dir = tempfile::tempdir().unwrap();
    let (mut app, mut rx) = app();
    to_results(&mut app, &mut rx);
    app.update(Msg::Engine(Ev::Started {
        folder: dir.path().to_path_buf(),
    }));
    app.set_clock(std::time::Duration::from_secs(100));
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# P\n\nbody", 2_000))));
    }
    app.set_clock(std::time::Duration::from_secs(250));
    app.tab = app.combine_tab();
    app.update(key(KeyCode::Enter));
    let _ = rx.try_recv();
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Combine,
        quote: quote(),
        skipped: vec![],
    }));
    app.set_clock(std::time::Duration::from_secs(260));
    app.update(key(KeyCode::Enter));
    app.set_clock(std::time::Duration::from_secs(380));
    app.update(Msg::Engine(Ev::Combine(CombineEv::Done {
        text: "# U\n\nbody".into(),
        warning: None,
        cost: Cost {
            micros: 5_000,
            unknown: false,
        },
        path: dir.path().join("u.prd.md"),
    })));
    let saved: RunCosts =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("run.json")).unwrap())
            .unwrap();
    assert_eq!(saved.stage("combine").unwrap().secs, Some(120), "{saved:?}");
    assert!(
        saved.stage("writer:gemini").unwrap().secs.is_some(),
        "{saved:?}"
    );
}

#[test]
fn r8_the_combine_start_card_stands_in_its_own_blank_band() {
    let (tx, mut rx) = unbounded_channel();
    let members = ["gemini", "opus", "gpt", "grok", "deepseek", "kimi"]
        .map(|n| Member {
            nick: n.into(),
            model: format!("~v/{n}-latest"),
        })
        .to_vec();
    let look = Look {
        theme: squad_ui::theme::Theme::with_mode(
            squad_ui::fx::ColorTier::TrueColor,
            squad_ui::fx::ThemeMode::Dark,
        ),
        level: squad_ui::fx::FxLevel::Full,
        no_color: false,
        ansi16: false,
    };
    let mut app = App::new(look, members, tx);
    app.update(key(KeyCode::Enter));
    to_results(&mut app, &mut rx);
    for i in 0..6 {
        app.update(Msg::Engine(Ev::Member(i, done("# P\n\nbody", 2_000))));
    }
    // Let the "squad assembled" cue play out before the combine starts.
    let _ = screen(&mut app, 120, 45);
    app.set_clock(std::time::Duration::from_millis(4000));
    let _ = screen(&mut app, 120, 45);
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
    app.set_clock(std::time::Duration::from_millis(5000));
    app.update(Msg::Engine(Ev::Combine(squad::engine::CombineEv::Running)));
    let _ = screen(&mut app, 120, 45);
    app.set_clock(std::time::Duration::from_millis(6200));
    let text = screen(&mut app, 120, 45);
    let at = row_of(&text, "COMBINING").expect("the title card shows");
    let lines: Vec<&str> = text.lines().collect();
    let inner_blank = |l: &str| {
        l.trim_matches(|c: char| c == '│' || c == ' ').is_empty()
            || l.trim_start_matches('│').trim().is_empty()
    };
    assert!(
        inner_blank(lines[at - 1]) && inner_blank(lines[at + 1]),
        "blank rows above and below the card:\n{text}"
    );
}

#[test]
fn r8b_a_retry_after_reopen_keeps_the_other_stage_times_and_times_only_its_writer() {
    use squad::files::StageCost;
    let dir = tempfile::tempdir().unwrap();
    let nicks = ["gemini", "opus", "gpt", "grok", "deepseek", "kimi"];
    let mut run = run_on_disk(185_100);
    run.dir.path = dir.path().to_path_buf();
    run.costs = Some(RunCosts {
        cli: None,
        code: None,
        stages: nicks
            .iter()
            .map(|n| StageCost {
                stage: format!("writer:{n}"),
                micros: 10,
                unknown: false,
                secs: Some(90),
            })
            .collect(),
        total_micros: 185_100,
        ..Default::default()
    });
    let (mut app, mut rx) = app();
    for round in 0..2 {
        app.load(&run);
        while rx.try_recv().is_ok() {}
        app.set_clock(std::time::Duration::from_secs(1000));
        app.update(Msg::Engine(Ev::Member(2, failed(0))));
        app.tab = 2;
        app.update(key(KeyCode::Char('r')));
        assert!(matches!(rx.try_recv(), Ok(Cmd::PrepareRetry(2))));
        app.update(Msg::Engine(Ev::Quote {
            requires_price_approval: false,
            kind: Kind::Retry(2),
            quote: quote(),
            skipped: vec![],
        }));
        app.update(key(KeyCode::Enter));
        app.update(Msg::Engine(Ev::Member(2, MemberEv::Running)));
        app.set_clock(std::time::Duration::from_secs(1030));
        app.update(Msg::Engine(Ev::Member(2, done("# P\n\nbody", 2_000))));
        let saved: RunCosts =
            serde_json::from_str(&std::fs::read_to_string(dir.path().join("run.json")).unwrap())
                .unwrap();
        for n in nicks {
            let want = if n == "gpt" { 30 } else { 90 };
            assert_eq!(
                saved.stage(&format!("writer:{n}")).unwrap().secs,
                Some(want),
                "round {round} {n}: {saved:?}"
            );
        }
        // Reopen from what was just written.
        run.costs = Some(saved);
    }
}
