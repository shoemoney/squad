//! A run folder remembers what it cost, so reopening it shows real money.
use squad::files::{RunCosts, StageCost, load_run, write_costs};
use std::path::PathBuf;

fn folder(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("squad-r6-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let name = dir.file_name().unwrap().to_str().unwrap().to_owned();
    for nick in ["a", "b"] {
        std::fs::write(dir.join(format!("{name}-{nick}.prd.md")), "# PRD\n\nbody").unwrap();
    }
    dir
}

#[test]
fn costs_round_trip_through_run_json_and_old_folders_have_none() {
    let dir = folder("costs");
    let nicks = vec!["a".to_owned(), "b".to_owned()];
    assert!(load_run(&dir, &nicks, None).unwrap().costs.is_none());
    let costs = RunCosts {
        code: None,
        stages: vec![
            StageCost {
                stage: "writer:a".into(),
                micros: 120_000,
                unknown: false,
                ..Default::default()
            },
            StageCost {
                stage: "combine".into(),
                micros: 230_000,
                unknown: true,
                ..Default::default()
            },
        ],
        total_micros: 350_000,
        ..Default::default()
    };
    write_costs(&dir, &costs);
    assert!(dir.join("run.json").is_file());
    let back = load_run(&dir, &nicks, None).unwrap().costs.unwrap();
    assert_eq!(back, costs);
    assert_eq!(back.stage("combine").unwrap().micros, 230_000);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_live_run_writes_run_json_and_a_reopened_run_shows_the_same_total() {
    use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
    use squad::{
        app::{App, Look, Msg},
        config::Member,
        engine::{Ev, Kind, MemberEv},
        files::load_run,
        money::{Cost, Quote, QuoteLine},
    };
    let key = |code| {
        Msg::Key(KeyEvent {
            code,
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        })
    };
    let dir = folder("live");
    let members: Vec<Member> = ["a", "b"]
        .map(|n| Member {
            nick: n.into(),
            model: format!("~v/{n}"),
        })
        .to_vec();
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    let mut app = App::new(Look::plain(), members.clone(), tx);
    app.update(key(KeyCode::Enter));
    for c in "bees".chars() {
        app.update(key(KeyCode::Char(c)));
    }
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Quote {
        requires_price_approval: false,
        kind: Kind::Members,
        quote: Quote {
            title: "t".into(),
            lines: vec![QuoteLine {
                label: "a".into(),
                model: "m".into(),
                micros: 1,
            }],
            contingent: vec![],
            extra: None,
        },
        skipped: vec![],
    }));
    app.update(key(KeyCode::Enter));
    app.update(Msg::Engine(Ev::Started {
        folder: dir.clone(),
    }));
    for (i, micros) in [(0, 120_000u64), (1, 80_000)] {
        app.update(Msg::Engine(Ev::Member(
            i,
            MemberEv::Done {
                text: "# PRD\n\nbody".into(),
                warning: None,
                cost: Cost {
                    micros,
                    unknown: false,
                },
            },
        )));
    }
    let saved = std::fs::read_to_string(dir.join("run.json")).expect("run.json written");
    assert!(saved.contains("\"total_micros\": 200000"), "{saved}");
    let nicks: Vec<String> = members.iter().map(|m| m.nick.clone()).collect();
    let run = load_run(&dir, &nicks, None).unwrap();
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    let mut reopened = App::new(Look::plain(), members, tx);
    reopened.load(&run);
    assert_eq!(reopened.spent(), app.spent());
    assert_eq!(reopened.spent(), 200_000);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Reopen, Blow it up, fail the ruling, reopen, blow again: `run.json` never shrinks, and a
/// leftover temp file never lingers.
#[test]
fn run_json_never_shows_less_than_was_spent_across_reopens_and_blow_reruns() {
    use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
    use squad::{
        app::{App, Look, Msg},
        config::Member,
        engine::{Ev, Kind, MemberEv, RuleEv},
        files::{OutputDir, SavedFile, SavedRun},
        money::{Cost, Quote, QuoteLine},
    };
    let key = |code| {
        Msg::Key(KeyEvent {
            code,
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        })
    };
    let dir = folder("reopen-blow");
    let nicks = ["a", "b"];
    let members: Vec<Member> = nicks
        .map(|n| Member {
            nick: n.into(),
            model: format!("~v/{n}"),
        })
        .to_vec();
    let file = |name: &str| SavedFile {
        text: format!("# PRD {name}\n\nbody"),
        path: dir.join(name),
    };
    let stage = |s: &str, micros| StageCost {
        stage: s.into(),
        micros,
        unknown: false,
        ..Default::default()
    };
    // A first round already spent 300k: writers 150k, combine 50k, attackers 60k, ruling 40k.
    write_costs(
        &dir,
        &RunCosts {
            code: None,
            stages: vec![
                stage("writer:a", 100_000),
                stage("writer:b", 50_000),
                stage("combine", 50_000),
                stage("blow", 40_000),
            ],
            total_micros: 300_000,
            ..Default::default()
        },
    );
    let saved_run = || SavedRun {
        dir: OutputDir {
            path: dir.clone(),
            name: "game".into(),
        },
        idea: "bees".into(),
        costs: load_run(&dir, &["a".into(), "b".into()], None)
            .ok()
            .and_then(|r| r.costs),
        plans: vec![Some(file("a.prd.md")), Some(file("b.prd.md"))],
        ultimate: Some(file("u.prd.md")),
        v2: None,
        findings: None,
        idea_guessed: false,
    };
    let total = || {
        let t = std::fs::read_to_string(dir.join("run.json")).unwrap();
        serde_json::from_str::<RunCosts>(&t).unwrap().total_micros
    };
    let blow_round = |app: &mut App, attack: u64, ruling: u64| {
        app.update(key(KeyCode::Enter));
        app.update(Msg::Engine(Ev::Quote {
            requires_price_approval: false,
            kind: Kind::Blow,
            quote: Quote {
                title: "Blow".into(),
                lines: vec![QuoteLine {
                    label: "a".into(),
                    model: "m".into(),
                    micros: 1,
                }],
                contingent: vec![],
                extra: None,
            },
            skipped: vec![],
        }));
        app.update(key(KeyCode::Enter));
        for i in 0..2 {
            app.update(Msg::Engine(Ev::Attack(
                i,
                MemberEv::Done {
                    text: "x".into(),
                    warning: None,
                    cost: Cost {
                        micros: attack,
                        unknown: false,
                    },
                },
            )));
        }
        app.update(Msg::Engine(Ev::Rule(RuleEv::Failed {
            reason: "boom".into(),
            cost: Cost {
                micros: ruling,
                unknown: false,
            },
            findings: None,
        })));
    };
    let fresh = || {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), members.clone(), tx);
        app.load(&saved_run());
        app
    };
    let mut app = fresh();
    assert_eq!(app.spent(), 300_000, "a reopened run keeps its full total");
    blow_round(&mut app, 10_000, 5_000);
    assert_eq!(total(), 325_000, "reopen then blow writes run.json again");
    let before = total();
    // Blow again in the same session: the attackers' money must not leave the file.
    blow_round(&mut app, 20_000, 7_000);
    assert!(total() >= before + 47_000, "{} < {}", total(), before);
    // Reopen, then blow once more.
    let mut again = fresh();
    assert_eq!(again.spent(), total(), "reopen shows the file's total");
    let before = total();
    blow_round(&mut again, 1_000, 1_000);
    assert!(total() >= before + 3_000);
    assert!(
        !dir.join(".run.json.tmp").exists(),
        "no temp file is left behind"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
