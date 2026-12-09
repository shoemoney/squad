//! Loading a step 1 result folder from disk (`squad --open`).
use squad::files::load_run;

fn nicks() -> Vec<String> {
    ["gemini", "opus", "gpt"].map(String::from).to_vec()
}

fn folder(files: &[(&str, &str)]) -> (tempfile::TempDir, std::path::PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("squad-prds/a-game-about-bees");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
    }
    (root, dir)
}

#[test]
fn loads_member_prds_the_ultimate_prd_and_an_earlier_round() {
    let (_root, dir) = folder(&[
        ("a-game-about-bees-gemini.prd.md", "# gemini"),
        (
            "a-game-about-bees-opus-via-minimax-m4.prd.md",
            "# opus via a fallback",
        ),
        ("a-game-about-bees-ultimate.prd.md", "# v1"),
        ("a-game-about-bees-ultimate-v2.prd.md", "# v2"),
        ("a-game-about-bees-blow-it-up.md", "# findings"),
    ]);
    let run = load_run(&dir, &nicks(), Some("  A game about BEES!  ")).unwrap();
    assert_eq!(run.idea, "A game about BEES!");
    assert!(!run.idea_guessed);
    assert_eq!(run.dir.name, "a-game-about-bees");
    assert_eq!(run.plans[0].as_ref().unwrap().text, "# gemini");
    assert_eq!(run.plans[1].as_ref().unwrap().text, "# opus via a fallback");
    assert!(run.plans[2].is_none());
    assert_eq!(run.ultimate.unwrap().text, "# v1");
    assert_eq!(run.v2.unwrap().text, "# v2");
    assert_eq!(run.findings.unwrap().text, "# findings");
}

#[test]
fn without_an_idea_the_folder_name_is_used_and_said_so() {
    let (_root, dir) = folder(&[("a-game-about-bees-ultimate.prd.md", "# v1")]);
    let run = load_run(&dir, &nicks(), None).unwrap();
    assert_eq!(run.idea, "a game about bees");
    assert!(run.idea_guessed);
}

#[test]
fn a_folder_with_nothing_to_blow_up_is_refused_with_what_was_looked_for() {
    let (_root, dir) = folder(&[("a-game-about-bees-gemini.prd.md", "# one only")]);
    let error = load_run(&dir, &nicks(), None).unwrap_err();
    assert!(
        error.contains("no Ultimate PRD") && error.contains("a-game-about-bees-ultimate.prd.md"),
        "{error}"
    );
    let error = load_run(&dir.join("missing"), &nicks(), None).unwrap_err();
    assert!(error.contains("not a folder"), "{error}");
}

#[test]
fn a_saved_idea_beats_the_folder_name_and_an_explicit_idea_beats_both() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("a-game");
    std::fs::create_dir_all(&dir).unwrap();
    for n in nicks() {
        std::fs::write(dir.join(format!("a-game-{n}.prd.md")), "# plan\n").unwrap();
    }
    std::fs::write(dir.join("idea.txt"), "A Game, exactly as typed!\n").unwrap();
    let run = load_run(&dir, &nicks(), None).unwrap();
    assert_eq!(run.idea, "A Game, exactly as typed!");
    assert!(!run.idea_guessed);
    let run = load_run(&dir, &nicks(), Some("Given")).unwrap();
    assert_eq!(run.idea, "Given");
}
