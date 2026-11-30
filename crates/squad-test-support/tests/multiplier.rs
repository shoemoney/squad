use squad_test_support::{Deadline, MULTIPLIER_ENV};
use std::{process::Command, time::Duration};

#[test]
fn multiplier_is_strict_and_process_local() {
    const CHILD: &str = "SQUAD_MULTIPLIER_TEST_CHILD";
    if let Ok(expected) = std::env::var(CHILD) {
        let deadline = Deadline::new(Duration::from_secs(3), "multiplier contract");
        assert_eq!(
            deadline.error().multiplier,
            expected.parse::<u32>().unwrap()
        );
        assert_eq!(
            deadline.error().budget,
            Duration::from_secs(3 * u64::from(deadline.error().multiplier))
        );
        assert!(!deadline.expired());
        return;
    }
    for (value, expected, success) in [
        (None, "1", true),
        (Some("10"), "10", true),
        (Some("0"), "1", false),
        (Some("-1"), "1", false),
        (Some("oops"), "1", false),
        (Some("4294967296"), "1", false),
    ] {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "multiplier_is_strict_and_process_local",
                "--nocapture",
            ])
            .env(CHILD, expected)
            .env_remove(MULTIPLIER_ENV);
        if let Some(value) = value {
            command.env(MULTIPLIER_ENV, value);
        }
        let output = command.output().unwrap();
        assert_eq!(
            output.status.success(),
            success,
            "value={value:?}: {output:?}"
        );
        if !success {
            assert!(String::from_utf8_lossy(&output.stderr).contains("must be a positive integer"));
        }
    }
}
