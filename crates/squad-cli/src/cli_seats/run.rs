//! Shared private process supervision for diagnostics and explicit admission proofs.
use super::{
    CliSettings, Pin, detect,
    health::CliOutcome,
    workspace::{self, Workspace},
};
use std::{
    process::{Output, Stdio},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    process::{Child, Command},
};
use tokio_util::sync::CancellationToken;
struct Group {
    child: Child,
    pid: u32,
    armed: bool,
}
impl Drop for Group {
    fn drop(&mut self) {
        // Also covers a caller dropping the probe future.
        if !self.armed {
            return;
        }
        let _ = signal_group(self.pid, rustix::process::Signal::KILL);
    }
}
async fn drain<R: tokio::io::AsyncRead + Unpin>(
    mut r: R,
    data: &mut Vec<u8>,
    cap: usize,
) -> std::io::Result<()> {
    let mut block = [0; 8192];
    loop {
        let n = r.read(&mut block).await?;
        if n == 0 {
            return Ok(());
        }
        if data.len() + n > cap {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "CLI probe output cap exceeded",
            ));
        }
        data.extend_from_slice(&block[..n]);
    }
}
struct ProbeWait(CancellationToken);
impl Drop for ProbeWait {
    fn drop(&mut self) {
        self.0.cancel();
    }
}
/// The task owns a scratch-home reference through reaping and credential cleanup.
pub async fn probe(
    pin: &Pin,
    args: &[&str],
    ws: &std::sync::Arc<Workspace>,
    settings: &CliSettings,
    cancel: &CancellationToken,
    budget: Duration,
) -> Result<Output, workspace::Error> {
    let integrity = detect::Integrity::check(ws.kind, pin)
        .await
        .ok_or_else(|| {
            workspace::Error::new(CliOutcome::Unconfirmed, "CLI pin changed; confirm again")
        })?;
    probe_checked(pin, args, ws, settings, cancel, budget, integrity).await
}
pub(crate) async fn probe_checked(
    pin: &Pin,
    args: &[&str],
    ws: &std::sync::Arc<Workspace>,
    settings: &CliSettings,
    cancel: &CancellationToken,
    budget: Duration,
    integrity: detect::Integrity,
) -> Result<Output, workspace::Error> {
    let stop = cancel.child_token();
    let _wait = ProbeWait(stop.clone());
    let pin = pin.clone();
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let ws = ws.clone();
    let settings = settings.clone();
    tokio::spawn(async move {
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        supervise(
            &pin, &refs, &ws, &settings, &stop, budget, &integrity, None, None,
        )
        .await
    })
    .await
    .map_err(|_| workspace::Error::new(CliOutcome::LocalFailure, "CLI probe supervisor failed"))?
}
/// Prover-only entry: command construction stays in the shared prover, and
/// admission cannot expose arbitrary arguments through configuration.
#[allow(clippy::too_many_arguments)]
pub(super) async fn proof(
    pin: &Pin,
    command: super::prove::Command,
    ws: &std::sync::Arc<Workspace>,
    settings: &CliSettings,
    cancel: &CancellationToken,
    input: Option<String>,
    integrity: detect::Integrity,
    counter_data: Option<std::path::PathBuf>,
) -> Result<Output, workspace::Error> {
    let stop = cancel.child_token();
    let _wait = ProbeWait(stop.clone());
    let pin = pin.clone();
    let ws = ws.clone();
    let settings = settings.clone();
    tokio::spawn(async move {
        let counter = counter_data.as_deref().map(super::calls::CallCounter::open);
        let args = command.args(ws.kind, &ws)?;
        if ws.kind == super::CliKind::Muse
            && let Some(text) = &input
        {
            ws.write_prompt(text)?;
        }
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        supervise(
            &pin,
            &refs,
            &ws,
            &settings,
            &stop,
            Duration::from_secs(60),
            &integrity,
            input.as_deref(),
            counter.as_ref(),
        )
        .await
    })
    .await
    .map_err(|_| workspace::Error::new(CliOutcome::LocalFailure, "CLI proof supervisor failed"))?
}
#[allow(clippy::too_many_arguments)]
async fn supervise(
    pin: &Pin,
    args: &[&str],
    ws: &Workspace,
    settings: &CliSettings,
    cancel: &CancellationToken,
    budget: Duration,
    integrity: &detect::Integrity,
    input: Option<&str>,
    counter: Option<&super::calls::CallCounter>,
) -> Result<Output, workspace::Error> {
    if budget.is_zero() {
        return Err(workspace::Error::new(
            CliOutcome::Timeout,
            "CLI probe timed out",
        ));
    }
    if settings.off {
        return Err(workspace::Error::new(
            CliOutcome::NotAdmitted,
            "CLI seats are off",
        ));
    }
    ws.recheck()?;
    if !integrity.unchanged_async().await {
        return Err(workspace::Error::new(
            CliOutcome::Unconfirmed,
            "CLI pin changed; confirm again",
        ));
    }
    if cancel.is_cancelled() {
        return Err(workspace::Error::new(
            CliOutcome::Cancelled,
            "CLI probe cancelled",
        ));
    }
    // Restrict the substrate to quota-free probes. No prompt/run/exec arguments.
    let status = ws.kind.status_args();
    if input.is_none()
        && args != ["--version"]
        && args != ["--help"]
        && (status.is_empty() || args != status)
        && !super::prove::inspection_args(ws.kind, args)
    {
        return Err(workspace::Error::new(
            CliOutcome::Safety,
            "Only quota-free CLI probes are available",
        ));
    }
    let mut cmd = if let Some(interp) = &pin.interp {
        let mut c = Command::new(interp);
        c.arg(&pin.bin);
        c
    } else {
        Command::new(&pin.bin)
    };
    let cwd = if input.is_some() {
        ws.work_dir()?
    } else {
        ws.dir.clone()
    };
    cmd.args(args)
        .env_clear()
        .envs(workspace::child_env(ws, Some(pin), &ws.admitted_env))
        .current_dir(cwd)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(unix)]
    cmd.process_group(0);
    #[cfg(not(unix))]
    return Err(workspace::Error::new(
        CliOutcome::NotAdmitted,
        "CLI seats are not available on this system",
    ));
    if let Some(counter) = counter {
        counter
            .count_spawn(settings.daily_max_calls, cancel)
            .await
            .map_err(super::prove::spawn_error)?;
    }
    let mut child = cmd.spawn().map_err(|e| {
        workspace::Error::new(
            CliOutcome::LocalFailure,
            format!("Could not start CLI {}: {e}", pin.bin.display()),
        )
    })?;
    let pid = child.id().ok_or_else(|| {
        workspace::Error::new(CliOutcome::LocalFailure, "CLI probe has no process id")
    })?;
    let stdin = child.stdin.take();
    let stdout = child.stdout.take().ok_or_else(|| {
        workspace::Error::new(CliOutcome::LocalFailure, "CLI probe output unavailable")
    })?;
    let stderr = child.stderr.take().ok_or_else(|| {
        workspace::Error::new(
            CliOutcome::LocalFailure,
            "CLI probe error output unavailable",
        )
    })?;
    let mut group = Group {
        child,
        pid,
        armed: true,
    };
    let work = async {
        let mut out = Vec::new();
        let mut err = Vec::new();
        {
            let streams = async {
                tokio::try_join!(
                    drain(stdout, &mut out, 32 * 1024 * 1024),
                    drain(stderr, &mut err, 64 * 1024),
                    async {
                        if let Some(mut stdin) = stdin {
                            stdin
                                .write_all(input.unwrap_or_default().as_bytes())
                                .await?;
                            stdin.shutdown().await?;
                        }
                        Ok::<_, std::io::Error>(())
                    }
                )
            };
            tokio::pin!(streams);
            tokio::select! {
                r = &mut streams => { r?; leader_exited(group.pid).await?; }
                r = leader_exited(group.pid) => {
                    r?;
                    // A background helper may retain the pipes after its leader exits.
                    if let Ok(r) = tokio::time::timeout(Duration::from_millis(100), &mut streams).await { r?; }
                }
            }
        }
        Ok::<_, std::io::Error>((out, err))
    };
    let result = tokio::select! {
        _ = cancel.cancelled() => Err(workspace::Error::new(CliOutcome::Cancelled, "CLI probe cancelled")),
        r = tokio::time::timeout(budget, work) => match r {
            Ok(Ok(output)) => Ok(output),
            Ok(Err(e)) if e.kind() == std::io::ErrorKind::InvalidData => Err(workspace::Error::new(CliOutcome::Protocol, "CLI probe output exceeded its cap")),
            Ok(Err(e)) => Err(workspace::Error::new(CliOutcome::LocalFailure, format!("Could not read or wait for CLI process: {e}"))),
            Err(_) => Err(workspace::Error::new(CliOutcome::Timeout, "CLI probe timed out")),
        }
    };
    let cleanup = cleanup_group(&mut group, integrity, signal_group).await;
    let (stdout, stderr) = workspace::combine_finish(result, cleanup)?;
    // Successful cleanup reaped the leader; Tokio retains that status.
    let status = group.child.wait().await.map_err(|e| {
        workspace::Error::new(
            CliOutcome::LocalFailure,
            format!("Could not reap CLI process: {e}"),
        )
    })?;
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}

async fn cleanup_group(
    group: &mut Group,
    integrity: &detect::Integrity,
    mut signal: impl FnMut(u32, rustix::process::Signal) -> Result<(), workspace::Error>,
) -> Result<(), workspace::Error> {
    let mut cleanup = signal(group.pid, rustix::process::Signal::TERM);
    // Every stage runs even if signalling failed. The armed drop guard remains a final backstop.
    let _ = tokio::time::timeout(Duration::from_secs(2), leader_exited(group.pid)).await;
    // Give remaining helpers a bounded TERM grace even when the leader exited.
    tokio::time::sleep(Duration::from_millis(100)).await;
    let kill = signal(group.pid, rustix::process::Signal::KILL);
    let killed = kill.is_ok();
    cleanup = workspace::combine_finish(cleanup, kill);
    let reap = match tokio::time::timeout(Duration::from_secs(2), group.child.wait()).await {
        Ok(Ok(_)) => {
            group.armed = !killed;
            Ok(())
        }
        Ok(Err(e)) => Err(workspace::Error::new(
            CliOutcome::LocalFailure,
            format!("Could not reap CLI process: {e}"),
        )),
        Err(_) => Err(workspace::Error::new(
            CliOutcome::LocalFailure,
            "CLI process could not be reaped after KILL",
        )),
    };
    cleanup = workspace::combine_finish(cleanup, reap);
    let checked = if integrity.unchanged_async().await {
        Ok(())
    } else {
        Err(workspace::Error::new(
            CliOutcome::Unconfirmed,
            "CLI changed during the probe; confirm again",
        ))
    };
    workspace::combine_finish(cleanup, checked)
}

/// Observe exit without releasing the leader PID/process-group identity.
async fn leader_exited(pid: u32) -> std::io::Result<()> {
    loop {
        if leader_has_exited(pid)? {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn leader_has_exited(pid: u32) -> std::io::Result<bool> {
    use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};
    let pid =
        Pid::from_raw(pid as i32).ok_or_else(|| std::io::Error::other("invalid leader PID"))?;
    Ok(waitid(
        WaitId::Pid(pid),
        WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT,
    )?
    .is_some())
}

fn signal_group(pid: u32, signal: rustix::process::Signal) -> Result<(), workspace::Error> {
    let pid = rustix::process::Pid::from_raw(pid as i32).ok_or_else(|| {
        workspace::Error::new(CliOutcome::LocalFailure, "Invalid CLI process group")
    })?;
    let result = rustix::process::kill_process_group(pid, signal);
    // XNU returns EPERM for an all-zombie group. Keep the leader waitable
    // through both signals, and accept EPERM only with positive exit evidence.
    let exited = result == Err(rustix::io::Errno::PERM)
        && leader_has_exited(pid.as_raw_nonzero().get() as u32).unwrap_or(false);
    signal_result(result, exited)
}

fn signal_result(
    result: Result<(), rustix::io::Errno>,
    leader_exited: bool,
) -> Result<(), workspace::Error> {
    match result {
        Ok(()) | Err(rustix::io::Errno::SRCH) => Ok(()),
        Err(rustix::io::Errno::PERM) if leader_exited => Ok(()),
        Err(e) => Err(workspace::Error::new(
            CliOutcome::LocalFailure,
            format!("Could not signal CLI process group: {e}"),
        )),
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt, path::Path};
    fn pin(bin: &Path) -> Pin {
        Pin {
            bin: fs::canonicalize(bin).unwrap(),
            sha256: detect::hash(&fs::canonicalize(bin).unwrap()).unwrap(),
            version: "1".into(),
            runtime_sha256: None,
            interp: None,
            interp_sha256: None,
        }
    }
    #[test]
    fn group_eperm_requires_positive_leader_exit_evidence() {
        use rustix::io::Errno;
        assert!(signal_result(Err(Errno::PERM), true).is_ok());
        let error = signal_result(Err(Errno::PERM), false).unwrap_err();
        assert_eq!(error.outcome, CliOutcome::LocalFailure);
        assert!(error.message.contains("Could not signal CLI process group"));
        for exited in [false, true] {
            assert!(signal_result(Err(Errno::SRCH), exited).is_ok());
            assert!(signal_result(Err(Errno::INVAL), exited).is_err());
        }
    }
    #[tokio::test]
    async fn term_failure_still_kills_reaps_and_rechecks_integrity() {
        for rewrite in [false, true] {
            let t = workspace::test_dir();
            let bin = t.path().join("pinned");
            fs::write(&bin, "original").unwrap();
            let integrity = detect::Integrity::check(super::super::CliKind::Codex, &pin(&bin))
                .await
                .unwrap();
            let mut command = Command::new("/bin/sh");
            command
                .args(["-c", "exec sleep 60"])
                .process_group(0)
                .kill_on_drop(true);
            let child = command.spawn().unwrap();
            let pid = child.id().unwrap();
            let mut group = Group {
                child,
                pid,
                armed: true,
            };
            let mut signals = Vec::new();
            let err = cleanup_group(&mut group, &integrity, |pid, sig| {
                signals.push(sig);
                if sig == rustix::process::Signal::TERM {
                    if rewrite {
                        fs::write(&bin, "changed").unwrap();
                    }
                    Err(workspace::Error::new(
                        CliOutcome::LocalFailure,
                        "injected TERM failure",
                    ))
                } else {
                    signal_group(pid, sig)
                }
            })
            .await
            .unwrap_err();
            assert_eq!(
                signals,
                [rustix::process::Signal::TERM, rustix::process::Signal::KILL]
            );
            assert!(!group.armed, "leader was reaped");
            assert!(group.child.try_wait().unwrap().is_some());
            assert!(err.message.contains("injected TERM failure"));
            assert_eq!(
                err.outcome,
                if rewrite {
                    CliOutcome::Unconfirmed
                } else {
                    CliOutcome::LocalFailure
                }
            );
            assert!(!super::super::health::retryable(&err.outcome));
        }
    }
    #[tokio::test]
    async fn exited_leader_remains_waitable_until_term_grace_kill_then_reap() {
        use rustix::process::{Pid, Signal, WaitId, WaitIdOptions, waitid};
        let t = workspace::test_dir();
        let bin = t.path().join("pin");
        fs::write(&bin, "native").unwrap();
        let integrity = detect::Integrity::check(super::super::CliKind::Codex, &pin(&bin))
            .await
            .unwrap();
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", "exit 7"])
            .process_group(0)
            .kill_on_drop(true);
        let child = cmd.spawn().unwrap();
        let pid = child.id().unwrap();
        let mut group = Group {
            child,
            pid,
            armed: true,
        };
        leader_exited(pid).await.unwrap();
        let mut seen = Vec::new();
        let started = std::time::Instant::now();
        cleanup_group(&mut group, &integrity, |pid, signal| {
            let status = waitid(
                WaitId::Pid(Pid::from_raw(pid as i32).unwrap()),
                WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT,
            )
            .unwrap();
            assert!(
                status.is_some(),
                "leader must remain waitable at {signal:?}"
            );
            seen.push(signal);
            if signal == Signal::KILL {
                assert!(started.elapsed() >= Duration::from_millis(100));
            }
            signal_group(pid, signal)
        })
        .await
        .unwrap();
        assert_eq!(seen, [Signal::TERM, Signal::KILL]);
        assert_eq!(group.child.wait().await.unwrap().code(), Some(7));
        assert!(!group.armed);
    }
    #[tokio::test]
    async fn spawn_failure_is_local_and_names_the_program() {
        let t = workspace::test_dir();
        let bin = t.path().join("not-executable");
        fs::write(&bin, "native fixture").unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o600)).unwrap();
        let ws = std::sync::Arc::new(
            Workspace::scratch(
                super::super::CliKind::Codex,
                "spawn",
                &t.path().join("root"),
                &t.path().join("home"),
                false,
            )
            .unwrap(),
        );
        let err = probe(
            &pin(&bin),
            &["--version"],
            &ws,
            &CliSettings::default(),
            &CancellationToken::new(),
            Duration::from_secs(1),
        )
        .await
        .unwrap_err();
        assert_eq!(err.outcome, CliOutcome::LocalFailure);
        assert!(!super::super::health::retryable(&err.outcome));
        assert!(err.message.contains("Could not start CLI"));
        assert!(err.message.contains("not-executable"));
        assert!(!err.message.contains("workspace"));
    }
    #[tokio::test]
    async fn disallowed_probe_argv_spawns_nothing() {
        let t = crate::cli_seats::workspace::test_dir();
        let marker = t.path().join("ran");
        let script = t.path().join("fake");
        fs::write(
            &script,
            format!("#!/bin/sh\ntouch '{}'\n", marker.display()),
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
        let mut p = pin(&script);
        p.interp = Some(fs::canonicalize("/bin/sh").unwrap());
        p.interp_sha256 = detect::hash(p.interp.as_ref().unwrap());
        let ws = std::sync::Arc::new(
            Workspace::scratch(
                super::super::CliKind::Codex,
                "argv",
                &t.path().join("root"),
                &t.path().join("home"),
                false,
            )
            .unwrap(),
        );
        for args in [&["exec", "-"][..], &["-p", "x"], &["run"]] {
            let err = probe(
                &p,
                args,
                &ws,
                &CliSettings::default(),
                &CancellationToken::new(),
                Duration::from_secs(1),
            )
            .await
            .unwrap_err();
            assert_eq!(err.outcome, CliOutcome::Safety);
            assert!(!marker.exists());
        }
    }
    #[tokio::test]
    async fn term_ignoring_leader_is_killed_and_reaped() {
        let t = crate::cli_seats::workspace::test_dir();
        let script = t.path().join("fake");
        fs::write(
            &script,
            "#!/bin/sh\ntrap '' TERM\nwhile :; do sleep 1; done\n",
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
        let mut p = pin(&script);
        p.interp = Some(fs::canonicalize("/bin/sh").unwrap());
        p.interp_sha256 = detect::hash(p.interp.as_ref().unwrap());
        let ws = std::sync::Arc::new(
            Workspace::scratch(
                super::super::CliKind::Codex,
                "term",
                &t.path().join("root"),
                &t.path().join("home"),
                false,
            )
            .unwrap(),
        );
        let start = std::time::Instant::now();
        let err = probe(
            &p,
            &["--version"],
            &ws,
            &CliSettings::default(),
            &CancellationToken::new(),
            Duration::from_millis(100),
        )
        .await
        .unwrap_err();
        assert_eq!(err.outcome, CliOutcome::Timeout);
        assert!(start.elapsed() >= Duration::from_secs(2));
        assert!(start.elapsed() < Duration::from_secs(5));
        Workspace::finish_shared(ws).unwrap();
    }
    #[tokio::test]
    async fn echo_spawns_in_own_group_and_reads_output() {
        let t = crate::cli_seats::workspace::test_dir();
        let w = Workspace::scratch(
            super::super::CliKind::Codex,
            "echo",
            &t.path().join("root"),
            &t.path().join("home"),
            false,
        )
        .unwrap();
        let w = std::sync::Arc::new(w);
        let p = pin(Path::new("/bin/echo"));
        let o = probe(
            &p,
            &["--version"],
            &w,
            &CliSettings::default(),
            &CancellationToken::new(),
            Duration::from_secs(1),
        )
        .await
        .unwrap();
        assert!(o.status.success());
        assert!(!o.stdout.is_empty());
        let script = t.path().join("group");
        fs::write(&script, "#!/bin/sh\nps -o pid=,pgid= -p $$\n").unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
        let mut p = pin(&script);
        p.interp = Some(fs::canonicalize("/bin/sh").unwrap());
        p.interp_sha256 = detect::hash(p.interp.as_ref().unwrap());
        let o = probe(
            &p,
            &["--version"],
            &w,
            &CliSettings::default(),
            &CancellationToken::new(),
            Duration::from_secs(1),
        )
        .await
        .unwrap();
        let s = String::from_utf8(o.stdout).unwrap();
        let v: Vec<_> = s.split_whitespace().collect();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0], v[1], "child leads its own group");
    }
    #[tokio::test]
    async fn direct_spawn_ignores_runtime_path_and_strips_injection() {
        if std::env::var_os("SQUAD_TEST_INJECTED").is_none() {
            let out = tokio::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "cli_seats::run::tests::direct_spawn_ignores_runtime_path_and_strips_injection",
                    "--nocapture",
                ])
                .env_clear()
                .env("SQUAD_TEST_INJECTED", "1")
                .env("NODE_OPTIONS", "inherited-canary")
                .env("LD_PRELOAD", "")
                .env("OPENROUTER_API_KEY", "synthetic-parent-key")
                .env("PATH", "/usr/bin:/bin")
                .output()
                .await
                .unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stdout)
            );
            return;
        }
        let t = crate::cli_seats::workspace::test_dir();
        let w = Workspace::scratch(
            super::super::CliKind::Codex,
            "env",
            &t.path().join("root"),
            &t.path().join("home"),
            false,
        )
        .unwrap();
        let w = std::sync::Arc::new(w);
        let script = t.path().join("env-cli");
        fs::write(&script,"#!/usr/bin/env node\nprintf '%s\\n' \"${NODE_OPTIONS-unset}:${LD_PRELOAD-unset}:${OPENROUTER_API_KEY-unset}:$PATH\"\n").unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
        let mut p = pin(&script);
        p.interp = Some(fs::canonicalize("/bin/sh").unwrap());
        p.interp_sha256 = detect::hash(p.interp.as_ref().unwrap());
        let o = probe(
            &p,
            &["--version"],
            &w,
            &CliSettings::default(),
            &CancellationToken::new(),
            Duration::from_secs(1),
        )
        .await
        .unwrap();
        let out = String::from_utf8(o.stdout).unwrap();
        assert!(out.starts_with("unset:unset:unset:"));
        assert!(out.ends_with("/usr/bin:/bin\n"));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod cleanup_tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt, sync::Arc};
    fn running(pid: u32) -> bool {
        fs::read_to_string(format!("/proc/{pid}/stat"))
            .ok()
            .and_then(|s| {
                s.rsplit_once(") ")
                    .map(|(_, state)| !state.starts_with('Z'))
            })
            .unwrap_or(false)
    }
    async fn wait_pid(p: &std::path::Path) -> u32 {
        tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                // Shell redirection creates the file before echo writes the PID.
                if let Some(pid) = fs::read_to_string(p)
                    .ok()
                    .and_then(|text| text.trim().parse::<u32>().ok())
                    .filter(|pid| *pid > 0)
                {
                    return pid;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("CLI helper must publish a valid PID")
    }
    #[tokio::test]
    async fn exit_timeout_cancel_and_drop_kill_grandchildren() {
        for path in ["exit", "timeout", "cancel", "drop"] {
            let t = crate::cli_seats::workspace::test_dir();
            let child_pid = t.path().join("pid");
            let script = t.path().join("fake-cli");
            let tail = if path == "exit" { "exit 0" } else { "wait" };
            fs::write(
                &script,
                format!(
                    "#!/bin/sh\nsh -c 'trap \"\" TERM; exec sleep 60' &\necho $! > '{}'\n{tail}\n",
                    child_pid.display()
                ),
            )
            .unwrap();
            fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
            let interp = fs::canonicalize("/bin/sh").unwrap();
            let pin = Pin {
                sha256: detect::hash(&script).unwrap(),
                bin: script,
                version: "1".into(),
                runtime_sha256: None,
                interp_sha256: detect::hash(&interp),
                interp: Some(interp),
            };
            let w = Arc::new(
                Workspace::scratch(
                    super::super::CliKind::Codex,
                    "cleanup",
                    &t.path().join("root"),
                    &t.path().join("home"),
                    false,
                )
                .unwrap(),
            );
            let scratch = w.dir.clone();
            let cancel = CancellationToken::new();
            let c = cancel.clone();
            let wc = w.clone();
            let task = tokio::spawn(async move {
                probe(
                    &pin,
                    &["--version"],
                    &wc,
                    &CliSettings::default(),
                    &c,
                    if path == "timeout" {
                        Duration::from_millis(80)
                    } else {
                        Duration::from_secs(2)
                    },
                )
                .await
            });
            let started = std::time::Instant::now();
            let pid = wait_pid(&child_pid).await;
            if path == "cancel" {
                cancel.cancel();
            }
            if path == "drop" {
                task.abort();
            }
            let out = task.await;
            match path {
                "exit" => {
                    assert!(out.unwrap().unwrap().status.success());
                    assert!(started.elapsed() < Duration::from_secs(1));
                }
                "timeout" => assert_eq!(out.unwrap().unwrap_err().outcome, CliOutcome::Timeout),
                "cancel" => assert_eq!(out.unwrap().unwrap_err().outcome, CliOutcome::Cancelled),
                "drop" => assert!(out.unwrap_err().is_cancelled()),
                _ => unreachable!(),
            }
            drop(w);
            tokio::time::timeout(Duration::from_secs(2), async {
                while running(pid) || scratch.exists() {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            })
            .await
            .unwrap();
            assert!(!running(pid));
            assert!(!scratch.exists());
        }
    }
}
