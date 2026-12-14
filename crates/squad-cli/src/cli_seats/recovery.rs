//! Cause-specific Claude recovery shared by the TUI and diagnostics.
use super::health::CliOutcome;
pub const GUIDE: &str = "Claude seats require Linux, the exact qualified native 2.1.346 binary, an inherited plan token and a doctor preflight reporting no server-managed settings. Keep OpenRouter (recommended), return Back, or exit. For qualified token mode: 1. Run claude setup-token yourself. 2. Set CLAUDE_CODE_OAUTH_TOKEN in the environment that starts Squad. 3. Restart Squad. A token cannot fix an unqualified binary, macOS admission or admin-managed settings.";
pub fn detail(outcome: &CliOutcome, linux: bool) -> &'static str {
    if !linux {
        return "Claude seats are not available on this OS. Keep OpenRouter (recommended), show the guide, or Back.";
    }
    match outcome {
        CliOutcome::Unconfirmed | CliOutcome::Unproven => {
            "The installed version differs from the qualified native 2.1.346 build; Claude may have auto-updated. Keep OpenRouter (recommended), confirm another binary path, or Back."
        }
        CliOutcome::LoggedOut | CliOutcome::AuthUnknown | CliOutcome::ApiBilling => {
            "Claude plan token is missing or unusable. Run claude setup-token, set CLAUDE_CODE_OAUTH_TOKEN in the environment that starts Squad, then restart Squad (recommended). Keep OpenRouter, or Back."
        }
        CliOutcome::DoctorUnknown => {
            "Could not check this account for admin-managed settings (inconclusive doctor result). Try again (recommended), keep OpenRouter, or Back."
        }
        CliOutcome::ManagedSettings => {
            "This account has admin-managed settings; seats cannot run for it. Keep OpenRouter (recommended), show the guide, or Back."
        }
        _ => {
            "Claude seats require the qualified Linux native pin, an inherited plan token, and a successful managed-settings preflight. Keep OpenRouter (recommended), show the guide, or Back."
        }
    }
}
pub fn specialized(outcome: &CliOutcome, linux: bool) -> bool {
    !linux
        || matches!(
            outcome,
            CliOutcome::Missing
                | CliOutcome::NotAdmitted
                | CliOutcome::Unconfirmed
                | CliOutcome::Unproven
                | CliOutcome::BadFlags
                | CliOutcome::LoggedOut
                | CliOutcome::AuthUnknown
                | CliOutcome::ApiBilling
                | CliOutcome::ManagedSettings
                | CliOutcome::DoctorUnknown
        )
}
pub fn options(outcome: &CliOutcome, linux: bool, skip: bool) -> Vec<String> {
    let router = "Use this seat's OpenRouter model (price shown next) (recommended)";
    let mut options = if !linux {
        vec![
            router,
            "Claude seats are not available here yet (show guide)",
        ]
    } else {
        match outcome {
            CliOutcome::DoctorUnknown => vec![
                "Try again (recommended)",
                "Use this seat's OpenRouter model (price shown next)",
            ],
            CliOutcome::Unconfirmed | CliOutcome::Unproven => {
                vec![router, "Confirm another binary path"]
            }
            CliOutcome::LoggedOut | CliOutcome::AuthUnknown | CliOutcome::ApiBilling => vec![
                "Sign in with your plan (show setup-token guide; recommended)",
                "Use this seat's OpenRouter model (price shown next)",
            ],
            _ => vec![
                router,
                "Claude seats are not available here yet (show guide)",
            ],
        }
    }
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    if skip {
        options.push("Leave this seat out".into());
    }
    options.push("Back".into());
    options
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn claude_recovery_text_and_options_follow_each_cause() {
        for (outcome, text, option) in [
            (CliOutcome::Unconfirmed, "auto-updated", "Confirm another"),
            (CliOutcome::Unproven, "2.1.346", "Confirm another"),
            (
                CliOutcome::LoggedOut,
                "restart Squad",
                "show setup-token guide",
            ),
            (CliOutcome::ManagedSettings, "admin-managed", "show guide"),
            (CliOutcome::NotAdmitted, "preflight", "show guide"),
        ] {
            assert!(detail(&outcome, true).contains(text));
            let choices = options(&outcome, true, true);
            assert!(choices.iter().any(|s| s.contains(option)));
            assert!(choices.iter().any(|s| s.contains("recommended")));
            assert!(choices.iter().any(|s| s == "Leave this seat out"));
            assert_eq!(choices.last().unwrap(), "Back");
            if matches!(outcome, CliOutcome::Unconfirmed | CliOutcome::Unproven) {
                assert!(choices.iter().all(|s| !s.contains("setup-token")));
            }
        }
        assert!(detail(&CliOutcome::LoggedOut, false).contains("this OS"));
        assert!(
            options(&CliOutcome::LoggedOut, false, false)
                .iter()
                .all(|s| !s.contains("setup-token"))
        );
        for step in [
            "1. Run claude setup-token",
            "2. Set CLAUDE_CODE_OAUTH_TOKEN",
            "3. Restart Squad",
        ] {
            assert!(GUIDE.contains(step));
        }
        assert!(CliOutcome::Safety.label().contains("isolation"));
    }
}
