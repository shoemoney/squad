//! Quota-free subprocess supervisor. No model dispatch exists in Phase 1.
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
    io::AsyncReadExt,
    process::{Child, Command},
};
use tokio_util::sync::CancellationToken;
struct Group {
    child: Child,
    pid: u32,
    kill: &'static str,
    armed: bool,
}
impl Drop for Group {
    fn drop(&mut self) {
        // Also covers a caller dropping the probe future.
        if !self.armed {
            return;
        }
        let _ = std::process::Command::new(self.kill)
            .args(["-KILL", "--", &format!("-{}", self.pid)])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}
async fn drain<R: tokio::io::AsyncRead + Unpin>(mut r: R, cap: usize) -> std::io::Result<Vec<u8>> {
    let mut data = Vec::new();
    let mut block = [0; 8192];
    loop {
        let n = r.read(&mut block).await?;
        if n == 0 {
            return Ok(data);
        }
        if data.len() + n > cap {
            return Err(std::io::Error::other("CLI probe output cap exceeded"));
        }
        data.extend_from_slice(&block[..n]);
    }
}
pub async fn probe(
    pin: &Pin,
    args: &[&str],
    ws: &Workspace,
    settings: &CliSettings,
    cancel: &CancellationToken,
    budget: Duration,
) -> Result<Output, workspace::Error> {
    if settings.off {
        return Err(workspace::Error::new(
            CliOutcome::NotAdmitted,
            "CLI seats are off",
        ));
    }
    ws.recheck()?;
    if !detect::pin_matches(pin) {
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
    if args != ["--version"] && args != ["--help"] && (status.is_empty() || args != status) {
        return Err(workspace::Error::new(
            CliOutcome::Safety,
            "Only quota-free CLI probes are available",
        ));
    }
    let kill = ["/bin/kill", "/usr/bin/kill"]
        .into_iter()
        .find(|p| std::path::Path::new(p).is_file())
        .ok_or_else(|| {
            workspace::Error::new(
                CliOutcome::NotAdmitted,
                "CLI seats are not available on this system",
            )
        })?;
    let mut cmd = if let Some(interp) = &pin.interp {
        let mut c = Command::new(interp);
        c.arg(&pin.bin);
        c
    } else {
        Command::new(&pin.bin)
    };
    cmd.args(args)
        .env_clear()
        .envs(workspace::child_env(ws, Some(pin)))
        .current_dir(&ws.dir)
        .stdin(Stdio::null())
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
    let mut child = cmd.spawn().map_err(workspace::Error::io)?;
    let pid = child.id().ok_or_else(|| {
        workspace::Error::new(CliOutcome::Failed(-1), "CLI probe has no process id")
    })?;
    let stdout = child.stdout.take().ok_or_else(|| {
        workspace::Error::new(CliOutcome::Failed(-1), "CLI probe output unavailable")
    })?;
    let stderr = child.stderr.take().ok_or_else(|| {
        workspace::Error::new(CliOutcome::Failed(-1), "CLI probe error output unavailable")
    })?;
    let mut group = Group {
        child,
        pid,
        kill,
        armed: true,
    };
    let work = async {
        let (status, out, err) = tokio::try_join!(
            group.child.wait(),
            drain(stdout, 32 * 1024 * 1024),
            drain(stderr, 64 * 1024)
        )?;
        Ok::<_, std::io::Error>(Output {
            status,
            stdout: out,
            stderr: err,
        })
    };
    let result = tokio::select! {_ = cancel.cancelled()=>Err(workspace::Error::new(CliOutcome::Cancelled,"CLI probe cancelled")),r=tokio::time::timeout(budget,work)=> match r{Ok(Ok(o))=>Ok(o),Ok(Err(_))=>Err(workspace::Error::new(CliOutcome::Protocol,"CLI probe output failed or exceeded its cap")),Err(_)=>Err(workspace::Error::new(CliOutcome::Timeout,"CLI probe timed out"))}};
    let target = format!("-{pid}");
    let _ = Command::new(kill)
        .args(["-TERM", "--", &target])
        .output()
        .await;
    let _ = tokio::time::timeout(Duration::from_millis(150), group.child.wait()).await;
    let _ = Command::new(kill)
        .args(["-KILL", "--", &target])
        .output()
        .await;
    let _ = group.child.wait().await;
    group.armed = false;
    if !detect::pin_matches(pin) {
        return Err(workspace::Error::new(
            CliOutcome::Unconfirmed,
            "CLI changed during the probe; confirm again",
        ));
    }
    result
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt, path::Path};
    fn pin(bin: &Path) -> Pin {
        Pin {
            bin: bin.into(),
            sha256: detect::hash(bin).unwrap(),
            version: "1".into(),
            runtime_sha256: None,
            interp: None,
            interp_sha256: None,
        }
    }
    #[tokio::test]
    async fn echo_spawns_in_own_group_and_reads_output() {
        let t = tempfile::tempdir().unwrap();
        let w = Workspace::scratch(
            super::super::CliKind::Codex,
            "echo",
            &t.path().join("root"),
            &t.path().join("home"),
            false,
        )
        .unwrap();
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
        let t = tempfile::tempdir().unwrap();
        let w = Workspace::scratch(
            super::super::CliKind::Codex,
            "env",
            &t.path().join("root"),
            &t.path().join("home"),
            false,
        )
        .unwrap();
        let script = t.path().join("env-cli");
        fs::write(&script,"#!/usr/bin/env node\nprintf '%s\\n' \"${NODE_OPTIONS-unset}:${LD_PRELOAD-unset}:$PATH\"\n").unwrap();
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
        assert!(out.starts_with("unset:unset:"));
        assert!(out.ends_with("/usr/bin:/bin\n"));
    }
}
