//! The release table must be revisited whenever interactive source changes.
#[test]
fn every_interactive_source_change_requires_an_inventory_review() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let result = std::process::Command::new("python3")
        .arg(root.join("scripts/e2e/tui_inventory.py"))
        .arg("--check")
        .current_dir(root)
        .output()
        .expect("Python 3 is required for the release inventory check");
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn new_states_keys_commands_and_themes_without_rows_are_rejected() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let result = std::process::Command::new("python3")
        .arg(root.join("scripts/e2e/tui_inventory.py"))
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("Python 3 is required for staleness negative checks");
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
