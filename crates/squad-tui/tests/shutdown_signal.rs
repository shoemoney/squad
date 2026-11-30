//! A stalled RoomPort must not take away the operating system's exit path.
#![cfg(unix)]
#[allow(dead_code)]
#[path = "../../squad-agents/tests/support/pty_deadline.rs"]
mod pty_deadline;

#[test]
fn term_during_blocked_shutdown_restores_and_exits() {
    if pty_deadline::run_test("term_during_blocked_shutdown_restores_and_exits") {
        return;
    }
    for (send_term, asynchronous) in [(true, false), (false, false), (false, true)] {
        let output = std::process::Command::new("python3").arg("-c").arg(r#"
import os, pty, select, signal, subprocess, sys, termios, time
master, slave = pty.openpty()
env = dict(os.environ, TERM='xterm-256color')
child = subprocess.Popen([sys.argv[1], '--ignored', '--exact', 'blocked_shutdown_child', '--nocapture'], stdin=slave, stdout=slave, stderr=slave, env=env, start_new_session=True)
raw = bytearray()
def read_until(condition, seconds=5):
    deadline = time.monotonic() + seconds
    while not condition():
        assert time.monotonic() < deadline, repr(raw)
        if select.select([master], [], [], .02)[0]:
            raw.extend(os.read(master, 8192))
try:
    read_until(lambda: b'SHUTDOWN_BLOCKED' in raw, 30)
    if os.environ["SQUAD_SEND_TERM"] == "true":
        child.send_signal(signal.SIGTERM)
    read_until(lambda: child.poll() is not None)
    expected = 143 if os.environ["SQUAD_SEND_TERM"] == "true" else 0
    assert child.returncode == expected, (child.returncode, raw)
    # Drain any restoration bytes that raced the final status poll.
    while select.select([master], [], [], 0)[0]:
        raw.extend(os.read(master,8192))
    assert b'\x1b[?1049l' in raw and b'\x1b[?25h' in raw, repr(raw)
    if os.environ["SQUAD_SEND_TERM"] != "true" and os.environ["SQUAD_ASYNC_SHUTDOWN"] != "true":
        assert b'Resume with:' in raw, repr(raw)
    flags = termios.tcgetattr(slave)[3]
    assert flags & termios.ICANON and flags & termios.ECHO
finally:
    if child.poll() is None:
        child.kill()
    child.wait(timeout=5)
    os.close(master)
    os.close(slave)
"#).env("SQUAD_SEND_TERM", send_term.to_string()).env("SQUAD_ASYNC_SHUTDOWN", asynchronous.to_string()).arg(std::env::current_exe().unwrap()).output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[tokio::test]
#[ignore = "PTY child for term_during_blocked_shutdown_restores_and_exits"]
async fn blocked_shutdown_child() {
    use squad_protocol::*;
    use squad_tui::session::*;
    struct Blocked(FakeRoom);
    impl RoomPort for Blocked {
        fn submit(&self, r: Request) -> RoomFuture<'_, RequestResult> {
            self.0.submit(r)
        }
        fn subscribe(&self, c: Option<Cursor>) -> Result<RoomFeed, RoomError> {
            self.0.subscribe(c)
        }
        fn page_events(
            &self,
            c: Option<Cursor>,
            n: usize,
        ) -> RoomFuture<'_, Result<Vec<CommittedEnvelope>, RoomError>> {
            self.0.page_events(c, n)
        }
        fn state(&self) -> RoomFuture<'_, RoomSnapshot> {
            self.0.state()
        }
        fn export(
            &self,
            s: ExportScope,
            c: Option<ContestId>,
        ) -> RoomFuture<'_, Result<String, RoomError>> {
            self.0.export(s, c)
        }
        fn shutdown(&self) -> RoomFuture<'_, Result<(), RoomError>> {
            Box::pin(async {
                use std::io::Write;
                println!("SHUTDOWN_BLOCKED");
                std::io::stdout().flush().unwrap();
                if std::env::var("SQUAD_ASYNC_SHUTDOWN").as_deref() == Ok("true") {
                    std::future::pending::<()>().await;
                }
                // Block the executor itself, so an async timeout cannot save it.
                loop {
                    std::thread::park();
                }
            })
        }
    }
    let _guard = squad_tui::terminal::TerminalGuard::enter_startup().unwrap();
    let mut app = squad_tui::app::App::new(
        squad_tui::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap(),
    );
    if std::env::var("SQUAD_ASYNC_SHUTDOWN").as_deref() == Ok("true") {
        app.handle(
            crossterm::event::Event::Paste("/models".into()),
            std::time::Duration::ZERO,
        );
        app.submit();
        assert!(app.picker_requested && app.quit);
    } else {
        app.quit = true;
    }
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::CrosstermBackend::new(std::io::stdout())).unwrap();
    let (_sender, mut input) = tokio::sync::mpsc::channel(1);
    squad_tui::event_loop::run(
        &mut app,
        std::sync::Arc::new(Blocked(FakeRoom::new())),
        &mut terminal,
        &mut input,
    )
    .await
    .unwrap();
    if std::env::var("SQUAD_ASYNC_SHUTDOWN").as_deref() == Ok("true") {
        assert!(app.picker_requested);
    }
}
