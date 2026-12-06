//! Each PTY test runs alone in a supervised subprocess. Accepted checkpoints
//! record progress without extending the overall cap; cleanup stays supervised.
use std::{ffi::OsStr, process::Output};

#[allow(dead_code)]
pub fn run_command(args: &[&OsStr], seconds: f64) -> Output {
    std::process::Command::new("python3")
        .arg("-c")
        .arg(include_str!("pty_deadline.py"))
        .arg(seconds.to_string())
        .env("SQUAD_PTY_DEADLINE_MULTIPLIER", "1")
        .args(args)
        .output()
        .expect("launch PTY deadline supervisor")
}

/// True in the parent after successful supervision; false inside the test.
pub fn run_test(name: &str) -> bool {
    if std::env::var("SQUAD_PTY_SUPERVISED_TEST").as_deref() == Ok(name) {
        return false;
    }
    let deadline = squad_test_support::Deadline::new(
        std::time::Duration::from_secs(60),
        format!("PTY test {name} completion"),
    );
    let result = std::process::Command::new("python3")
        .arg("-c")
        .arg(include_str!("pty_deadline.py"))
        .arg(deadline.error().budget.as_secs_f64().to_string())
        .env(
            "SQUAD_PTY_DEADLINE_MULTIPLIER",
            deadline.error().multiplier.to_string(),
        )
        .arg(std::env::current_exe().expect("PTY test binary"))
        .args(["--exact", name, "--nocapture"])
        .env("SQUAD_PTY_SUPERVISED_TEST", name)
        .env("SQUAD_PTY_PROGRESS_WATCHDOG", "1")
        .output()
        .expect("launch PTY deadline supervisor");
    assert!(
        result.status.success(),
        "PTY test {name} failed under its scaled overall deadline (multiplier={}, {:?}):\n{}\n{}",
        deadline.error().multiplier,
        result.status,
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    true
}
