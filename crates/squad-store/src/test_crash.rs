#![allow(clippy::unwrap_used, clippy::panic)]
/// Process-death probes, compiled only for explicitly enabled regression tests.
pub fn checkpoint(label: &str) {
    use std::io::Write;
    let Some(path) = std::env::var_os("SQUAD_CRASH_TRACE") else {
        return;
    };
    static STEP: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let step = STEP.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
    let mut trace = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    writeln!(trace, "{step} {label}").unwrap();
    trace.sync_all().unwrap();
    if std::env::var("SQUAD_CRASH_AT")
        .ok()
        .and_then(|v| v.parse().ok())
        == Some(step)
    {
        std::process::Command::new("/bin/kill")
            .args(["-KILL", &std::process::id().to_string()])
            .status()
            .unwrap();
        panic!("SIGKILL did not terminate child");
    }
}
