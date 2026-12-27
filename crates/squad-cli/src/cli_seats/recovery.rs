use crate::engine::{RecoveryAction, RecoveryOption};
// Cause-specific Claude recovery shared by the TUI and diagnostics.
use super::health::CliOutcome;
pub const GUIDE: &str = "Claude seats require Linux, the exact qualified native 2.1.346 binary, an inherited plan token and a doctor preflight reporting no server-managed settings. Keep OpenRouter (recommended), return Back, or exit. For qualified token mode: 1. Run claude setup-token yourself. 2. Set CLAUDE_CODE_OAUTH_TOKEN in the environment that starts Squad. 3. Restart Squad. A token cannot fix an unqualified binary, macOS admission or admin-managed settings.";
pub fn detail(outcome: &CliOutcome, linux: bool) -> &'static str {
    if !linux {
        return "Claude seats are not available on this OS. Keep OpenRouter (recommended), show the guide, or Back.";
    }
    match outcome {
        CliOutcome::Missing => {
            "Claude binary is missing. Keep OpenRouter (recommended), install Claude Code then confirm its binary path, or Back."
        }
        CliOutcome::Unconfirmed | CliOutcome::Unproven => {
            "The installed version differs from the qualified native 2.1.346 build; Claude may have auto-updated. Keep OpenRouter (recommended), confirm another binary path, or Back."
        }
        CliOutcome::LoggedOut | CliOutcome::AuthUnknown | CliOutcome::ApiBilling => {
            "CLAUDE_CODE_OAUTH_TOKEN is missing or unusable. Run claude setup-token, set CLAUDE_CODE_OAUTH_TOKEN in the environment that starts Squad, then restart Squad (recommended). Keep OpenRouter, or Back."
        }
        CliOutcome::DoctorUnknown => {
            "Could not check this account: temporary check failure, or an account with admin-managed settings on a Team/Enterprise plan. Try again (recommended), keep OpenRouter, or Back."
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
                | CliOutcome::LoggedOut
                | CliOutcome::AuthUnknown
                | CliOutcome::ApiBilling
                | CliOutcome::ManagedSettings
                | CliOutcome::DoctorUnknown
        )
}
pub fn options(outcome: &CliOutcome, linux: bool, skip: bool) -> Vec<String> {
    choices(outcome, linux, skip)
        .into_iter()
        .map(|o| o.label)
        .collect()
}
pub fn choices(outcome: &CliOutcome, linux: bool, skip: bool) -> Vec<RecoveryOption> {
    let router = RecoveryOption::new(
        "Use this seat's OpenRouter model (price shown next) (recommended)",
        RecoveryAction::OpenRouter,
    );
    let mut options = if !linux {
        vec![
            router,
            RecoveryOption::new(
                "Claude isolation requirements (show guide)",
                RecoveryAction::IsolationGuide,
            ),
        ]
    } else {
        match outcome {
            CliOutcome::DoctorUnknown => vec![
                RecoveryOption::new("Try again (recommended)", RecoveryAction::Recheck),
                RecoveryOption::new(
                    "Use this seat's OpenRouter model (price shown next)",
                    RecoveryAction::OpenRouter,
                ),
            ],
            CliOutcome::Missing => vec![
                router,
                RecoveryOption::new(
                    "Install Claude Code, then confirm the CLI path",
                    RecoveryAction::EnterPath,
                ),
            ],
            CliOutcome::Unconfirmed | CliOutcome::Unproven => {
                vec![
                    router,
                    RecoveryOption::new("Confirm another binary path", RecoveryAction::EnterPath),
                ]
            }
            CliOutcome::LoggedOut | CliOutcome::AuthUnknown | CliOutcome::ApiBilling => vec![
                RecoveryOption::new(
                    "Sign in with your plan (show setup-token guide) (recommended)",
                    RecoveryAction::LoginGuide,
                ),
                RecoveryOption::new(
                    "Use this seat's OpenRouter model (price shown next)",
                    RecoveryAction::OpenRouter,
                ),
            ],
            _ => vec![
                router,
                RecoveryOption::new(
                    "Claude isolation requirements (show guide)",
                    RecoveryAction::IsolationGuide,
                ),
            ],
        }
    }
    .into_iter()
    .collect::<Vec<_>>();
    if skip {
        options.push(RecoveryOption::new(
            "Leave this seat out",
            RecoveryAction::Skip,
        ));
    }
    options.push(RecoveryOption::new("Back", RecoveryAction::Back));
    options
}
/// Actionable diagnostics for a command-line user (there is no Back screen).
pub fn cli_detail(outcome: &CliOutcome, linux: bool) -> String {
    cli_text(detail(outcome, linux))
}
pub fn cli_text(text: &str) -> String {
    text.replace(
        "then confirm its binary path",
        "then run squad doctor --seats",
    )
    .replace("show the isolation guide", "read docs/cli-seats.md")
    .replace("show the guide", "read docs/cli-seats.md")
    .replace("or Back", "or exit doctor")
    .replace("return Back", "exit doctor")
    .replace(
        "confirm another binary path",
        "install/confirm the qualified Claude binary path, then run squad doctor --seats",
    )
    .replace(
        "Try again (recommended)",
        "Run squad doctor --seats again (recommended)",
    )
}

/// Keep retry available, but recommend the priced fallback after an inconclusive retry.
pub fn repeated_choices(options: &mut [RecoveryOption]) {
    for option in options.iter_mut() {
        option.label = option.label.replace(" (recommended)", "");
        if option.action == RecoveryAction::OpenRouter {
            option.label.push_str(" (recommended)");
        }
    }
    options.sort_by_key(|o| !o.label.contains("(recommended)"));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_token_and_binary_have_actionable_distinct_labels() {
        for (outcome, expected) in [
            (CliOutcome::LoggedOut, "CLAUDE_CODE_OAUTH_TOKEN is missing"),
            (CliOutcome::Missing, "binary is missing"),
        ] {
            let text = detail(&outcome, true);
            assert!(text.contains(expected), "{text}");
            assert!(!text.contains("not available here yet"));
            assert!(
                !options(&outcome, true, false)
                    .join(" ")
                    .contains("not available here yet")
            );
        }
        let text = cli_detail(&CliOutcome::LoggedOut, true);
        for step in [
            "claude setup-token",
            "environment that starts Squad",
            "restart Squad",
        ] {
            assert!(text.contains(step));
        }
    }
    #[test]
    fn doctor_text_only_names_things_a_command_line_user_can_do() {
        let missing = cli_detail(&CliOutcome::Missing, true);
        assert!(
            missing.contains("install Claude Code then run squad doctor --seats, or exit doctor"),
            "{missing}"
        );
        let retry = cli_detail(&CliOutcome::DoctorUnknown, true);
        assert!(
            retry.contains(". Run squad doctor --seats again (recommended)"),
            "{retry}"
        );
    }
    #[test]
    fn every_problem_has_one_recommended_choice_first_and_clean_doctor_text() {
        use CliOutcome::*;
        use RecoveryAction::{
            Back, EnterPath, IsolationGuide, LoginGuide, OpenRouter, Recheck, Skip,
        };
        for (outcome, linux_actions) in [
            (Missing, [OpenRouter, EnterPath]),
            (NotAdmitted, [OpenRouter, IsolationGuide]),
            (Unconfirmed, [OpenRouter, EnterPath]),
            (Unproven, [OpenRouter, EnterPath]),
            (LoggedOut, [LoginGuide, OpenRouter]),
            (AuthUnknown, [LoginGuide, OpenRouter]),
            (ApiBilling, [LoginGuide, OpenRouter]),
            (ManagedSettings, [OpenRouter, IsolationGuide]),
            (DoctorUnknown, [Recheck, OpenRouter]),
        ] {
            for linux in [true, false] {
                assert!(specialized(&outcome, linux));
                let text = cli_detail(&outcome, linux);
                for app_only in [
                    "Back",
                    "show the guide",
                    "confirm its binary path",
                    ". run ",
                ] {
                    assert!(!text.contains(app_only), "{text}");
                }
                let list = choices(&outcome, linux, true);
                let picks = list
                    .iter()
                    .filter(|o| o.label.contains("recommended"))
                    .count();
                assert_eq!(picks, 1, "{outcome:?}");
                assert!(list[0].label.ends_with(" (recommended)"), "{outcome:?}");
                let actions: Vec<_> = list.into_iter().map(|o| o.action).collect();
                let first = if linux {
                    linux_actions
                } else {
                    [OpenRouter, IsolationGuide]
                };
                assert_eq!(actions, [&first[..], &[Skip, Back]].concat(), "{outcome:?}");
            }
        }
    }
    #[test]
    fn inconclusive_retries_recommend_router_but_preserve_retry() {
        let text = detail(&CliOutcome::DoctorUnknown, true);
        assert!(text.contains("temporary check failure") && text.contains("Team/Enterprise"));
        let choices = options(&CliOutcome::DoctorUnknown, true, true);
        assert_eq!(choices[0], "Try again (recommended)");
        let mut choices = super::choices(&CliOutcome::DoctorUnknown, true, true);
        repeated_choices(&mut choices);
        let choices: Vec<_> = choices.into_iter().map(|o| o.label).collect();
        assert!(choices[0].contains("OpenRouter") && choices[0].contains("recommended"));
        assert!(choices.iter().any(|c| c == "Try again"));
        assert_eq!(choices.last().unwrap(), "Back");
    }
    #[test]
    fn the_sign_in_mark_can_be_moved_like_every_other() {
        let mut list = choices(&CliOutcome::LoggedOut, true, false);
        repeated_choices(&mut list);
        let marked: Vec<_> = list
            .iter()
            .filter(|o| o.label.contains("recommended"))
            .collect();
        assert_eq!(marked.len(), 1);
        assert_eq!(marked[0].action, RecoveryAction::OpenRouter);
    }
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
        assert!(
            CliOutcome::Safety {
                tool_tripwire: false
            }
            .label()
            .contains("isolation")
        );
    }
}

#[cfg(test)]
mod missing_tests {
    #[test]
    fn missing_binary_recommendation_agrees_with_options() {
        let o = crate::cli_seats::health::CliOutcome::Missing;
        assert!(super::detail(&o, true).contains("Keep OpenRouter (recommended)"));
        assert!(super::options(&o, true, false)[0].contains("OpenRouter"));
        assert_eq!(super::options(&o, true, false).last().unwrap(), "Back");
    }
}
