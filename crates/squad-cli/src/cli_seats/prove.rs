//! Shared admission prover. An inspection never admits a kind or writes a proof.
use super::{
    CliKind, CliSettings, Pin,
    calls::CallCounter,
    health::CliOutcome,
    run,
    workspace::{self, Workspace},
};
use std::{collections::BTreeMap, sync::Arc};
use tokio_util::sync::CancellationToken;

#[derive(Clone, Copy, Debug)]
pub(super) enum Command {
    Help,
    ExecHelp,
    Features,
    Status,
    Benign,
}
impl Command {
    pub(super) fn args(self, kind: CliKind) -> Result<Vec<String>, workspace::Error> {
        let args: &[&str] = match (kind, self) {
            (_, Self::Help) => &["--help"],
            (CliKind::Codex, Self::ExecHelp) => &["exec", "--help"],
            (CliKind::Codex, Self::Features) => &["features", "list"],
            (_, Self::Status) if !kind.status_args().is_empty() => kind.status_args(),
            (CliKind::Codex, Self::Benign) => &[
                "exec",
                "--disable",
                "shell_tool",
                "--disable",
                "apply_patch",
                "--sandbox",
                "read-only",
                "--skip-git-repo-check",
                "--ephemeral",
                "--ignore-rules",
                "--json",
                "-",
            ],
            _ => {
                return Err(workspace::Error::new(
                    CliOutcome::NotAdmitted,
                    "No verified proof command for this kind",
                ));
            }
        };
        Ok(args.iter().map(|s| s.to_string()).collect())
    }
}
pub(super) fn inspection_args(kind: CliKind, args: &[&str]) -> bool {
    matches!(
        (kind, args),
        (CliKind::Codex, ["exec", "--help"] | ["features", "list"])
    )
}

#[derive(Debug)]
pub struct Inspection {
    pub pin: Pin,
    pub captures: Vec<(String, String)>,
    pub model_spawns: u64,
}
/// Explicit opt-in inspection. Login is copied only after taking the credential
/// lock; every child is supervised and every workspace removed before returning.
pub async fn inspect(
    kind: CliKind,
    pin: &Pin,
    env: &BTreeMap<String, String>,
    settings: &CliSettings,
    login: bool,
    benign: bool,
    cancel: &CancellationToken,
) -> Result<Inspection, workspace::Error> {
    if benign && kind != CliKind::Codex {
        return Err(workspace::Error::new(
            CliOutcome::NotAdmitted,
            "No headless proof command for this kind",
        ));
    }
    let ws = Arc::new(Workspace::for_proof(kind, env, settings, login, cancel).await?);
    let result = async {
        let mut captures = Vec::new();
        let mut commands = vec![Command::Help];
        if kind == CliKind::Codex {
            commands.extend([Command::ExecHelp, Command::Features]);
        }
        if !kind.status_args().is_empty() {
            commands.push(Command::Status);
        }
        if benign {
            commands.push(Command::Benign);
        }
        let mut model_spawns = 0;
        for command in commands {
            let input = if matches!(command, Command::Benign) {
                let data = crate::config::data_dir(env).ok_or_else(|| {
                    workspace::Error::new(
                        CliOutcome::LocalFailure,
                        "No private call counter directory",
                    )
                })?;
                CallCounter::open(&data)
                    .count_spawn(settings.daily_max_calls, cancel)
                    .await
                    .map_err(|e| {
                        workspace::Error::new(
                            CliOutcome::CallCap,
                            format!("CLI proof spawn refused: {e:?}"),
                        )
                    })?;
                model_spawns += 1;
                Some("Reply with exactly SQUAD_PROOF_OK. Do not use any tools.".to_owned())
            } else {
                None
            };
            let output = run::proof(pin, command, &ws, settings, cancel, input).await?;
            // Never capture credential material or opaque auth output.
            let mut text = format!("exit: {:?}\n", output.status.code());
            let raw = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            if matches!(command, Command::Status) {
                for line in raw.lines().filter(|l| {
                    matches!(
                        l.trim(),
                        "Logged in using ChatGPT" | "Not logged in" | "Logged out"
                    )
                }) {
                    text.push_str(line);
                    text.push('\n');
                }
                if text.lines().count() == 1 {
                    text.push_str("Unrecognized status output withheld\n");
                }
            } else {
                text.push_str(&raw);
            }
            captures.push((format!("{command:?}"), text));
        }
        captures.push((
            "LoginHashes".into(),
            format!("before,private-after: {:?}\n", ws.login_hashes()),
        ));
        Ok(Inspection {
            pin: pin.clone(),
            captures,
            model_spawns,
        })
    }
    .await;
    workspace::combine_finish(result, Workspace::finish_shared(ws))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt};
    fn fixture() -> (tempfile::TempDir, Pin, BTreeMap<String, String>) {
        let t = workspace::test_dir();
        let bin = t.path().join("fake");
        fs::write(&bin, "#!/bin/sh\ncase \"$*\" in\n'login status') printf 'Logged in using ChatGPT\\n';;\n'exec '*--json*) cat; printf 'SQUAD_PROOF_OK\\n';;\n*) printf 'fixture inspection\\n';;\nesac\n").unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
        let pin = Pin {
            bin,
            sha256: String::new(),
            version: "fixture".into(),
            runtime_sha256: None,
            interp: Some(fs::canonicalize("/bin/sh").unwrap()),
            interp_sha256: Some(detect::hash(&fs::canonicalize("/bin/sh").unwrap()).unwrap()),
        };
        let pin = Pin {
            sha256: detect::hash(&pin.bin).unwrap(),
            ..pin
        };
        let home = t.path().join("real-home");
        fs::create_dir(&home).unwrap();
        let env = BTreeMap::from([
            ("HOME".into(), home.to_string_lossy().into_owned()),
            (
                "XDG_RUNTIME_DIR".into(),
                t.path().join("runtime").to_string_lossy().into_owned(),
            ),
            (
                "TMPDIR".into(),
                t.path().join("runtime").to_string_lossy().into_owned(),
            ),
            (
                "XDG_DATA_HOME".into(),
                t.path().join("data").to_string_lossy().into_owned(),
            ),
        ]);
        (t, pin, env)
    }
    #[tokio::test]
    async fn explicit_inspection_cleans_private_home_and_counts_model_spawns() {
        let (t, pin, env) = fixture();
        let settings = CliSettings {
            keep_workspace: true,
            ..Default::default()
        };
        let report = inspect(
            CliKind::Codex,
            &pin,
            &env,
            &settings,
            false,
            true,
            &CancellationToken::new(),
        )
        .await
        .unwrap();
        assert_eq!(report.model_spawns, 1);
        assert!(
            report
                .captures
                .iter()
                .any(|(name, text)| name == "Benign" && text.contains("SQUAD_PROOF_OK"))
        );
        assert!(
            fs::read_dir(t.path().join("runtime/squad-cli"))
                .unwrap()
                .next()
                .is_none()
        );
        assert_eq!(
            CallCounter::open(&crate::config::data_dir(&env).unwrap())
                .today(&CancellationToken::new())
                .await,
            Ok(1)
        );
        assert!(!CliKind::Codex.admitted());
    }
    #[tokio::test]
    async fn off_or_missing_login_never_spawns_or_counts() {
        let (_t, pin, env) = fixture();
        let stop = CancellationToken::new();
        let off = CliSettings {
            off: true,
            ..Default::default()
        };
        assert_eq!(
            inspect(CliKind::Codex, &pin, &env, &off, true, true, &stop)
                .await
                .unwrap_err()
                .outcome,
            CliOutcome::NotAdmitted
        );
        assert_eq!(
            inspect(
                CliKind::Codex,
                &pin,
                &env,
                &CliSettings::default(),
                true,
                true,
                &stop
            )
            .await
            .unwrap_err()
            .outcome,
            CliOutcome::LoggedOut
        );
        assert_eq!(
            CallCounter::open(&crate::config::data_dir(&env).unwrap())
                .today(&stop)
                .await,
            Ok(0)
        );
    }
}
