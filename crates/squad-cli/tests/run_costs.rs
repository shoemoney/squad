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
