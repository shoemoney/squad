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
        stages: vec![
            StageCost {
                stage: "writer:a".into(),
                micros: 120_000,
                unknown: false,
            },
            StageCost {
                stage: "combine".into(),
                micros: 230_000,
                unknown: true,
            },
        ],
        total_micros: 350_000,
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
        folder: dir.to_string_lossy().into_owned(),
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
