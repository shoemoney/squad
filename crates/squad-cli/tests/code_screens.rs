//! The screens of the two code modes, driven as a state machine and read back from the buffer.
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use squad::{
    app::{App, Look, Msg, Screen},
    codepack::PackOptions,
    config::Member,
    engine::{Cmd, Ev, FitReport, FitRow, Kind, MemberEv},
    files::{self, CodeInfo, RunCosts},
    modes::Mode,
    money::{Cost, Quote, QuoteLine},
};
use squad_ui::{
    fx::{ColorTier, FxLevel, ThemeMode},
    theme::Theme,
};
use std::path::{Path, PathBuf};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

fn key_with(code: KeyCode, modifiers: KeyModifiers) -> Msg {
    Msg::Key(KeyEvent {
        code,
        modifiers,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    })
}
fn key(code: KeyCode) -> Msg {
    key_with(code, KeyModifiers::NONE)
}
fn ctrl(c: char) -> Msg {
    key_with(KeyCode::Char(c), KeyModifiers::CONTROL)
}
fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        app.update(key(KeyCode::Char(c)));
    }
}
fn members() -> Vec<Member> {
    ["gemini", "opus", "gpt", "grok", "deepseek", "kimi"]
        .map(|n| Member {
            nick: n.into(),
            model: format!("~v/{n}-latest"),
        })
        .to_vec()
}
fn moving_look() -> Look {
    Look {
        theme: Theme::with_mode(ColorTier::TrueColor, ThemeMode::Dark),
        level: FxLevel::Full,
        no_color: false,
        ansi16: false,
    }
}
/// A repository under `<tmp>/<name>`, with a lockfile and a test so there is something to skip and to read.
fn repo_in(tmp: &Path, name: &str) -> PathBuf {
    let root = tmp.join(name);
    for (path, text) in [
        ("README.md", "# Demo\n"),
        ("Cargo.toml", "[package]\nname = \"demo\"\n"),
        ("Cargo.lock", "# generated\n"),
        ("src/lib.rs", "pub fn run() {}\n"),
        ("tests/it.rs", "#[test]\nfn works() {}\n"),
    ] {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    }
    git_init(&root);
    root
}
fn git_init(root: &Path) {
    let ok = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["init", "-q"])
        .status()
        .unwrap()
        .success();
    assert!(ok, "git init");
}
/// The same files as `repo_in` but not a git repository.
fn plain_folder_in(tmp: &Path, name: &str, extra_files: usize) -> PathBuf {
    let root = tmp.join(name);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("README.md"), "# Demo\n").unwrap();
    for i in 0..extra_files {
        std::fs::write(root.join(format!("src/f{i}.rs")), "pub fn run() {}\n").unwrap();
    }
    root
}
fn app_in(base: &Path, look: Look) -> (App, UnboundedReceiver<Cmd>) {
    let (tx, rx) = unbounded_channel();
    let mut app = App::new(look, members(), tx);
    app.set_base(base.to_path_buf());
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
/// Wait until the worker has queued a result, without ticking. A tick would
/// show that result and hide the race these tests exist for.
fn wait_for_queued_repo_result(app: &App) {
    let start = std::time::Instant::now();
    while !app.repo_result_waiting() {
        assert!(
            start.elapsed() < std::time::Duration::from_secs(60),
            "the repo read never finished"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}
/// Let the repo read on its worker thread finish: tick until the "Reading the repo" line is gone.
fn settle(app: &mut App) {
    for _ in 0..400 {
        if !screen(app, 100, 30).contains("Reading the repo\u{2026}") {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        app.update(Msg::Tick);
    }
    panic!("the repo read never finished");
}
fn clean(text: &str, ctx: &str) {
    assert!(!text.contains('—'), "{ctx}: em dash\n{text}");
    assert!(!text.contains('\u{fe0f}'), "{ctx}: FE0F\n{text}");
}
const SIZES: [(u16, u16); 2] = [(80, 24), (160, 45)];

fn report(kind: Kind, swap: bool) -> FitReport {
    FitReport {
        kind,
        too_small: vec![FitRow {
            who: "gemini".into(),
            model: "~v/gemini-latest".into(),
            context: 200_000,
        }],
        needed: 410_000,
        pack_tokens: 380_000,
        swap_to: if swap {
            vec![("~v/gemini-latest".into(), "~v/big-latest".into())]
        } else {
            vec![]
        },
        can_trim: kind == Kind::Members,
        has_tests: true,
        tests_cut: 0,
    }
}

#[test]
fn code_review_opens_on_the_repo_and_shows_what_reading_it_means_at_both_sizes() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, _rx) = app_in(&root, Look::plain());
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    assert_eq!((app.screen.clone(), app.mode), (Screen::Repo, Mode::Review));
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        for want in [
            "Code Review",
            "Folder",
            "demo",
            "Files read",
            "Left out",
            "1 files",
            "tokens",
            "▸ 1  Read this repo (recommended)",
            "Change folder",
            "Back",
        ] {
            assert!(text.contains(want), "{w}x{h} missing {want}\n{text}");
        }
        clean(&text, "repo screen");
    }
}

#[test]
fn the_left_out_files_are_listed_with_their_reasons() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, _rx) = app_in(&root, Look::plain());
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    app.update(key(KeyCode::Char('s')));
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        assert!(
            text.contains("Cargo.lock") && text.contains("lockfile"),
            "{text}"
        );
        clean(&text, "skipped list");
    }
    app.update(key(KeyCode::Esc));
    assert_eq!(
        app.screen,
        Screen::Repo,
        "Esc closes the list, not the screen"
    );
    assert!(screen(&mut app, 100, 30).contains("Read this repo"));
}

#[test]
fn change_folder_completes_folders_as_you_type_and_reads_the_one_you_pick() {
    let tmp = tempfile::tempdir().unwrap();
    let alpha = repo_in(tmp.path(), "alpha-repo");
    repo_in(tmp.path(), "alpine-repo");
    let (mut app, _rx) = app_in(&alpha, Look::plain());
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    app.update(key(KeyCode::Char('2')));
    app.update(ctrl('u'));
    type_text(&mut app, &format!("{}/alp", tmp.path().display()));
    let text = screen(&mut app, 100, 30);
    assert!(
        text.contains("alpha-repo/") && text.contains("alpine-repo/"),
        "{text}"
    );
    app.update(key(KeyCode::Tab));
    type_text(&mut app, "i");
    app.update(key(KeyCode::Tab));
    assert!(screen(&mut app, 100, 30).contains("alpine-repo/"));
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    let text = screen(&mut app, 100, 30);
    assert!(text.contains("Repository  alpine-repo"), "{text}");
    assert!(text.contains("Read this repo (recommended)"));
    // Esc while typing keeps the folder it had.
    app.update(key(KeyCode::Char('2')));
    type_text(&mut app, "zzz");
    app.update(key(KeyCode::Esc));
    assert!(screen(&mut app, 100, 30).contains("Repository  alpine-repo"));
    // A folder with nothing to read says so and does not start.
    let empty = tmp.path().join("empty");
    std::fs::create_dir(&empty).unwrap();
    app.update(key(KeyCode::Char('2')));
    app.update(ctrl('u'));
    type_text(&mut app, &empty.display().to_string());
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    let text = screen(&mut app, 100, 30);
    assert!(text.contains("no text files to read"), "{text}");
}

#[test]
fn reading_the_repo_for_a_review_asks_the_engine_for_a_price() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, mut rx) = app_in(&root, Look::plain());
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    let Ok(Cmd::SubmitCode(job)) = rx.try_recv() else {
        panic!("a code job")
    };
    assert_eq!(job.mode, Mode::Review);
    assert!(job.repo.ends_with("demo"), "{:?}", job.repo);
    assert_eq!(job.opts, PackOptions::default());
    assert!(job.feature.is_empty() && job.context.is_none());
    assert_eq!(app.screen, Screen::Pricing(Kind::Members));
    // Cancelling the price goes back to the repo, not to an idea box.
    app.update(key(KeyCode::Esc));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Decline)));
    assert_eq!(app.screen, Screen::Repo);
    // Back leaves for the menu.
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    assert_eq!(app.screen, Screen::Menu);
}

#[test]
fn plan_a_new_feature_takes_the_repo_then_the_feature_text() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, mut rx) = app_in(&root, Look::plain());
    app.update(key(KeyCode::Char('2')));
    assert_eq!(
        (app.screen.clone(), app.mode),
        (Screen::Repo, Mode::Feature)
    );
    assert!(screen(&mut app, 100, 30).contains("Plan a New Feature"));
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    assert_eq!(app.screen, Screen::Idea);
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        assert!(text.contains("What should demo do"), "{w}x{h}\n{text}");
        assert!(text.contains("Your feature"), "{text}");
        assert!(
            text.contains("e.g. "),
            "an example hint shows while the box is empty\n{text}"
        );
        clean(&text, "feature box");
    }
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    assert!(rx.try_recv().is_err(), "an empty feature sends nothing");
    type_text(&mut app, "  add a web front end ");
    app.update(key_with(KeyCode::Enter, KeyModifiers::SHIFT));
    type_text(&mut app, "with login");
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    let Ok(Cmd::SubmitCode(job)) = rx.try_recv() else {
        panic!("a code job")
    };
    assert_eq!(job.mode, Mode::Feature);
    assert_eq!(job.feature, "add a web front end \nwith login");
    assert!(job.context.is_none(), "an earlier review is off by default");
    assert_eq!(app.screen, Screen::Pricing(Kind::Members));
    // Esc on the feature box goes back to the repo, not the menu.
    let (mut again, _rx) = app_in(&root, Look::plain());
    again.update(key(KeyCode::Char('2')));
    again.update(key(KeyCode::Enter));
    again.update(key(KeyCode::Esc));
    assert_eq!(again.screen, Screen::Repo);
}

#[test]
fn an_earlier_code_review_can_be_included_but_only_when_asked() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let review = tmp.path().join("squad-prds/demo-code-review");
    std::fs::create_dir_all(&review).unwrap();
    std::fs::write(review.join("demo-code-review.prd.md"), "REVIEW-TEXT F1").unwrap();
    // Without an earlier review there is no such option.
    let (mut none, _rx) = app_in(&repo_in(tmp.path(), "other"), Look::plain());
    none.update(key(KeyCode::Char('2')));
    none.update(key(KeyCode::Enter));
    assert!(!screen(&mut none, 100, 30).contains("earlier code review"));
    let (mut app, mut rx) = app_in(tmp.path(), Look::plain());
    // The folder is the one Squad runs in: point it at the repo with the review next to it.
    app.set_base(tmp.path().to_path_buf());
    app.update(key(KeyCode::Char('2')));
    app.update(key(KeyCode::Char('2')));
    app.update(ctrl('u'));
    type_text(&mut app, &root.display().to_string());
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    app.update(key(KeyCode::Char('1')));
    assert_eq!(app.screen, Screen::Idea);
    let text = screen(&mut app, 100, 30);
    assert!(
        text.contains("[ ] Ctrl+R  Include your earlier code review"),
        "{text}"
    );
    app.update(ctrl('r'));
    assert!(screen(&mut app, 100, 30).contains("[x] Ctrl+R"));
    type_text(&mut app, "dark mode");
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    let Ok(Cmd::SubmitCode(job)) = rx.try_recv() else {
        panic!()
    };
    assert_eq!(job.context.as_deref(), Some("REVIEW-TEXT F1"));
}

#[test]
fn the_feature_box_hint_rotates_and_holds_still_when_motion_is_off() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, _rx) = app_in(&root, moving_look());
    app.update(key(KeyCode::Char('2')));
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    app.set_clock(std::time::Duration::from_millis(2000));
    let first = screen(&mut app, 120, 32);
    app.set_clock(std::time::Duration::from_millis(6000));
    let second = screen(&mut app, 120, 32);
    let hint = |t: &str| {
        t.lines()
            .find_map(|l| l.split("e.g. ").nth(1).map(|r| r.trim().to_owned()))
            .unwrap_or_default()
    };
    assert!(!hint(&first).is_empty() && !hint(&second).is_empty());
    assert_ne!(hint(&first), hint(&second));
    assert!(
        app.animating(),
        "the loop keeps redrawing while the hints rotate"
    );
    // Reduced motion: the first example, always.
    let (mut still, _rx) = app_in(&root, Look::plain());
    still.update(key(KeyCode::Char('2')));
    still.update(key(KeyCode::Enter));
    still.set_clock(std::time::Duration::from_millis(2000));
    let a = screen(&mut still, 120, 32);
    still.set_clock(std::time::Duration::from_millis(6000));
    let b = screen(&mut still, 120, 32);
    assert_eq!(hint(&a), hint(&b));
    // The repo read ticks while it runs; once it is done nothing animates.
    for _ in 0..400 {
        if !still.animating() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        still.set_clock(std::time::Duration::from_millis(6000));
    }
    assert!(!still.animating());
}

#[test]
fn the_fit_screen_lists_who_is_too_small_and_each_choice_does_what_it_says() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let go = |swap: bool| {
        let (mut app, mut rx) = app_in(&root, Look::plain());
        app.update(key(KeyCode::Char('3')));
        settle(&mut app);
        settle(&mut app);
        app.update(key(KeyCode::Enter));
        settle(&mut app);
        let _ = rx.try_recv();
        app.update(Msg::Engine(Ev::Fit(report(Kind::Members, swap))));
        (app, rx)
    };
    let (mut app, mut rx) = go(true);
    assert_eq!(app.screen, Screen::Fit);
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        for want in [
            "too big for some models",
            "gemini: gemini-latest holds only 200.0k tokens",
            "Swap: gemini-latest -> big-latest",
            "▸ 1  Swap in models that fit (recommended)",
            "Leave out the tests",
            "Limit to some folders or files",
            "Cancel",
        ] {
            assert!(text.contains(want), "{w}x{h} missing {want}\n{text}");
        }
        clean(&text, "fit screen");
    }
    app.update(key(KeyCode::Char('1')));
    assert!(matches!(rx.try_recv(), Ok(Cmd::FitSwap)));
    assert_eq!(app.screen, Screen::Pricing(Kind::Members));

    let (mut app, mut rx) = go(true);
    app.update(key(KeyCode::Char('2')));
    assert!(matches!(rx.try_recv(), Ok(Cmd::FitNoTests)));

    // Paths are typed with type-ahead from the repo.
    let (mut app, mut rx) = go(true);
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    type_text(&mut app, "s");
    let text = screen(&mut app, 100, 30);
    assert!(text.contains("src/"), "{text}");
    app.update(key(KeyCode::Tab));
    type_text(&mut app, ", READ");
    app.update(key(KeyCode::Tab));
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    let Ok(Cmd::FitPaths(paths)) = rx.try_recv() else {
        panic!("paths")
    };
    assert_eq!(paths, ["src/", "README.md"]);

    // Cancel sends nothing and goes back to the repo.
    let (mut app, mut rx) = go(true);
    app.update(key(KeyCode::Esc));
    assert!(matches!(rx.try_recv(), Ok(Cmd::Decline)));
    assert_eq!(app.screen, Screen::Repo);

    // With no model big enough the swap is not offered, and the first real choice is recommended.
    let (mut app, _rx) = go(false);
    let text = screen(&mut app, 100, 30);
    assert!(!text.contains("Swap in models"), "{text}");
    assert!(text.contains("Leave out the tests (recommended)"), "{text}");
}

#[test]
fn a_fit_problem_at_the_combine_or_blow_stage_offers_a_swap_or_cancel_only() {
    let (mut app, _rx) = {
        let (tx, rx) = unbounded_channel();
        (App::new(Look::plain(), members(), tx), rx)
    };
    app.update(Msg::Engine(Ev::Fit(report(Kind::Blow, true))));
    let text = screen(&mut app, 100, 30);
    assert!(
        text.contains("Swap in models that fit") && text.contains("Cancel"),
        "{text}"
    );
    assert!(
        !text.contains("Leave out the tests") && !text.contains("Limit to some"),
        "{text}"
    );
}

#[test]
fn yolo_takes_the_swap_by_itself_and_stops_when_there_is_none() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, mut rx) = app_in(&root, Look::plain());
    app.set_yolo(true, None, 150.0);
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    let _ = rx.try_recv();
    app.update(Msg::Engine(Ev::Fit(report(Kind::Members, true))));
    assert!(
        matches!(rx.try_recv(), Ok(Cmd::FitSwap)),
        "YOLO swaps by itself"
    );
    assert_ne!(app.screen, Screen::Fit);
    app.update(Msg::Engine(Ev::Fit(report(Kind::Members, false))));
    assert_eq!(
        app.screen,
        Screen::Fit,
        "no swap exists, so a person decides"
    );
    assert!(rx.try_recv().is_err());
}

#[test]
fn the_price_screen_names_the_pack_and_what_caching_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, _rx) = app_in(&root, Look::plain());
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    app.update(Msg::Engine(Ev::QuoteNote(vec![
        "Code pack: 5 files, 8 lines, about 400 tokens; read by 6 calls in this step, sent first so it can be cached.".into(),
        "Typical cost: about $0.0100 (most runs land near this; the worst case above is the most it can cost).".into(),
    ])));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: Quote {
            title: "Six PRDs".into(),
            lines: vec![QuoteLine {
                label: "gemini".into(),
                model: "~v/gemini-latest".into(),
                micros: 20_000,
            }],
            contingent: vec![],
            extra: None,
        },
        skipped: vec![],
    }));
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        assert!(text.contains("Code pack: 5 files"), "{w}x{h}\n{text}");
        assert!(text.contains("Typical cost: about $0.01 ("), "{text}");
        assert!(text.contains("Worst-case total"), "{text}");
        clean(&text, "price screen");
    }
}

#[test]
fn saved_code_runs_are_tagged_and_reopen_with_their_mode() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("squad-prds/demo-code-review");
    std::fs::create_dir_all(&folder).unwrap();
    for (name, text) in [
        ("demo-code-review-gemini.prd.md", "# a"),
        ("demo-code-review-opus.prd.md", "# b"),
        ("demo-code-review-ultimate.prd.md", "# u"),
        ("demo-code-review.prd.md", "# final"),
        ("idea.txt", "Code review of the repository `demo`"),
    ] {
        std::fs::write(folder.join(name), text).unwrap();
    }
    files::write_costs(
        &folder,
        &RunCosts {
            code: Some(CodeInfo {
                mode: "review".into(),
                repo: "/work/demo".into(),
                name: "demo".into(),
                pack_sha256: "ab".repeat(32),
                files: 5,
                skipped: 1,
                tokens: 400,
            }),
            ..RunCosts::default()
        },
    );
    let (mut app, _rx) = app_in(tmp.path(), Look::plain());
    app.update(key(KeyCode::Char('7')));
    assert_eq!(app.screen, Screen::Saved);
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        assert!(text.contains("demo-code-"), "{text}");
        assert!(text.contains("🔍"), "{w}x{h} the mode mark\n{text}");
        assert!(
            text.contains("review 2 reviews"),
            "the final file is not a writer\n{text}"
        );
        clean(&text, "picker");
    }
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    assert_eq!(app.mode, Mode::Review);
    let text = screen(&mut app, 100, 30);
    assert!(text.contains("Code Review of demo"), "{text}");
}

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

fn every_code_screen_survives_every_small_size_without_dashes_or_panics_at(ws: &[u16], hs: &[u16]) {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let mut screens: Vec<(&str, App)> = Vec::new();
    for (label, keys, fit) in [
        ("repo", vec![KeyCode::Char('3')], None),
        ("repo-feature", vec![KeyCode::Char('2')], None),
        (
            "skipped",
            vec![KeyCode::Char('3'), KeyCode::Char('s')],
            None,
        ),
        (
            "editing",
            vec![KeyCode::Char('3'), KeyCode::Char('2')],
            None,
        ),
        (
            "feature-box",
            vec![KeyCode::Char('2'), KeyCode::Enter],
            None,
        ),
        ("fit", vec![KeyCode::Char('3'), KeyCode::Enter], Some(true)),
        (
            "fit-nothing",
            vec![KeyCode::Char('3'), KeyCode::Enter],
            Some(false),
        ),
    ] {
        let (mut app, _rx) = app_in(&root, moving_look());
        for k in keys {
            app.update(key(k));
        }
        if let Some(swap) = fit {
            app.update(Msg::Engine(Ev::Fit(report(Kind::Members, swap))));
        }
        screens.push((label, app));
    }
    let mut broken = Vec::new();
    for (label, app) in &mut screens {
        for &w in ws {
            for &h in hs {
                let drawn =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| screen(app, w, h)));
                match drawn {
                    Ok(text) if text.contains('—') || text.contains('\u{fe0f}') => {
                        broken.push(format!("{label} {w}x{h}: dash or FE0F"));
                    }
                    Ok(_) => {}
                    Err(_) => broken.push(format!("{label} {w}x{h}: panicked")),
                }
            }
        }
    }
    broken.dedup();
    assert!(
        broken.is_empty(),
        "{} failures, first: {:?}",
        broken.len(),
        &broken[..broken.len().min(12)]
    );
}

#[test]
fn every_code_screen_survives_every_small_size_without_dashes_or_panics() {
    let (ws, hs) = sweep_axes(false);
    every_code_screen_survives_every_small_size_without_dashes_or_panics_at(&ws, &hs);
}

#[test]
#[ignore = "exhaustive 10..=60 by 5..=30 sweep; run with --ignored (nightly CI)"]
fn every_code_screen_survives_every_small_size_without_dashes_or_panics_exhaustive() {
    let (ws, hs) = sweep_axes(true);
    every_code_screen_survives_every_small_size_without_dashes_or_panics_at(&ws, &hs);
}

#[test]
fn the_repo_read_shows_its_progress_and_escape_stops_it_without_leaving_the_screen() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, _rx) = app_in(&root, Look::plain());
    app.update(key(KeyCode::Char('3')));
    // The worker often finishes before the next key on a fast runner. Do not tick:
    // a tick would show that result. Esc must still stop the read the screen shows.
    wait_for_queued_repo_result(&app);
    let text = screen(&mut app, 100, 30);
    assert!(text.contains("Reading the repo\u{2026}"), "{text}");
    assert!(text.contains("Esc"), "{text}");
    app.update(key(KeyCode::Esc));
    assert_eq!(
        app.screen,
        Screen::Repo,
        "Esc stops the read, it does not leave"
    );
    let text = screen(&mut app, 100, 30);
    assert!(
        !text.contains("Reading the repo\u{2026}") && text.contains("cancelled"),
        "{text}"
    );
    // A second Esc goes back.
    app.update(key(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Menu);
}

#[test]
fn a_highlight_moved_while_the_repo_read_is_still_showing_is_kept() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, _rx) = app_in(&root, Look::plain());
    app.update(key(KeyCode::Char('3')));
    // The result is queued and the screen still says it is reading. Down moves
    // the highlight; showing the result in that same turn must not snap it back.
    wait_for_queued_repo_result(&app);
    let before = screen(&mut app, 100, 30);
    assert!(before.contains("Reading the repo\u{2026}"), "{before}");
    app.update(key(KeyCode::Down));
    let text = screen(&mut app, 100, 30);
    assert!(
        text.contains("\u{25b8} 2  Change folder") && !text.contains("Reading the repo\u{2026}"),
        "{text}"
    );
    assert!(
        !text.contains("\u{25b8} 1  Read this repo"),
        "the move was snapped back to the recommendation\n{text}"
    );
}

#[test]
fn secrets_left_out_are_listed_as_possible_secrets_and_never_shown() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    std::fs::write(root.join(".env.local"), "TOKEN=hunter2\n").unwrap();
    let key_text = format!(
        "const K: &str = \"{}\";\n",
        ["AKIA", "IOSFODNN7EXAMPLE"].concat()
    );
    std::fs::write(root.join("src/keys.rs"), key_text).unwrap();
    let (mut app, _rx) = app_in(&root, Look::plain());
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    app.update(key(KeyCode::Char('s')));
    let text = screen(&mut app, 120, 40);
    assert!(
        text.contains(".env.local") && text.contains("possible secret (file name)"),
        "{text}"
    );
    assert!(
        text.contains("src/keys.rs") && text.contains("possible secret (AWS access key)"),
        "{text}"
    );
    assert!(
        !text.contains("hunter2") && !text.contains("IOSFODNN7EXAMPLE"),
        "{text}"
    );
}

#[test]
fn yolo_stops_when_the_same_fit_screen_comes_back_after_a_swap() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, mut rx) = app_in(&root, Look::plain());
    app.set_yolo(true, None, 150.0);
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    settle(&mut app);
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    let _ = rx.try_recv();
    app.update(Msg::Engine(Ev::Fit(report(Kind::Members, true))));
    assert!(matches!(rx.try_recv(), Ok(Cmd::FitSwap)));
    app.update(Msg::Engine(Ev::Fit(report(Kind::Members, true))));
    assert!(rx.try_recv().is_err(), "no second swap command in a loop");
    assert_eq!(app.screen, Screen::Fit);
    assert!(
        app.notice
            .as_deref()
            .is_some_and(|n| n.contains("YOLO stopped") && n.contains("twice")),
        "{:?}",
        app.notice
    );
}

#[test]
fn a_free_code_run_writes_its_code_info_to_run_json_when_the_folder_is_made() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, _rx) = app_in(&root, Look::plain());
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    app.update(Msg::Engine(Ev::Pack(squad::engine::PackInfo {
        mode: Mode::Review,
        name: "demo".into(),
        repo: root.clone(),
        files: 3,
        skipped: 1,
        lines: 9,
        tokens: 500,
        size: (1_200, 40),
        only_file: None,
        est_tokens: 400,
        bytes: 100,
        hash: "abc".into(),
    })));
    let folder = tmp.path().join("run");
    std::fs::create_dir_all(&folder).unwrap();
    app.update(Msg::Engine(Ev::Started {
        folder: folder.clone(),
    }));
    let info = files::read_code_info(&folder).expect("run.json holds the code info at spend 0");
    assert_eq!(
        (info.mode.as_str(), info.pack_sha256.as_str()),
        ("review", "abc")
    );
}

#[test]
fn the_repo_read_ticks_and_finishes_without_any_key() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, _rx) = app_in(&root, Look::plain());
    app.update(key(KeyCode::Char('3')));
    assert!(
        app.animating(),
        "a repo read keeps the screen ticking even with effects off"
    );
    let mut clock = std::time::Duration::ZERO;
    for _ in 0..400 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        clock += std::time::Duration::from_millis(10);
        app.set_clock(clock);
        if !app.animating() {
            break;
        }
    }
    assert!(!app.animating(), "the read finished on its own");
    let text = screen(&mut app, 100, 30);
    assert!(!text.contains("Reading the repo\u{2026}"), "{text}");
    assert!(text.contains("tokens"), "{text}");
}

// ---- Design Review ----

#[test]
fn the_design_box_refuses_a_bad_address_and_sends_a_good_one_with_the_repo() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, mut rx) = app_in(tmp.path(), Look::plain());
    app.update(key(KeyCode::Char('4')));
    assert_eq!(app.screen, Screen::Idea);
    assert_eq!(app.mode, Mode::Design);
    let text = screen(&mut app, 110, 32);
    assert!(
        text.contains("Which page should the squad review"),
        "{text}"
    );
    assert!(text.contains("Page address"), "{text}");
    // Not http or https: said in plain words, nothing is sent, the box stays.
    type_text(&mut app, "ftp://example.com");
    app.update(key(KeyCode::Enter));
    assert!(rx.try_recv().is_err(), "nothing is sent for a bad address");
    assert_eq!(app.screen, Screen::Idea);
    assert!(screen(&mut app, 110, 32).contains("http and https"));
    // A good address plus a repo folder on line 2.
    app.update(ctrl('u'));
    type_text(&mut app, "localhost:3000");
    app.update(key_with(KeyCode::Enter, KeyModifiers::SHIFT));
    type_text(&mut app, &root.display().to_string());
    app.update(key(KeyCode::Enter));
    let Ok(Cmd::SubmitCode(job)) = rx.try_recv() else {
        panic!("a design job")
    };
    assert_eq!(job.mode, Mode::Design);
    assert_eq!(job.feature, "http://localhost:3000");
    assert_eq!(job.repo, root);
    assert_eq!(app.screen, Screen::Pricing(Kind::Members));
    // The page alone: no repo.
    let (mut app, mut rx) = app_in(tmp.path(), Look::plain());
    app.update(key(KeyCode::Char('4')));
    type_text(&mut app, "https://example.com/pricing");
    app.update(key(KeyCode::Enter));
    let Ok(Cmd::SubmitCode(job)) = rx.try_recv() else {
        panic!("a design job")
    };
    assert!(job.repo.as_os_str().is_empty());
    assert_eq!(job.feature, "https://example.com/pricing");
}

#[test]
fn a_folder_that_is_not_a_git_repository_says_so_and_does_not_recommend_reading_it_blind() {
    let tmp = tempfile::tempdir().unwrap();
    // Tiny: Change folder is the recommended row and the one preselected.
    let tiny = plain_folder_in(tmp.path(), "scratch", 1);
    let (mut app, _rx) = app_in(&tiny, Look::plain());
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        for want in [
            "scratch is not a git repository",
            "read every text file under it",
            "(2 files)",
            "Read this folder anyway",
            "▸ 2  Change folder (recommended)",
            "Back",
        ] {
            assert!(text.contains(want), "{w}x{h} missing {want}\n{text}");
        }
        assert!(!text.contains("Repository  scratch"), "{text}");
        assert!(!text.contains("Read this repo"), "{text}");
        clean(&text, "non-git repo screen");
    }
    // Enter on the preselected row opens the folder box instead of pricing.
    app.update(key(KeyCode::Enter));
    assert!(screen(&mut app, 100, 30).contains("Folder"));
    // Big enough: reading anyway is the recommended row.
    let big = plain_folder_in(tmp.path(), "bigger", 6);
    let (mut app, mut rx) = app_in(&big, Look::plain());
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    let text = screen(&mut app, 80, 24);
    assert!(
        text.contains("▸ 1  Read this folder anyway (recommended)"),
        "{text}"
    );
    app.update(key(KeyCode::Enter));
    settle(&mut app);
    assert!(matches!(rx.try_recv(), Ok(Cmd::SubmitCode(_))));
}

#[test]
fn an_empty_repository_cannot_be_read_and_recommends_changing_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let empty = tmp.path().join("hollow");
    std::fs::create_dir_all(&empty).unwrap();
    git_init(&empty);
    let (mut app, mut rx) = app_in(&empty, Look::plain());
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        assert!(text.contains("no text files to read"), "{w}x{h}\n{text}");
        assert!(
            text.contains("▸ 2  Change folder (recommended)"),
            "{w}x{h}\n{text}"
        );
        assert!(
            !text.contains("Read this repo (recommended)"),
            "{w}x{h}\n{text}"
        );
        assert!(
            text.contains("Read this repo (nothing to read here)"),
            "{w}x{h}\n{text}"
        );
        assert!(text.contains("Back"), "{text}");
        clean(&text, "empty repo screen");
    }
    // Enter does something: it opens the folder box.
    app.update(key(KeyCode::Enter));
    assert!(rx.try_recv().is_err());
    let text = screen(&mut app, 100, 30);
    assert!(
        text.contains("No folder starts like that.") || text.contains("/"),
        "{text}"
    );
}

#[test]
fn the_left_out_list_has_a_labelled_back_option() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, _rx) = app_in(&root, Look::plain());
    app.update(key(KeyCode::Char('3')));
    settle(&mut app);
    app.update(key(KeyCode::Char('s')));
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        assert!(
            text.contains("▸ 1  ← Back (recommended)"),
            "{w}x{h}\n{text}"
        );
    }
    app.update(key(KeyCode::Enter));
    assert!(screen(&mut app, 100, 30).contains("Read this repo"));
}

fn price_quote(title: &str, names: &[&str]) -> Msg {
    Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: Quote {
            title: title.into(),
            lines: names
                .iter()
                .map(|n| QuoteLine {
                    label: (*n).into(),
                    model: format!("~vendor/{n}-flash-latest"),
                    micros: 13_200,
                })
                .collect(),
            contingent: vec![QuoteLine {
                label: "repair".into(),
                model: "~v/cheap".into(),
                micros: 81_400,
            }],
            extra: Some(QuoteLine {
                label: "If a model fails: up to 3 tries, then the fallback model claude-haiku-latest (also up to 3 tries)".into(),
                model: String::new(),
                micros: 2_378_000,
            }),
        },
        skipped: vec![],
    })
}

fn to_price(app: &mut App) {
    app.update(key(KeyCode::Char('3')));
    settle(app);
    settle(app);
    app.update(key(KeyCode::Enter));
    settle(app);
}

#[test]
fn the_price_screen_keeps_its_total_and_options_on_a_small_terminal_and_explains_the_token_figure()
{
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, _rx) = app_in(&root, Look::plain());
    to_price(&mut app);
    app.update(Msg::Engine(Ev::QuoteNote(vec![
        "Code pack: 24 files, 754 lines, about 15.6k tokens at most (the repo screen shows the likely size, which is smaller; the price uses this upper bound); read by 3 calls in this step, sent first so it can be cached.".into(),
        "With caching, likely the same: none of these calls is expected to re-read a cached pack at a listed cache price.".into(),
    ])));
    app.update(price_quote(
        "Three PRDs written at the same time",
        &["dsflash", "gemflash", "mini"],
    ));
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        for want in [
            "Worst-case total",
            "After you approve",
            "[Enter] Approve this price and start (recommended)",
            "[Esc]   Cancel; nothing is sent",
        ] {
            assert!(text.contains(want), "{w}x{h} missing {want}\n{text}");
        }
        clean(&text, "price screen");
    }
    let wide = screen(&mut app, 160, 45);
    assert!(
        wide.contains("about 15.6k tokens at most (the repo screen shows the likely size"),
        "{wide}"
    );
    assert!(!wide.contains("(worst case for the price)"), "{wide}");
}

#[test]
fn a_skipped_writer_is_not_counted_in_the_price_heading_or_blamed_for_failed_attempts() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, _rx) = app_in(&root, Look::plain());
    to_price(&mut app);
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: Quote {
            title: "Two PRDs written at the same time · broken skipped: not in OpenRouter's model list".into(),
            lines: vec![
                QuoteLine { label: "dsflash".into(), model: "~d/flash".into(), micros: 13_200 },
                QuoteLine { label: "lyria".into(), model: "g/lyria".into(), micros: 0 },
            ],
            contingent: vec![],
            extra: None,
        },
        skipped: vec![(
            "broken".into(),
            "nobody/x is not in OpenRouter's model list, so its price is unknown and no call was made.".into(),
        )],
    }));
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        let flat = text
            .replace('│', " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        // A Code Review calls them reviews, not PRDs.
        assert!(!flat.contains("PRD"), "{w}x{h}\n{text}");
        assert!(!flat.contains("Three reviews"), "{w}x{h}\n{text}");
        assert!(
            flat.contains("Two reviews written at the same time"),
            "{w}x{h}\n{text}"
        );
        assert!(
            flat.contains("broken skipped: not in OpenRouter's model list"),
            "{w}x{h}\n{text}"
        );
    }
}

#[test]
fn money_actually_spent_is_rounded_half_up_so_the_screen_matches_run_json() {
    use squad::app::fmt_spent;
    // run.json holds 233411 micros: the screen must read $0.2334, not $0.2335.
    assert_eq!(fmt_spent(233_411), "$0.2334");
    assert_eq!(fmt_spent(233_450), "$0.2335");
    assert_eq!(fmt_spent(0), "$0.00");
    assert_eq!(fmt_spent(20), "$0.0001");
    assert_eq!(fmt_spent(12_346_000), "$12.35");
}

/// A saved code run of `mode_key` opened from disk and taken to the finale.
fn finale_of_saved_run(tmp: &Path, mode_key: &str, repo: &str) -> App {
    let folder = tmp.join("squad-prds/demo-code-run");
    std::fs::create_dir_all(&folder).unwrap();
    for (name, text) in [
        ("demo-code-run-gemini.prd.md", "# a"),
        ("demo-code-run-opus.prd.md", "# b"),
        ("demo-code-run-ultimate.prd.md", "# u"),
        ("demo-code-run-ultimate-v2.prd.md", "# v2"),
        ("demo-code-run.prd.md", "# final"),
        ("demo-code-run-blow-it-up.md", "# findings"),
        ("idea.txt", "x"),
    ] {
        std::fs::write(folder.join(name), text).unwrap();
    }
    files::write_costs(
        &folder,
        &RunCosts {
            code: Some(CodeInfo {
                mode: mode_key.into(),
                repo: repo.into(),
                name: "demo".into(),
                pack_sha256: "ab".repeat(32),
                files: 5,
                skipped: 1,
                tokens: 400,
            }),
            ..RunCosts::default()
        },
    );
    let (mut app, _rx) = app_in(tmp, Look::plain());
    let nicks: Vec<String> = members().into_iter().map(|m| m.nick).collect();
    let run = files::load_run(&folder, &nicks, None).unwrap();
    app.load(&run);
    app.update(key(KeyCode::Enter));
    assert_eq!(app.screen, Screen::Finale);
    app
}

#[test]
fn the_finale_sends_code_runs_to_the_repository_and_everything_else_to_an_empty_folder() {
    for (mode, repo, want, not_want) in [
        (
            "review",
            "/work/demo",
            "in the repository /work/demo",
            "new empty folder",
        ),
        (
            "feature",
            "/work/demo",
            "in the repository /work/demo",
            "new empty folder",
        ),
        (
            "design",
            "/work/demo",
            "in the repository /work/demo",
            "new empty folder",
        ),
        (
            "design",
            "https://example.com/page",
            "new empty folder",
            "in the repository",
        ),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let mut app = finale_of_saved_run(tmp.path(), mode, repo);
        for (w, h) in [(80, 24), (160, 45)] {
            let text = screen(&mut app, w, h);
            let flat = text
                .replace('│', " ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            assert!(
                flat.contains(want),
                "{mode} {repo} {w}x{h} missing {want}\n{text}"
            );
            assert!(!flat.contains(not_want), "{mode} {repo} {w}x{h}\n{text}");
            assert!(!flat.contains("new empty …"), "{text}");
            clean(&text, "finale");
        }
    }
}

#[test]
fn the_handoff_prompt_names_the_same_file_the_finale_shows_as_the_final_plan() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = finale_of_saved_run(tmp.path(), "review", "/work/demo");
    let text = screen(&mut app, 200, 50);
    assert!(text.contains("-ultimate-v2.prd.md"), "{text}");
    assert!(text.contains("reads the final plan above"), "{text}");
    // Save the prompt next to the plan and read it back.
    app.update(key(KeyCode::Char('s')));
    let folder = tmp.path().join("squad-prds/demo-code-run");
    let saved: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.to_string_lossy().contains("prompt"))
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect();
    assert_eq!(saved.len(), 1, "one saved prompt: {saved:?}");
    assert!(
        saved[0].contains("demo-code-run-ultimate-v2.prd.md"),
        "{}",
        saved[0]
    );
    assert!(!saved[0].contains("demo-code-run.prd.md"), "{}", saved[0]);
    assert!(
        saved[0].contains("Work only inside `/work/demo`"),
        "{}",
        saved[0]
    );
}

#[test]
fn a_writer_skipped_before_any_call_does_not_claim_every_attempt_was_tried() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, _rx) = app_in(&root, Look::plain());
    to_price(&mut app);
    app.update(price_quote("Six PRDs", &["gemini"]));
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Started {
        folder: tmp.path().join("squad-prds/demo-code-review"),
    }));
    assert_eq!(app.screen, Screen::Results);
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Failed {
            reason: "x/y is not in OpenRouter's model list, so its price is unknown and no call was made.".into(),
            cost: Cost::default(),
        },
    )));
    app.update(Msg::Engine(Ev::Member(
        1,
        MemberEv::Failed {
            reason: "HTTP 500 after 3 attempts".into(),
            cost: Cost::default(),
        },
    )));
    for (w, h) in SIZES {
        app.tab = 0;
        let skipped = screen(&mut app, w, h);
        assert!(
            skipped.contains("Skipped before any call"),
            "{w}x{h}\n{skipped}"
        );
        assert!(skipped.contains("Nothing was sent"), "{skipped}");
        assert!(!skipped.contains("Every attempt and fallback"), "{skipped}");
        app.tab = 1;
        let failed = screen(&mut app, w, h);
        assert!(
            failed.contains("Every attempt and fallback was tried first"),
            "{failed}"
        );
    }
}

#[test]
fn the_finale_paths_show_their_whole_file_names_at_both_sizes() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = finale_of_saved_run(tmp.path(), "review", "/work/demo");
    for (w, h) in SIZES {
        let text = screen(&mut app, w, h);
        for name in [
            "demo-code-run-ultimate-v2.prd.md",
            "demo-code-run-blow-it-up.md",
        ] {
            assert!(
                text.lines().any(|l| l.contains(name)),
                "{name} not whole at {w}x{h}\n{text}"
            );
        }
        let path_rows: Vec<&str> = text
            .lines()
            .filter(|l| {
                l.contains("squad-prds") || l.contains(".prd.md") || l.contains("blow-it-up")
            })
            .collect();
        assert!(
            path_rows.iter().all(|l| !l.contains('…')),
            "{w}x{h}\n{text}"
        );
        clean(&text, "finale");
    }
}

#[test]
fn a_writer_with_a_model_not_in_the_catalogue_shows_as_skipped_with_no_retry() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo_in(tmp.path(), "demo");
    let (mut app, mut rx) = app_in(&root, Look::plain());
    to_price(&mut app);
    app.update(price_quote("Six PRDs", &["gemini"]));
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Started {
        folder: tmp.path().join("squad-prds/demo-code-review"),
    }));
    app.update(Msg::Engine(Ev::Member(
        0,
        MemberEv::Failed {
            reason: "x/y is not in OpenRouter's model list, so its price is unknown and no call was made.".into(),
            cost: Cost::default(),
        },
    )));
    while rx.try_recv().is_ok() {}
    let nick = app.members[0].member.nick.clone();
    for (w, h) in SIZES {
        app.tab = 1;
        let other = screen(&mut app, w, h);
        let flat = other.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            flat.contains(&format!("{nick} skipped")),
            "{w}x{h}\n{other}"
        );
        assert!(!flat.contains(&format!("× {nick}")), "{w}x{h}\n{other}");
        assert!(!flat.contains("Retry failed"), "{w}x{h}\n{other}");
        assert!(!flat.contains("1 failed"), "{w}x{h}\n{other}");
        app.tab = 0;
        let own = screen(&mut app, w, h);
        let flat = own.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(flat.contains("Continue without"), "{w}x{h}\n{own}");
        assert!(flat.contains("(recommended)"), "{w}x{h}\n{own}");
        assert!(flat.contains("Change"), "{w}x{h}\n{own}");
        assert!(flat.contains("Quit"), "{w}x{h}\n{own}");
        assert!(!flat.contains("Retry "), "{w}x{h}\n{own}");
        assert!(!flat.contains("r: retry"), "{w}x{h}\n{own}");
        clean(&own, "skipped");
    }
    app.update(key(KeyCode::Char('r')));
    assert!(rx.try_recv().is_err(), "r must not retry a skipped writer");
}
