//! Storage cleanup must not delay terminal restoration on forced startup exit.
#![cfg(unix)]

#[test]
fn startup_signal_restores_before_blocked_storage_cleanup() {
    const CHILD: &str = "SQUAD_BLOCKED_STARTUP_CLEANUP_CHILD";
    if std::env::var_os(CHILD).is_some() {
        use std::io::Write;
        squad_tui::terminal::set_startup_exit_cleanup(Some(Box::new(|| {
            println!("CLEANUP_BLOCKED");
            std::io::stdout().flush().unwrap();
            loop {
                std::thread::park();
            }
        })));
        let _guard = squad_tui::terminal::TerminalGuard::enter_startup().unwrap();
        println!("STARTUP_READY");
        std::io::stdout().flush().unwrap();
        loop {
            std::thread::park();
        }
    }
    let output = std::process::Command::new("python3")
        .arg("-c")
        .arg(r#"
import os, pty, select, signal, subprocess, sys, termios, time
master, slave = pty.openpty()
env = dict(os.environ, TERM='xterm-256color', SQUAD_BLOCKED_STARTUP_CLEANUP_CHILD='1')
child = subprocess.Popen([sys.argv[1], '--exact', 'startup_signal_restores_before_blocked_storage_cleanup', '--nocapture'], stdin=slave, stdout=slave, stderr=slave, env=env, start_new_session=True)
raw = bytearray()
def until(condition):
    deadline = time.monotonic() + 5
    while not condition():
        assert time.monotonic() < deadline, repr(raw)
        if select.select([master], [], [], .02)[0]:
            raw.extend(os.read(master, 8192))
try:
    until(lambda: b'STARTUP_READY' in raw)
    child.send_signal(signal.SIGTERM)
    until(lambda: child.poll() is not None)
    while select.select([master], [], [], 0)[0]:
        raw.extend(os.read(master, 8192))
    assert child.returncode == 143, (child.returncode, raw)
    assert b'CLEANUP_BLOCKED' in raw, repr(raw)
    assert b'\x1b[?1049l' in raw and b'\x1b[?25h' in raw, repr(raw)
    assert raw.index(b'\x1b[?1049l') < raw.index(b'CLEANUP_BLOCKED'), repr(raw)
    flags = termios.tcgetattr(master)[3]
    assert flags & termios.ICANON and flags & termios.ECHO, repr(raw)
finally:
    if child.poll() is None:
        child.kill()
    child.wait(timeout=5)
    os.close(master)
    os.close(slave)
"#)
        .arg(std::env::current_exe().unwrap())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
