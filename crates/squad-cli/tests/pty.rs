#![allow(clippy::duplicate_mod)] // The offline and streamed fixtures share wire helpers.
//! Real-binary tests inside a pseudo-terminal: startup, a streamed round trip,
//! terminal restoration, hangup mid-stream and degraded terminals. Every wait is
//! a deadline on rendered screen content, never a fixed sleep.
#![cfg(unix)]
#![allow(dead_code)]
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
#[path = "../../squad-agents/tests/support/pty_deadline.rs"]
mod pty_deadline;
use fake_openrouter::{FakeOpenRouter, MODEL};
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::{
    io::{Read, Write},
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const WAIT: Duration = Duration::from_secs(30);
const POLL: Duration = Duration::from_millis(15);

fn wizard_config_path(home: &Path) -> std::path::PathBuf {
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/squad/.env")
    } else {
        home.join(".config/squad/.env")
    }
}

struct Pty {
    root: std::path::PathBuf,
    child: Box<dyn Child + Send + Sync>,
    master: Option<Box<dyn MasterPty + Send>>,
    writer: Option<Arc<Mutex<Box<dyn Write + Send>>>>,
    reader_stop: Arc<std::sync::atomic::AtomicBool>,
    reader: Option<std::thread::JoinHandle<()>>,
    screen: Arc<Mutex<vt100::Parser>>,
    raw: Arc<Mutex<Vec<u8>>>,
}

/// What the emulated terminal answers to startup probes. A real emulator answers
/// device attributes, and most also report their background colour.
#[derive(Clone, Copy)]
struct Answers {
    attributes: bool,
    background: Option<&'static [u8]>,
}
impl Default for Answers {
    fn default() -> Self {
        Self {
            attributes: true,
            background: None,
        }
    }
}

impl Pty {
    fn spawn(root: &Path, provider: Option<&FakeOpenRouter>, extra: &[(&str, &str)]) -> Self {
        Self::spawn_sized(root, provider, extra, 100, 32)
    }

    fn spawn_sized(
        root: &Path,
        provider: Option<&FakeOpenRouter>,
        extra: &[(&str, &str)],
        cols: u16,
        rows: u16,
    ) -> Self {
        Self::spawn_answering(root, provider, extra, cols, rows, Answers::default())
    }

    fn spawn_answering(
        root: &Path,
        provider: Option<&FakeOpenRouter>,
        extra: &[(&str, &str)],
        cols: u16,
        rows: u16,
        answers: Answers,
    ) -> Self {
        let pair = native_pty_system()
            .openpty(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let binary = std::env::var_os("SQUAD_E2E_BINARY")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_squad")));
        let mut command = CommandBuilder::new(binary);
        // portable-pty calls setsid before exec. Leave the slave connected to
        // stdin/stdout but do not acquire it as the controlling terminal, so
        // master loss exercises polling rather than a kernel-delivered SIGHUP.
        // Unlike detaching with TIOCNOTTY, this also works on Darwin.
        command.set_controlling_tty(!extra.iter().any(|(key, _)| *key == "SQUAD_TEST_NO_CTTY"));
        command.env_clear();
        for (key, value) in squad_test_support::isolated_process_environment() {
            command.env(key, value);
        }
        if provider.is_some() {
            command.env("SQUAD_PING", "off");
        }
        command.env("HOME", root);
        command.env("TERM", "xterm-256color");
        command.env("PATH", "/usr/bin:/bin");
        command.cwd(root);
        command.arg("--data-dir");
        command.arg(root.join("data"));
        if let Some((_, path)) = extra.iter().find(|(key, _)| *key == "SQUAD_PTY_ENV_FILE") {
            command.arg("--env-file");
            command.arg(*path);
        }
        if let Some((_, subcommand)) = extra.iter().find(|(key, _)| *key == "SQUAD_PTY_COMMAND") {
            command.arg(*subcommand);
        }
        // Recovery tests explicitly resume the last session after the first launch.
        if root.join("data/sessions.db").exists()
            && !extra
                .iter()
                .any(|(key, _)| *key == "SQUAD_TEST_NO_AUTO_RESUME")
        {
            command.arg("-r");
        }
        if let Some(provider) = provider {
            command.env("OPENROUTER_API_KEY", "fixture-key");
            command.env("OPENROUTER_BASE_URL", provider.base_url());
            command.env("SQUAD_JUDGE_MODEL", MODEL);
            command.env("SQUAD_MODEL_A", MODEL);
            command.env("SQUAD_MODEL_B", MODEL);
        }
        for (key, value) in extra {
            command.env(key, value);
        }
        let child = pair.slave.spawn_command(command).unwrap();
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader().unwrap();
        let writer = Arc::new(Mutex::new(pair.master.take_writer().unwrap()));
        let screen = Arc::new(Mutex::new(vt100::Parser::new(
            std::num::NonZeroU16::new(rows).unwrap(),
            std::num::NonZeroU16::new(cols).unwrap(),
            0,
        )));
        let raw = Arc::new(Mutex::new(Vec::new()));
        let reader_stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stop = reader_stop.clone();
        let fd = pair.master.as_raw_fd().unwrap();
        let reader_thread = {
            let (writer, screen, raw) = (writer.clone(), screen.clone(), raw.clone());
            std::thread::spawn(move || {
                let mut buffer = [0u8; 8192];
                // Terminal capability probes get an answer a real emulator would give.
                let mut tail = Vec::new();
                loop {
                    if stop.load(std::sync::atomic::Ordering::Relaxed) {
                        break;
                    }
                    let mut pollfd = filedescriptor::pollfd {
                        fd,
                        events: filedescriptor::POLLIN,
                        revents: 0,
                    };
                    // The master stays owned until this reader is stopped.
                    if filedescriptor::poll(std::slice::from_mut(&mut pollfd), Some(POLL))
                        .unwrap_or(0)
                        == 0
                    {
                        continue;
                    }
                    let Ok(n) = reader.read(&mut buffer) else {
                        break;
                    };
                    if n == 0 {
                        break;
                    }
                    raw.lock().unwrap().extend_from_slice(&buffer[..n]);
                    screen.lock().unwrap().process(&buffer[..n]);
                    tail.extend_from_slice(&buffer[..n]);
                    // The background query is asynchronous and unfenced; the
                    // attributes query is its own request. Answer each when seen.
                    let background = tail.windows(6).any(|w| w == b"\x1b]11;?");
                    let attributes = tail.windows(3).any(|w| w == b"\x1b[c");
                    if background || attributes {
                        let mut reply = Vec::new();
                        if background {
                            reply.extend_from_slice(answers.background.unwrap_or_default());
                        }
                        if attributes && answers.attributes {
                            reply.extend_from_slice(b"\x1b[?62;c");
                        }
                        if !reply.is_empty() {
                            let _ = writer.lock().unwrap().write_all(&reply);
                        }
                        tail.clear();
                    }
                    if tail.len() > 64 {
                        tail.drain(..tail.len() - 8);
                    }
                }
            })
        };
        Self {
            root: root.to_owned(),
            child,
            master: Some(pair.master),
            writer: Some(writer),
            reader_stop,
            reader: Some(reader_thread),
            screen,
            raw,
        }
    }

    fn close_master(&mut self) {
        self.reader_stop
            .store(true, std::sync::atomic::Ordering::Relaxed);
        if let Some(reader) = self.reader.take() {
            reader.join().unwrap();
        }
        self.writer.take();
        self.master.take();
    }

    fn wait_hangup(&mut self) -> portable_pty::ExitStatus {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                if self.master.is_some() {
                    self.drain();
                }
                return status;
            }
            assert!(
                Instant::now() < deadline,
                "child {} survived terminal hangup",
                self.pid()
            );
            std::thread::sleep(POLL);
        }
    }

    fn send(&self, bytes: &[u8]) {
        let mut writer = self.writer.as_ref().unwrap().lock().unwrap();
        writer.write_all(bytes).unwrap();
        writer.flush().unwrap();
    }

    fn contents(&self) -> String {
        self.screen.lock().unwrap().screen().contents()
    }

    fn raw(&self) -> Vec<u8> {
        self.raw.lock().unwrap().clone()
    }

    /// Poll the rendered screen until `ready` accepts it, else fail with the screen.
    fn wait_for(&self, what: &str, ready: impl Fn(&str) -> bool) {
        let deadline = squad_test_support::Deadline::new(WAIT, "pty.rs completion");
        loop {
            let contents = self.contents();
            if ready(&contents) {
                squad_test_support::pty_progress();
                return;
            }
            if deadline.expired() {
                self.dump_work();
                panic!("{}; {what}; screen was:\n{contents}", deadline.error());
            }
            std::thread::sleep(POLL);
        }
    }

    // Preserve the durable cause alongside the screen when a workflow stalls.
    // Startup failures may not have created a session yet.
    fn dump_work(&self) {
        let inspect = || -> rusqlite::Result<()> {
            let index = rusqlite::Connection::open_with_flags(
                self.root.join("data/sessions.db"),
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )?;
            let id: String = index.query_row(
                "SELECT id FROM sessions ORDER BY opened DESC,id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )?;
            let db = rusqlite::Connection::open_with_flags(
                self.root.join("data/sessions").join(id).join("squad.db"),
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )?;
            let mut query = db.prepare("SELECT work_id,kind,target,status,attempt,error_json,scheduling_meta FROM work ORDER BY rowid")?;
            let rows = query
                .query_map([], |row| {
                    (0..7)
                        .map(|column| row.get::<_, rusqlite::types::Value>(column))
                        .collect::<rusqlite::Result<Vec<_>>>()
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            eprintln!("durable work at {}: {rows:?}", self.root.display());
            Ok(())
        };
        if let Err(error) = inspect() {
            eprintln!("work diagnostics unavailable: {error}");
        }
    }

    fn wait_exit(&mut self) -> portable_pty::ExitStatus {
        let deadline = squad_test_support::Deadline::new(WAIT, "pty.rs completion");
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                // Let the reader drain what the child wrote before it exited.
                self.drain();
                return status;
            }
            assert!(
                !deadline.expired(),
                "{}; process did not exit; screen was:\n{}",
                deadline.error(),
                self.contents()
            );
            std::thread::sleep(POLL);
        }
    }

    /// Exit status can arrive before the terminal reader processes the final
    /// restoration bytes. Wait for EOF, not a quiet interval on a busy machine.
    fn drain(&self) {
        let deadline = squad_test_support::Deadline::new(WAIT, "pty.rs reader EOF");
        while self
            .reader
            .as_ref()
            .is_some_and(|reader| !reader.is_finished())
        {
            assert!(
                !deadline.expired(),
                "{}; PTY output reader did not reach EOF",
                deadline.error()
            );
            std::thread::sleep(POLL);
        }
    }

    fn signal(&self, name: &str) {
        let status = std::process::Command::new("kill")
            .args([format!("-{name}"), self.pid().to_string()])
            .status()
            .unwrap();
        assert!(status.success(), "kill -{name} {}", self.pid());
    }

    fn pid(&self) -> u32 {
        self.child.process_id().unwrap()
    }

    /// Canonical mode and echo are the cooked-terminal flags raw mode clears.
    fn cooked(&self) -> bool {
        let termios = self
            .master
            .as_ref()
            .unwrap()
            .get_termios()
            .expect("termios");
        let flags = libc::termios::from(termios).c_lflag;
        flags & libc::ICANON != 0 && flags & libc::ECHO != 0
    }
}

/// A test must end with its child gone: dropping the helper kills and reaps a child that is still
/// running (so a failed test never leaves `squad` spinning) and then fails the test, because a
/// terminal that closed or hung up has to make `squad` exit by itself.
impl Drop for Pty {
    fn drop(&mut self) {
        let leaked = self.child.try_wait().unwrap().is_none();
        if leaked {
            self.child.kill().unwrap();
            self.child.wait().unwrap();
        }
        self.close_master();
        assert!(
            self.child.try_wait().unwrap().is_some(),
            "PTY child was not reaped"
        );
        if !std::thread::panicking() {
            assert!(!leaked, "PTY test left a running child");
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn master_close_idle_and_overlay_exit_without_a_signal() {
    if pty_deadline::run_test("master_close_idle_and_overlay_exit_without_a_signal") {
        return;
    }
    for overlay in [false, true] {
        let server = provider(vec![fake_openrouter::streaming("unused", "stop"); 4]).await;
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn(root.path(), Some(&server), &[("SQUAD_TEST_NO_CTTY", "1")]);
        pty.wait_for("room", ready_screen);
        if !overlay && std::env::var_os("SQUAD_TEST_IDLE_CPU").is_some() {
            let out = std::process::Command::new("pidstat")
                .args(["-u", "-p", &pty.pid().to_string(), "30", "1"])
                .output()
                .unwrap();
            std::fs::write(std::env::var("SQUAD_TEST_IDLE_CPU").unwrap(), &out.stdout).unwrap();
            eprintln!("{}", String::from_utf8_lossy(&out.stdout));
        }
        if overlay {
            pty.send(b"\x1bOP");
            pty.wait_for("help overlay", |s| {
                s.contains("Help") || s.contains("Keyboard")
            });
        }
        std::thread::sleep(Duration::from_millis(250));
        assert!(
            pty.child.try_wait().unwrap().is_none(),
            "healthy PTY must not report hangup"
        );
        pty.close_master();
        pty.wait_hangup();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn master_close_during_startup_exits() {
    if pty_deadline::run_test("master_close_during_startup_exits") {
        return;
    }
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{method, path},
    };
    let server = FakeOpenRouter::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(fake_openrouter::catalog())
                .set_delay(Duration::from_secs(120)),
        )
        .mount(&server.server)
        .await;
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(root.path(), Some(&server), &[("SQUAD_TEST_NO_CTTY", "1")]);
    pty.wait_for("startup", |s| {
        s.contains("Checking that each model answers")
    });
    pty.close_master();
    pty.wait_hangup();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn terminating_signals_after_master_close_are_bounded() {
    if pty_deadline::run_test("terminating_signals_after_master_close_are_bounded") {
        return;
    }
    for (name, code) in [("TERM", 143), ("HUP", 129), ("QUIT", 131), ("INT", 130)] {
        let server = provider(vec![fake_openrouter::streaming("unused", "stop"); 4]).await;
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn(root.path(), Some(&server), &[("SQUAD_TEST_NO_CTTY", "1")]);
        pty.wait_for("room", ready_screen);
        pty.close_master();
        pty.signal(name);
        let status = pty.wait_hangup().exit_code();
        assert!(status == code || status == 129, "{name}: {status}");
        // With a live terminal the exact conventional signal status is required.
        let other = tempfile::tempdir().unwrap();
        let mut live = Pty::spawn(other.path(), Some(&server), &[]);
        live.wait_for("room", ready_screen);
        live.signal(name);
        assert_eq!(live.wait_hangup().exit_code(), code);
        assert_restored(&live);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn startup_signals_discard_empty_new_sessions() {
    if pty_deadline::run_test("startup_signals_discard_empty_new_sessions") {
        return;
    }
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{method, path},
    };
    let server = FakeOpenRouter::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(fake_openrouter::catalog())
                .set_delay(Duration::from_secs(120)),
        )
        .mount(&server.server)
        .await;
    for (signal, code) in [("TERM", 143), ("HUP", 129), ("QUIT", 131), ("INT", 130)] {
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn(root.path(), Some(&server), &[]);
        pty.wait_for("startup", |s| {
            s.contains("Checking that each model answers")
        });
        pty.signal(signal);
        assert_eq!(pty.wait_hangup().exit_code(), code);
        assert_restored(&pty);
        assert!(
            squad_cli::sessions::list(&root.path().join("data"))
                .unwrap()
                .is_empty(),
            "{signal} left an empty resumable session"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn signals_during_stream_leave_work_resumable() {
    if pty_deadline::run_test("signals_during_stream_leave_work_resumable") {
        return;
    }
    for (signal, code) in [("TERM", 143), ("HUP", 129), ("QUIT", 131), ("INT", 130)] {
        let server = provider(vec![fake_openrouter::delayed(Duration::from_secs(120)); 2]).await;
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn(root.path(), Some(&server), &[]);
        pty.wait_for("room", ready_screen);
        pty.send(b"@all interrupted work\r");
        let deadline = squad_test_support::Deadline::new(
            WAIT,
            "pty.rs::signals_during_stream_leave_work_resumable requests reaching the fixture",
        );
        while server.captured_bodies().await.len() < 2 {
            assert!(
                !deadline.expired(),
                "{}; requests never reached fixture",
                deadline.error()
            );
            std::thread::sleep(POLL);
        }
        pty.signal(signal);
        assert_eq!(pty.wait_hangup().exit_code(), code);
        assert_restored(&pty);
        assert!(integrity_ok(root.path()));
        let interrupted = work_statuses(root.path());
        assert_eq!(interrupted.len(), 2);
        assert!(
            interrupted
                .iter()
                .all(|(_, status)| status == "running" || status == "queued"),
            "{signal} cancelled work: {interrupted:?}"
        );
    }
}

#[test]
fn stdin_eof_from_start_exits() {
    if pty_deadline::run_test("stdin_eof_from_start_exits") {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root.path())
        .env("OPENROUTER_API_KEY", "fixture-key")
        .env("OPENROUTER_BASE_URL", "http://127.0.0.1:1/api/v1/")
        .args(["--env-file", "/dev/null"])
        .current_dir(root.path())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("stdin EOF did not exit");
        }
        std::thread::sleep(POLL);
    }
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .to_lowercase()
            .contains("terminal"),
        "{:?}",
        output
    );
}

/// Last position of `needle`, if any.
fn last(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).rposition(|w| w == needle)
}

fn assert_restored(pty: &Pty) {
    let raw = pty.raw();
    let enter = last(&raw, b"\x1b[?1049h").expect("alternate screen entered");
    let leave = last(&raw, b"\x1b[?1049l").expect("alternate screen left");
    assert!(leave > enter, "alternate screen left after entering");
    let hide = last(&raw, b"\x1b[?25l").expect("cursor hidden");
    let show = last(&raw, b"\x1b[?25h").expect("cursor shown");
    assert!(
        show > hide,
        "cursor shown after the last hide; raw: {:?}",
        String::from_utf8_lossy(&raw)
    );
    if let Some(on) = last(&raw, b"\x1b[?1000h") {
        assert!(
            last(&raw, b"\x1b[?1000l").is_some_and(|off| off > on),
            "mouse capture released"
        );
    }
    if let Some(on) = last(&raw, b"\x1b[?2004h") {
        assert!(
            last(&raw, b"\x1b[?2004l").is_some_and(|off| off > on),
            "bracketed paste released"
        );
    }
    assert!(pty.cooked(), "raw mode is off");
}

async fn provider(responses: Vec<wiremock::ResponseTemplate>) -> FakeOpenRouter {
    let server = FakeOpenRouter::start().await;
    server.catalog(fake_openrouter::catalog()).await;
    server.completions(responses).await;
    server
        .generation(
            fake_openrouter::GENERATION,
            serde_json::json!({"total_cost": 0.000045}),
        )
        .await;
    server
}

fn ready_screen(screen: &str) -> bool {
    screen.contains("Ctrl+C")
        && screen.lines().any(|line| {
            line.trim_start()
                .strip_prefix("SQUAD / ")
                .is_some_and(|title| {
                    let title = title.split(" · ").next().unwrap_or("").trim();
                    !title.is_empty() && uuid::Uuid::parse_str(title).is_err()
                })
        })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn at_all_hello_streams_replies_and_ctrl_c_restores_the_terminal() {
    if pty_deadline::run_test("at_all_hello_streams_replies_and_ctrl_c_restores_the_terminal") {
        return;
    }
    let server = provider(vec![
        fake_openrouter::streaming("Alpha fixture answer", "stop"),
        fake_openrouter::streaming("Beta fixture answer", "stop"),
    ])
    .await;
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(root.path(), Some(&server), &[("SQUAD_LOG_LEVEL", "debug")]);
    pty.wait_for("the room to render", ready_screen);
    let session = squad_cli::sessions::select(&root.path().join("data"), Some(""), false).unwrap();
    assert!(!pty.contents().contains(&session.id));
    assert!(pty.contents().contains("SQUAD / New room"));
    pty.send(b"\x1b[18~");
    pty.wait_for("full session identity in F7 details", |s| {
        s.contains(&format!("Session: {}", session.id))
    });
    pty.send(b"\x1b");
    pty.wait_for("F7 details closed", |s| {
        ready_screen(s) && !s.contains(&session.id)
    });
    pty.send(b"@all hello");
    pty.wait_for("the draft in the input", |s| s.contains("@all hello"));
    pty.send(b"\r");
    pty.wait_for("both streamed replies", |s| {
        s.contains("fixture answer") && s.matches("fixture answer").count() >= 2
    });
    assert!(!pty.contents().contains("PRIVATE REASONING"));
    pty.wait_for("both replies settled before idle quit", |s| {
        let statuses = work_statuses(root.path());
        statuses.len() == 2
            && statuses.iter().all(|(_, state)| state == "completed")
            && s.contains("Ctrl+C quit")
    });
    pty.send(b"\x03");
    let status = pty.wait_exit();
    // A normal TUI quit is exit 0 (PRD 05); 130 is reserved for SIGINT, tested below.
    assert_eq!(status.exit_code(), 0, "Ctrl+C key quits the TUI cleanly");
    assert_restored(&pty);
    let log = std::fs::read_to_string(root.path().join("data/logs/squad.jsonl")).unwrap();
    assert!(log.contains("Router commit accepted"));
    let terminal = String::from_utf8_lossy(&pty.raw()).into_owned();
    let hint = terminal
        .split("Resume this session: squad -r ")
        .nth(1)
        .expect("one-line exit hint");
    let short = hint.split_whitespace().next().unwrap();
    assert!(short.len() >= 8 && session.id.starts_with(short), "{short}");
    assert!(hint.contains("start a new session: squad."), "{hint}");
    assert!(!terminal.contains("resume with:"));
    assert!(!terminal.contains("Router commit accepted"));
    for line in log.lines() {
        serde_json::from_str::<serde_json::Value>(line).unwrap();
    }
    assert!(!log.contains("fixture-key") && !log.contains("PRIVATE REASONING"));

    assert!(
        server.captured_bodies().await.len() >= 2,
        "both members called the provider"
    );
}

fn session_dir(root: &Path) -> std::path::PathBuf {
    // Inspect the index without opening a WAL-mode store: even a readonly
    // SQLite connection can create sidecars and invalidate the cleanup check.
    let data = root.join("data");
    let index = rusqlite::Connection::open_with_flags(
        data.join("sessions.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let id: String = index
        .query_row(
            "SELECT id FROM sessions ORDER BY opened DESC, id DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    data.join("sessions").join(id)
}

fn work_statuses(root: &Path) -> Vec<(String, String)> {
    let connection = rusqlite::Connection::open_with_flags(
        session_dir(root).join("squad.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    connection.busy_timeout(Duration::from_secs(5)).unwrap();
    let mut query = connection
        .prepare("SELECT target, status FROM work ORDER BY target")
        .unwrap();
    query
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn wait_for_unknown_results(pty: &Pty, expected: i64) {
    pty.wait_for(
        "interrupted work retained without automatic resend",
        |screen| {
            if !screen.contains("possible charge are unknown")
                || !screen.contains("will not be submitted again automatically")
                || !screen.contains("fresh request for price review")
                || !screen.contains("Ctrl+C quit")
            {
                return false;
            }
            let db = rusqlite::Connection::open(session_dir(&pty.root).join("squad.db")).unwrap();
            let count: i64 = db
                .query_row(
                    "SELECT COUNT(*) FROM work WHERE status='failed' AND runnable=0
                 AND json_extract(error_json,'$.recovery.details.resultUnknown')=1
                 AND json_extract(error_json,'$.recovery.details.automaticResubmission')=0",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            count == expected
        },
    );
}

fn integrity_ok(root: &Path) -> bool {
    let connection = rusqlite::Connection::open(session_dir(root).join("squad.db")).unwrap();
    connection.busy_timeout(Duration::from_secs(5)).unwrap();
    let check: String = connection
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .unwrap();
    let violations: i64 = connection
        .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| {
            r.get(0)
        })
        .unwrap();
    check == "ok" && violations == 0
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sigint_exits_130_after_restoring_the_terminal() {
    if pty_deadline::run_test("sigint_exits_130_after_restoring_the_terminal") {
        return;
    }
    let server = provider(vec![fake_openrouter::streaming("unused", "stop"); 4]).await;
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(root.path(), Some(&server), &[]);
    pty.wait_for("the room to render", ready_screen);
    pty.signal("INT");
    let status = pty.wait_exit();
    assert_eq!(status.exit_code(), 130, "SIGINT exits 130 after cleanup");
    assert_restored(&pty);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn hangup_mid_stream_exits_leaves_the_store_sound_and_the_next_start_recovers() {
    if pty_deadline::run_test(
        "hangup_mid_stream_exits_leaves_the_store_sound_and_the_next_start_recovers",
    ) {
        return;
    }
    // The reply is held open by the provider, so the work is in flight at hangup.
    let server = provider(vec![
        fake_openrouter::delayed(Duration::from_secs(120)),
        fake_openrouter::delayed(Duration::from_secs(120)),
    ])
    .await;
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(root.path(), Some(&server), &[("SQUAD_TEST_NO_CTTY", "1")]);
    pty.wait_for("the room to render", ready_screen);
    pty.send(b"@all hello\r");
    let deadline = squad_test_support::Deadline::new(WAIT, "pty.rs completion");
    while server.captured_bodies().await.len() < 2 {
        assert!(
            !deadline.expired(),
            "{}; provider never received both requests; screen:\n{}",
            deadline.error(),
            pty.contents()
        );
        std::thread::sleep(POLL);
    }
    pty.close_master();
    let status = pty.wait_hangup();
    drop(pty);
    // The process is gone (wait_exit has a deadline), however it handled the hangup.
    eprintln!("hangup exit status: {status:?}");
    // On a busy host the process status/PTY EOF can race final descriptor
    // teardown. Resume only once the old room lease is actually available.
    let deadline = squad_test_support::Deadline::new(WAIT, "pty.rs room lease release");
    loop {
        match squad_store::room_lock::RoomLock::acquire(&session_dir(root.path()).join("main.lock"))
        {
            Ok(lock) => {
                lock.file().unlock().unwrap();
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    !deadline.expired(),
                    "{}; room lease survived child exit: {error}",
                    deadline.error()
                );
                std::thread::sleep(POLL);
            }
            Err(error) => panic!("room lease check failed: {error}"),
        }
    }
    assert!(integrity_ok(root.path()), "database is sound after hangup");
    let interrupted = work_statuses(root.path());
    assert_eq!(
        interrupted.len(),
        2,
        "both replies were recorded: {interrupted:?}"
    );
    assert!(
        interrupted
            .iter()
            .all(|(_, status)| status == "running" || status == "queued"),
        "interrupted work stays unfinished in the store: {interrupted:?}"
    );

    let fresh = provider(vec![]).await;
    let mut pty = Pty::spawn(root.path(), Some(&fresh), &[]);
    wait_for_unknown_results(&pty, 2);
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
    let recovered = work_statuses(root.path());
    assert_eq!(
        recovered,
        [("a".into(), "failed".into()), ("b".into(), "failed".into())]
    );
    assert_eq!(server.captured_bodies().await.len(), 2);
    assert!(fresh.captured_bodies().await.is_empty());
    assert!(integrity_ok(root.path()));
    // A clean shutdown leaves no write-ahead log behind.
    assert!(!session_dir(root.path()).join("squad.db-wal").exists());
}

#[test]
fn missing_key_starts_masked_wizard_and_quit_restores_terminal_without_saving() {
    if pty_deadline::run_test(
        "missing_key_starts_masked_wizard_and_quit_restores_terminal_without_saving",
    ) {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn_sized(root.path(), None, &[], 80, 24);
    pty.wait_for("setup key screen", |screen| {
        screen.contains("Creating a key is free") && screen.contains("Esc Quit")
    });
    guided_pty::capture(&pty, "setup-root");
    pty.send(b"offline-masked-value");
    pty.wait_for("masked field", |screen| screen.contains("•••"));
    assert!(!String::from_utf8_lossy(&pty.raw()).contains("offline-masked-value"));
    pty.send(b"\x1b");
    pty.wait_for("explicit setup quit choices", |s| {
        s.contains("Continue setup") && s.contains("Quit setup")
    });
    guided_pty::capture(&pty, "setup-quit-options");
    pty.send(b"\r");
    pty.wait_for("safe default keeps setup", |s| {
        s.contains("Key: paste it here")
    });
    assert!(pty.child.try_wait().unwrap().is_none());
    pty.send(b"\x1b");
    pty.wait_for("setup quit choices again", |s| s.contains("Continue setup"));
    pty.send(b"q");
    let status = pty.wait_exit();
    assert_eq!(status.exit_code(), 0);
    assert!(pty.contents().contains("No setup changes were saved."));
    assert!(!wizard_config_path(root.path()).exists());
    let raw = pty.raw();
    assert!(last(&raw, b"\x1b[?1049h").is_some());
    assert!(last(&raw, b"\x1b[?1049l").is_some());
    assert!(pty.cooked(), "terminal left in cooked mode");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn too_small_terminal_shows_the_resize_message_and_recovers_on_resize() {
    if pty_deadline::run_test("too_small_terminal_shows_the_resize_message_and_recovers_on_resize")
    {
        return;
    }
    let server = provider(vec![fake_openrouter::streaming("unused", "stop"); 4]).await;
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn_sized(root.path(), Some(&server), &[], 60, 15);
    pty.wait_for("the too-small notice", |s| {
        s.contains("Terminal too small: needs 80×24, has 60×15.")
    });
    // The sentence is centred and wraps with the window, so compare it without line breaks.
    assert!(
        pty.contents()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains("Resize to continue")
    );
    pty.master
        .as_ref()
        .unwrap()
        .resize(PtySize {
            rows: 30,
            cols: 100,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    pty.screen.lock().unwrap().screen_mut().set_size(
        std::num::NonZeroU16::new(30).unwrap(),
        std::num::NonZeroU16::new(100).unwrap(),
    );
    pty.wait_for("the room after resize", |s| {
        !s.contains("Terminal too small") && s.contains("Input")
    });
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}

/// True when any cell of the screen carries a foreground or background colour.
fn any_colour(pty: &Pty) -> bool {
    let guard = pty.screen.lock().unwrap();
    let screen = guard.screen();
    let (rows, cols) = screen.size();
    (0..rows.get()).any(|row| {
        (0..cols.get()).any(|col| {
            screen.cell(row, col).is_some_and(|cell| {
                cell.fgcolor() != vt100::Color::Default || cell.bgcolor() != vt100::Color::Default
            })
        })
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_color_renders_without_colour_and_colour_is_the_default() {
    if pty_deadline::run_test("no_color_renders_without_colour_and_colour_is_the_default") {
        return;
    }
    let server = provider(vec![
        fake_openrouter::streaming("Alpha fixture answer", "stop"),
        fake_openrouter::streaming("Beta fixture answer", "stop"),
    ])
    .await;
    let root = tempfile::tempdir().unwrap();
    let mut plain = Pty::spawn(root.path(), Some(&server), &[("NO_COLOR", "1")]);
    plain.wait_for("the room to render", ready_screen);
    plain.send(b"@all hello\r");
    plain.wait_for("both replies", |s| s.matches("fixture answer").count() >= 2);
    assert!(!any_colour(&plain), "NO_COLOR draws no colour");
    let raw = plain.raw();
    assert_eq!(raw, squad_tui::accessibility::without_color_sgr(&raw));
    plain.wait_for(
        "both replies settled before monochrome idle quit",
        |screen| {
            let statuses = work_statuses(root.path());
            statuses.len() == 2
                && statuses.iter().all(|(_, state)| state == "completed")
                && screen.contains("Ctrl+C quit")
                && !screen.contains("Ctrl+C stop")
        },
    );
    plain.send(b"\x03");
    assert_eq!(plain.wait_exit().exit_code(), 0);
    assert_restored(&plain);
    let sgr_colour = |raw: &[u8]| {
        String::from_utf8_lossy(raw)
            .split("\x1b[")
            .skip(1)
            .any(|seq| {
                let params = seq.split('m').next().unwrap_or("");
                seq.contains('m')
                    && params.chars().all(|c| c.is_ascii_digit() || c == ';')
                    && params.split(';').any(|p| matches!(p, "38" | "48"))
            })
    };
    assert!(
        !sgr_colour(&plain.raw()),
        "no extended colour escapes with NO_COLOR"
    );

    // Same room, colour allowed: the control run must actually use colour,
    // otherwise the NO_COLOR assertion above proves nothing.
    let other = tempfile::tempdir().unwrap();
    let mut coloured = Pty::spawn(other.path(), Some(&server), &[("COLORTERM", "truecolor")]);
    coloured.wait_for("the room to render", ready_screen);
    assert!(
        any_colour(&coloured),
        "colour is used when NO_COLOR is unset"
    );
    coloured.send(b"\x03");
    assert_eq!(coloured.wait_exit().exit_code(), 0);
    assert_restored(&coloured);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn startup_draws_before_catalog_and_ctrl_c_cancels_and_restores() {
    if pty_deadline::run_test("startup_draws_before_catalog_and_ctrl_c_cancels_and_restores") {
        return;
    }
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{method, path},
    };
    let provider = FakeOpenRouter::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(fake_openrouter::catalog())
                .set_delay(Duration::from_secs(120)),
        )
        .mount(&provider.server)
        .await;
    let root = tempfile::tempdir().unwrap();
    let started = Instant::now();
    let mut pty = Pty::spawn(root.path(), Some(&provider), &[]);
    pty.wait_for("startup checklist", |s| {
        s.contains("Checking that each model answers")
            && s.contains("Ctrl+C Quit")
            && s.contains("judge")
    });
    // Leave scheduling slack in CI; the measured local first frame is reported
    // separately. A two-minute catalog must never gate terminal output.
    assert!(started.elapsed() < Duration::from_secs(5));
    let cancel = Instant::now();
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 130);
    assert!(cancel.elapsed() < Duration::from_secs(5));
    assert_restored(&pty);
    assert!(provider.captured_bodies().await.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn startup_reports_each_seat_before_the_last_probe_finishes() {
    if pty_deadline::run_test("startup_reports_each_seat_before_the_last_probe_finishes") {
        return;
    }
    use wiremock::{
        Mock,
        matchers::{body_partial_json, method, path},
    };
    let provider = FakeOpenRouter::start().await;
    let mut catalog = fake_openrouter::catalog();
    for alias in ["~fixture/fast", "~fixture/slow"] {
        let mut model = catalog["data"][0].clone();
        model["id"] = serde_json::json!(alias);
        catalog["data"].as_array_mut().unwrap().push(model);
    }
    provider.catalog(catalog).await;
    for (alias, delay) in [("~fixture/fast", 20), ("~fixture/slow", 1200)] {
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .and(body_partial_json(serde_json::json!({"model": alias})))
            .respond_with(
                fake_openrouter::alias_probe(MODEL).set_delay(Duration::from_millis(delay)),
            )
            .mount(&provider.server)
            .await;
    }
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(
        root.path(),
        Some(&provider),
        &[
            ("SQUAD_MODEL_A", "~fixture/fast"),
            ("SQUAD_MODEL_B", "~fixture/slow"),
        ],
    );
    pty.wait_for("partial seat progress", |s| {
        let answered = |nick: &str| {
            s.lines().any(|line| {
                line.contains(&format!("{nick:14} PAID ✓"))
                    && line.contains("answered")
                    && !line.contains(MODEL)
            })
        };
        let unresolved = s.lines().any(|line| {
            line.contains(&format!("{:14}", "b"))
                && line.contains("· waiting")
                && !line.contains("PAID")
                && !line.contains("FREE")
        });
        answered("a") && answered("judge") && unresolved
    });
    pty.wait_for("ready room", ready_screen);
    pty.send(b"\x03");
    assert!(pty.wait_exit().success());
    assert_restored(&pty);
}

#[path = "support/canonical_pty_audit.rs"]
mod canonical_pty_audit;

const WHITE_BACKGROUND: &[u8] = b"\x1b]11;rgb:ffff/ffff/ffff\x07";

/// The cell at the start of the input divider, as the emulator parsed it.
fn divider_cell(pty: &Pty) -> Option<(vt100::Color, bool)> {
    let guard = pty.screen.lock().unwrap();
    let screen = guard.screen();
    let (rows, _) = screen.size();
    (0..rows.get()).find_map(|row| {
        let text = screen.contents_between(row, 0, row, 40);
        text.contains("Input").then(|| {
            let cell = screen.cell(row, 2).unwrap();
            (cell.fgcolor(), cell.bold())
        })
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_silent_terminal_neither_hangs_startup_nor_leaks_probe_bytes_into_the_composer() {
    if pty_deadline::run_test(
        "a_silent_terminal_neither_hangs_startup_nor_leaks_probe_bytes_into_the_composer",
    ) {
        return;
    }
    let server = provider(vec![]).await;
    let root = tempfile::tempdir().unwrap();
    let silent = Answers {
        attributes: false,
        background: None,
    };
    let mut pty = Pty::spawn_answering(root.path(), Some(&server), &[], 100, 32, silent);
    pty.wait_for("the room to render", ready_screen);
    // Late or partial replies would show up as typed text once the reader starts.
    std::thread::sleep(std::time::Duration::from_millis(400));
    let screen = pty.contents();
    assert!(
        !screen.contains("]11") && !screen.contains("rgb:") && !screen.contains("[?62"),
        "{screen}"
    );
    assert!(
        String::from_utf8_lossy(&pty.raw()).contains("\x1b]11;?\x07"),
        "auto theme asks the terminal"
    );
    pty.send(b"a");
    pty.wait_for("typed text alone in the composer", |s| s.contains("> a"));
    pty.send(b"\x03");
    pty.wait_for("typed draft needs explicit discard", |s| {
        s.contains("Discard unsaved draft?")
    });
    pty.send(b"y");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_explicit_theme_or_no_color_never_asks_the_terminal_anything() {
    if pty_deadline::run_test("an_explicit_theme_or_no_color_never_asks_the_terminal_anything") {
        return;
    }
    let server = provider(vec![]).await;
    for vars in [
        vec![("SQUAD_THEME", "dark")],
        vec![("SQUAD_THEME", "light")],
        vec![("SQUAD_THEME", "mono")],
        vec![("NO_COLOR", "1")],
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn(root.path(), Some(&server), &vars);
        pty.wait_for("the room to render", ready_screen);
        assert!(
            !String::from_utf8_lossy(&pty.raw()).contains("\x1b]11;?"),
            "{vars:?} must not probe"
        );
        pty.send(b"\x03");
        pty.wait_exit();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_terminal_reporting_a_white_background_gets_the_light_theme_unless_overridden() {
    if pty_deadline::run_test(
        "a_terminal_reporting_a_white_background_gets_the_light_theme_unless_overridden",
    ) {
        return;
    }
    let server = provider(vec![]).await;
    let white = Answers {
        attributes: true,
        background: Some(WHITE_BACKGROUND),
    };
    let light_accent = vt100::Color::Rgb(138, 86, 0);
    let dark_accent = vt100::Color::Rgb(255, 210, 63);
    for (extra, expected) in [
        (vec![("COLORTERM", "truecolor")], light_accent),
        (
            vec![("COLORTERM", "truecolor"), ("SQUAD_THEME", "dark")],
            dark_accent,
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn_answering(root.path(), Some(&server), &extra, 100, 32, white);
        pty.wait_for("the room to render", ready_screen);
        // The guided root owns focus, so its composer is deliberately muted.
        pty.send(b"\x1b");
        pty.wait_for("focused plain-chat composer", |s| {
            s.contains("Input") && !s.contains("What are you here to do?")
        });
        // The background reply is read asynchronously, so an auto theme settles
        // after the first frame; an explicit override never probes and is exact.
        let overridden = extra.iter().any(|(key, _)| *key == "SQUAD_THEME");
        let deadline = squad_test_support::Deadline::new(WAIT, "pty.rs completion");
        while !overridden
            && divider_cell(&pty).map(|(colour, _)| colour) != Some(expected)
            && !deadline.expired()
        {
            std::thread::sleep(POLL);
        }
        if !overridden && divider_cell(&pty).map(|(colour, _)| colour) != Some(expected) {
            deadline.check(("divider colour", divider_cell(&pty), expected, &extra));
        }
        let (colour, _) = divider_cell(&pty).expect("divider");
        assert_eq!(colour, expected, "{extra:?}");
        pty.send(b"\x03");
        pty.wait_exit();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn signal_mid_stream_restart_accounts_each_provider_call_once() {
    if pty_deadline::run_test("signal_mid_stream_restart_accounts_each_provider_call_once") {
        return;
    }
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let catalog = provider(vec![]).await;
    let upstream = catalog.base_url();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let original_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let proxy_calls = original_calls.clone();
    let proxy = tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let upstream = upstream.clone();
            let calls = proxy_calls.clone();
            tokio::spawn(async move {
                let mut bytes = Vec::new();
                let mut buf = [0; 4096];
                while !bytes.windows(4).any(|w| w == b"\r\n\r\n") {
                    let n = socket.read(&mut buf).await.unwrap();
                    if n == 0 {
                        return;
                    }
                    bytes.extend_from_slice(&buf[..n]);
                }
                let header = String::from_utf8_lossy(&bytes);
                if header.starts_with("POST ") {
                    calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let chunk = fake_openrouter::event(
                        serde_json::json!({"id":"signal-original","model":MODEL,"choices":[{"delta":{"content":"PARTIAL_BEFORE_SIGNAL"}}]}),
                    );
                    socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n{chunk}").as_bytes()).await.unwrap();
                    // Keep the response in flight after visible output and durable identity.
                    std::future::pending::<()>().await;
                } else {
                    let path = header.split_whitespace().nth(1).unwrap();
                    let body = reqwest::get(format!(
                        "{}{}",
                        upstream,
                        path.trim_start_matches("/api/v1/")
                    ))
                    .await
                    .unwrap()
                    .bytes()
                    .await
                    .unwrap();
                    socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes()).await.unwrap();
                    socket.write_all(&body).await.unwrap();
                }
            });
        }
    });
    let root = tempfile::tempdir().unwrap();
    let url = format!("http://{address}/api/v1/");
    let mut pty = Pty::spawn(
        root.path(),
        Some(&catalog),
        &[("OPENROUTER_BASE_URL", &url)],
    );
    pty.wait_for("the room to render", ready_screen);
    pty.send(b"@a crash-billing-check\r");
    pty.wait_for("visible partial stream", |s| {
        s.contains("PARTIAL_BEFORE_SIGNAL")
    });
    pty.signal("KILL");
    use std::os::unix::process::ExitStatusExt;
    let killed = portable_pty::ExitStatus::from(std::process::ExitStatus::from_raw(libc::SIGKILL));
    assert_eq!(pty.wait_exit().signal(), killed.signal());
    drop(pty);
    proxy.abort();
    assert_eq!(original_calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    let fresh = provider(vec![fake_openrouter::streaming(
        "FRESH_SIGNAL_REPLY",
        "stop",
    )])
    .await;
    fresh
        .generation(
            "signal-original",
            serde_json::json!({"tokens_prompt":11,"tokens_completion":17,"total_cost":0.000045}),
        )
        .await;
    let channel = root.path().join("signal-review.jsonl");
    let extra = [
        ("SQUAD_CONFIRM_USD", "0"),
        ("SQUAD_REVIEW_STATE", channel.to_str().unwrap()),
    ];
    let mut resumed = Pty::spawn(root.path(), Some(&fresh), &extra);
    wait_for_unknown_results(&resumed, 1);
    let db = rusqlite::Connection::open(session_dir(root.path()).join("squad.db")).unwrap();
    db.busy_timeout(Duration::from_secs(5)).unwrap();
    let scalar = |sql: &str| -> i64 { db.query_row(sql, [], |row| row.get(0)).unwrap() };
    resumed.wait_for("original charge reconciled without a new request", |_| {
        scalar("SELECT COALESCE(SUM(spent_micros), 0) FROM spend_daily") == 45
    });
    assert_eq!(scalar("SELECT COUNT(*) FROM attempts"), 1);
    assert!(fresh.captured_bodies().await.is_empty());

    // Dismiss the restored guided entry so ordinary room commands reach the composer.
    resumed.send(b"\x1b");
    canonical_pty_audit::submit(&resumed, &channel, "/stop");
    resumed.wait_for("stop acknowledged", |screen| {
        screen.contains("Nothing is running")
    });
    resumed.send(b"\x1b");
    resumed.wait_for("stop status dismissed and composer ready", |_| {
        let state = review_latest(&channel);
        state["id"] == "room.ready" && state["focus_input"] == true
    });
    resumed.send(b"\x1b[200~@a fresh-signal-question \x1b[201~");
    resumed.wait_for("complete fresh request draft", |screen| {
        screen
            .lines()
            .any(|line| line.starts_with('>') && line.contains("@a fresh-signal-question"))
    });
    resumed.send(b"\r");
    resumed.wait_for("fresh request price review", |screen| {
        screen.contains("Exact room quote")
            && screen.contains("Upper bound:")
            && screen.contains("Y Run · Enter/Esc Back")
    });
    assert_eq!(scalar("SELECT COUNT(*) FROM attempts"), 1);
    assert!(fresh.captured_bodies().await.is_empty());
    resumed.send(b"y");
    resumed.wait_for("fresh reply rendered and committed", |screen| {
        screen.contains("FRESH_SIGNAL_REPLY")
            && scalar("SELECT COUNT(*) FROM work WHERE status='completed'") == 1
    });
    resumed.wait_for("confirmed quote retires and room can quit", |screen| {
        screen.contains("Ctrl+C quit") && !screen.contains("Exact room quote")
    });
    resumed.send(b"\x03");
    assert_eq!(resumed.wait_exit().exit_code(), 0);
    assert_restored(&resumed);
    assert_eq!(
        scalar("SELECT COUNT(*) FROM attempts"),
        2,
        "original call and the separately approved fresh call"
    );
    assert_eq!(
        scalar(
            "SELECT COUNT(DISTINCT provider_request_id) FROM attempts
                WHERE reported_cost_micros = 45
                  AND provider_request_id IN ('signal-original', 'gen-fixture-1')"
        ),
        2,
        "each provider call has one 45-microdollar accounting row"
    );
    assert_eq!(
        scalar("SELECT SUM(spent_micros) FROM spend_daily"),
        90,
        "two distinct calls charged once each, with no duplicate settlement"
    );
    assert_eq!(
        fresh.captured_bodies().await.len(),
        1,
        "one explicitly approved fresh dispatch"
    );
}

#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod onramp_provider;

fn finish_recognized_populated_setup_key_check(pty: &mut Pty) {
    let observed = std::cell::RefCell::new(None);
    pty.wait_for(
        "recognized populated-key check or next setup step",
        |screen| {
            let ready = screen.contains("Choose models")
                || screen.contains("Free scan: $0.00")
                || (screen.contains("Check this key")
                    && screen.contains("•••")
                    && !screen.contains("Checking your key")
                    && !screen.contains("Checking saved key"));
            if ready {
                observed.replace(Some(screen.to_owned()));
            }
            ready
        },
    );
    let screen = observed.into_inner().expect("accepted setup frame");
    if screen.contains("Check this key")
        && !screen.contains("Free scan: $0.00")
        && !screen.contains("Choose models")
    {
        assert!(
            screen.contains("•••"),
            "a recognized key must stay populated and masked"
        );
        assert!(
            !screen.contains("fixture-key"),
            "credential text must not appear in setup"
        );
        let flat = screen.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            flat.contains("> [Enter] Check this key"),
            "only the displayed preselected key check may advance: {screen}"
        );
        pty.send(b"\r");
    }
}
fn finish_recognized_free_scan_to_picker(pty: &mut Pty) {
    finish_recognized_populated_setup_key_check(pty);
    pty.wait_for("explicit free scan choice or model picker", |screen| {
        screen.contains("Choose models") || screen.contains("Free scan: $0.00")
    });
    let screen = pty.contents();
    if !screen.contains("Choose models") {
        let flat = screen.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            flat.contains("> Free scan: $0.00"),
            "only the preselected free scan may advance: {screen}"
        );
        pty.send(b"\r");
    }
}

fn onramp_capture(name: &str, pty: &Pty) {
    if let Some(directory) = std::env::var_os("SQUAD_ONRAMP_EVIDENCE") {
        let path = std::path::PathBuf::from(directory);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(
            path.join(format!("{name}.txt")),
            pty.contents()
                .lines()
                .map(str::trim_end)
                .collect::<Vec<_>>()
                .join("\n")
                + "\n",
        )
        .unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wizard_free_path_and_room_picker_work_at_both_sizes() {
    if pty_deadline::run_test("wizard_free_path_and_room_picker_work_at_both_sizes") {
        return;
    }
    for (width, height, theme) in [
        (80, 24, "dark"),
        (140, 42, "dark"),
        (80, 24, "light"),
        (140, 42, "light"),
        (80, 24, "mono"),
        (140, 42, "mono"),
    ] {
        let server = onramp_provider::OfflineServer::start("wizard-free", 0, 0)
            .await
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn_sized(
            root.path(),
            None,
            &[
                ("OPENROUTER_BASE_URL", &server.base_url),
                ("SQUAD_THEME", theme),
                ("SQUAD_FX", "off"),
            ],
            width,
            height,
        );
        pty.wait_for("key wizard", |s| s.contains("Creating a key is free"));
        onramp_capture(&format!("wizard-key-{width}x{height}-{theme}"), &pty);
        pty.send(b"fixture-key\r");
        pty.wait_for("free model checklist", |s| {
            s.contains("Choose models")
                && s.contains("reads images and video")
                && s.contains("FREE")
                && s.contains("need credits")
        });
        let screen = pty.contents();
        assert!(screen.contains("FREE") && screen.contains("need credits"));
        assert!(server.ping_requests().iter().all(|m| m.ends_with(":free")));
        onramp_capture(&format!("wizard-picker-{width}x{height}-{theme}"), &pty);
        pty.send(b"\x03");
        pty.wait_for("unsaved setup confirmation", |s| {
            s.contains("Continue setup") && s.contains("Quit setup")
        });
        pty.send(b"\r");
        pty.wait_for("safe default preserves model choices", |s| {
            s.contains("Choose models") && s.contains("Save and open")
        });
        pty.send(b"\r");
        pty.wait_for("free room", |s| s.contains("FREE:") && s.contains("Input"));
        onramp_capture(&format!("free-room-{width}x{height}-{theme}"), &pty);
        let config = wizard_config_path(root.path());
        assert!(config.is_file());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&config).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        pty.send(b"/ping\r");
        pty.wait_for("room ping table", |s| {
            s.contains("Model ping check") && s.contains("judge") && s.contains("checked 0 min ago")
        });
        onramp_capture(&format!("room-ping-{width}x{height}-{theme}"), &pty);
        pty.send(b"\x1b");
        pty.wait_for("ping table closed", |s| {
            !s.contains("Model ping check") && s.contains("Input")
        });
        pty.send(b"/models\r");
        pty.wait_for("room model picker", |s| s.contains("Choose models"));
        pty.send(b"q");
        pty.wait_for("room after picker cancel", |s| {
            s.contains("FREE:") && s.contains("Input")
        });
        pty.send(b"\x03");
        assert_eq!(pty.wait_exit().exit_code(), 0);
        assert!(pty.cooked());
        assert!(!String::from_utf8_lossy(&pty.raw()).contains("fixture-key"));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wizard_rejected_key_retries_and_quit_leaves_no_config() {
    if pty_deadline::run_test("wizard_rejected_key_retries_and_quit_leaves_no_config") {
        return;
    }
    let server = onramp_provider::OfflineServer::start("wizard-free", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(
        root.path(),
        None,
        &[
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SSH_CONNECTION", "fixture"),
        ],
    );
    pty.wait_for("key wizard", |s| s.contains("Creating a key is free"));
    pty.send(b"\x1bo");
    pty.wait_for("browser fallback", |s| s.contains("Copy this link"));
    pty.send(b"bad-fixture-key\r");
    pty.wait_for("rejected key", |s| s.contains("Key rejected"));
    pty.send(b"\x1b[200~fixture-key\x1b[201~");
    pty.wait_for("edited rejected key", |s| {
        s.contains("Previous key was rejected. Press Enter to check this one.")
    });
    assert!(!pty.contents().contains("Key rejected;"));
    pty.send(b"\r");
    pty.wait_for("model picker", |s| s.contains("Choose models"));
    pty.send(b"q");
    pty.wait_for("picker back to key", |s| s.contains("OpenRouter key"));
    pty.send(b"\x1b");
    pty.wait_for("explicit setup quit", |s| {
        s.contains("Continue setup") && s.contains("Quit setup")
    });
    pty.send(b"q");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert!(
        pty.contents()
            .contains("Run squad again when you are ready.")
    );
    assert!(!wizard_config_path(root.path()).exists());
    let raw = pty.raw();
    let output = String::from_utf8_lossy(&raw);
    assert!(!output.contains("bad-fixture-key") && !output.contains("fixture-key"));
    assert!(pty.cooked());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wizard_all_failed_picker_has_retry_back_and_quit() {
    if pty_deadline::run_test("wizard_all_failed_picker_has_retry_back_and_quit") {
        return;
    }
    let server = onramp_provider::OfflineServer::start("wizard-all-fail", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[("OPENROUTER_BASE_URL", &server.base_url)],
        80,
        24,
    );
    pty.wait_for("key wizard", |s| s.contains("Creating a key is free"));
    pty.send(b"fixture-key\r");
    pty.wait_for("failed picker", |s| {
        s.contains("No models answered") && s.contains("not found")
    });
    let pings_before = server.ping_requests().len();
    pty.send(b"\r");
    pty.wait_for("Enter retries the scan and selects Retry again", |s| {
        s.contains("No models answered")
            && s.contains("> [r] Retry scan")
            && server.ping_requests().len() > pings_before
    });
    assert!(!pty.contents().contains("nothing to save"));
    onramp_capture("wizard-all-failed-80x24", &pty);
    pty.send(b"\x1b");
    pty.wait_for("back to key", |s| {
        s.contains("OpenRouter key") && s.contains("Nothing saved")
    });
    pty.send(b"\x1b");
    pty.wait_for("quit choices at setup root", |s| {
        s.contains("Continue setup")
    });
    pty.send(b"q");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert!(pty.contents().contains("No setup changes were saved."));
    assert!(!wizard_config_path(root.path()).exists());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wizard_paid_scan_needs_consent_and_explicit_free_fallback() {
    if pty_deadline::run_test("wizard_paid_scan_needs_consent_and_explicit_free_fallback") {
        return;
    }
    let server = onramp_provider::OfflineServer::start("wizard-paid", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let channel = root.path().join("paid-scan-review.jsonl");
    // setup_catalog exposes all packaged free IDs with tools; the packaged
    // hints hide Liquid and vanished Flint. Explicit All free selects these eight.
    let expected_free = std::collections::BTreeSet::from([
        "baidu/ernie-5.5-flash-preview:free".to_owned(),
        "particle-ai/particle-1:free".to_owned(),
        "nvidia/nemotron-3.5-super-vl:free".to_owned(),
        "nvidia/nemotron-3.5-lightning:free".to_owned(),
        "nvidia/nemotron-3-ultra-550b-a55b:free".to_owned(),
        "nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free".to_owned(),
        "google/gemma-4-26b-a4b-it:free".to_owned(),
        "google/gemma-4-31b-it:free".to_owned(),
    ]);
    let inventory: serde_json::Value = serde_json::from_str(include_str!(
        "../../squad-agents/src/catalog/builtin-models.json"
    ))
    .unwrap();
    let hints: serde_json::Value = serde_json::from_str(include_str!(
        "../../squad-agents/src/catalog/builtin-catalog.json"
    ))
    .unwrap();
    let eligible = inventory["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|model| {
            squad_protocol::pricing_is_free(&model["pricing"])
                && hints["models"][model["id"].as_str().unwrap()]["hidden"] != true
        })
        .map(|model| model["id"].as_str().unwrap().to_owned())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        eligible, expected_free,
        "the expanded synthetic All free selection must have an explicit reviewed physical-ID set"
    );
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_REVIEW_STATE", channel.to_str().unwrap()),
        ],
        80,
        24,
    );
    pty.wait_for("key wizard", |s| s.contains("Creating a key is free"));
    pty.send(b"fixture-key\r");
    finish_recognized_populated_setup_key_check(&mut pty);
    pty.wait_for("paid scan consent", |s| {
        s.contains("Free scan: $0.00")
            && s.contains("Optional paid scan (billed)")
            && s.contains("No paid model is called unless you choose a.")
    });
    assert!(server.ping_requests().is_empty());
    pty.send(b"\x03");
    pty.wait_for("unsaved consent confirmation", |s| {
        s.contains("Continue setup")
    });
    pty.send(b"\r");
    pty.wait_for("consent restored", |s| {
        s.contains("Optional paid scan (billed)")
    });
    assert!(server.ping_requests().is_empty());
    onramp_capture("paid-scan-consent-80x24", &pty);
    pty.send(b"\x1bOP");
    pty.wait_for("shared consent help", |s| {
        s.contains("Approve a model scan") && s.contains("Tab index")
    });
    pty.send(b"\t");
    pty.wait_for("consent help index", |s| s.contains("Tab reader"));
    onramp_capture("scan-help-index-80x24", &pty);
    pty.send(b"\t");
    pty.wait_for("consent help reader", |s| s.contains("Tab index"));
    pty.send(b"g");
    pty.wait_for("consent help globals", |s| s.contains("Room key reference"));
    onramp_capture("scan-help-globals-80x24", &pty);
    pty.send(b"g/trace");
    pty.wait_for("consent help search", |s| {
        s.contains("Type to search") && s.contains("Trace")
    });
    pty.send(b"\r");
    pty.wait_for("mode topic during setup", |s| {
        s.contains("Trace mode") && s.contains("Tab index") && !s.contains("Type to search")
    });
    assert!(!pty.contents().contains("Enter insert example"));
    pty.send(b"\x1b");
    pty.wait_for("consent restored after browsing", |s| {
        s.contains("Optional paid scan (billed)") && !s.contains("Trace mode")
    });
    assert!(
        server.ping_requests().is_empty(),
        "Browsing help must not approve a scan"
    );
    pty.send(b"a");
    pty.wait_for("paid candidates", |s| {
        s.contains("Choose models") && s.contains("PAID")
    });
    assert!(
        pty.contents()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains("Paid preset: Mid-price"),
        "a paid scan must initially preselect the explicit Mid-price preset"
    );
    // Paid scanning and paid chat selection are separate choices. Retain this
    // test's original free-room contract explicitly under the new Mid preset.
    pty.send(b"f");
    pty.wait_for("free-only default selection", |s| {
        s.contains("8 ticked.") && s.contains("tick up to 12")
    });
    assert_eq!(
        review_latest(&channel)["checked"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|checked| checked.as_bool() == Some(true))
            .count(),
        expected_free.len(),
        "count every selected row, including free models above the visible paid rows"
    );
    onramp_capture("paid-default-free-only-80x24", &pty);
    let probes_before_retry = server.probe_requests().len();
    pty.send(b"r");
    pty.wait_for("retry paid-scan approval", |s| {
        s.contains("Optional paid scan (billed)")
            && s.contains("No paid model is called unless you choose a.")
    });
    assert_eq!(
        server.probe_requests().len(),
        probes_before_retry,
        "retry waits for renewed consent"
    );
    pty.send(b"a");
    pty.wait_for(
        "paid retry scan completed before explicit free choice",
        |s| s.contains("Choose models") && server.probe_requests().len() == 2 * probes_before_retry,
    );
    pty.send(b"f");
    pty.wait_for("fresh readiness after explicit retry", |s| {
        s.contains("8 ticked.") && server.probe_requests().len() == 2 * probes_before_retry
    });
    assert_eq!(
        review_latest(&channel)["checked"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|checked| checked.as_bool() == Some(true))
            .count(),
        expected_free.len(),
        "count every selected row, including free models above the visible paid rows"
    );
    // Enter on the untouched default must work; no unticking workaround.
    pty.send(b"\r");
    pty.wait_for("free room after approved paid scan", |s| {
        s.contains("FREE:") && s.contains("Input")
    });
    let saved = std::fs::read_to_string(wizard_config_path(root.path())).unwrap();
    assert_eq!(
        saved
            .lines()
            .filter(|l| l.starts_with("SQUAD_MODEL_"))
            .count(),
        expected_free.len()
    );
    let saved_ids = saved
        .lines()
        .filter(|line| line.starts_with("SQUAD_MODEL_"))
        .map(|line| line.split_once('=').unwrap().1.to_owned())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        saved_ids, expected_free,
        "saving the explicit free fallback must preserve every reviewed physical ID and no paid member"
    );
    assert!(
        saved
            .lines()
            .filter(|l| l.starts_with("SQUAD_MODEL_"))
            .all(|l| l.ends_with(":free")),
        "Enter alone must never save a paid chat model"
    );
    let session = squad_cli::sessions::select(&root.path().join("data"), Some(""), false).unwrap();
    let db = rusqlite::Connection::open(session.data_dir.join("squad.db")).unwrap();
    let paid: i64 = db
        .query_row("SELECT SUM(spent_micros) FROM spend_daily", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert!(
        paid > 0,
        "approved paid scans remain in this room's spend totals"
    );
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    let fresh = tempfile::tempdir().unwrap();
    let mut quit = Pty::spawn_sized(
        fresh.path(),
        None,
        &[("OPENROUTER_BASE_URL", &server.base_url)],
        140,
        42,
    );
    quit.wait_for("key", |s| s.contains("Creating a key is free"));
    quit.send(b"fixture-key\r");
    finish_recognized_populated_setup_key_check(&mut quit);
    quit.wait_for("consent", |s| {
        s.contains("Optional paid scan (billed)")
            && s.contains("No paid model is called unless you choose a.")
    });
    quit.send(b"q");
    quit.wait_for("consent back to key", |s| s.contains("OpenRouter key"));
    quit.send(b"\x1b");
    quit.wait_for("quit choices at setup root", |s| {
        s.contains("Continue setup")
    });
    quit.send(b"q");
    assert_eq!(quit.wait_exit().exit_code(), 0);
    assert!(quit.contents().contains("No setup changes were saved."));
    assert!(!wizard_config_path(fresh.path()).exists());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn startup_ping_recovery_cases_at_both_sizes() {
    if pty_deadline::run_test("startup_ping_recovery_cases_at_both_sizes") {
        return;
    }
    for (scenario, reason, theme, can_continue) in [
        ("ping-member-failed", "not found", "dark", true),
        ("ping-rate-limited", "rate limited", "light", true),
        ("ping-timeout-response", "timed out", "mono", true),
        ("wizard-all-fail", "not found", "dark", false),
    ] {
        for (width, height) in [(80, 24), (140, 42)] {
            let server = onramp_provider::OfflineServer::start(scenario, 0, 0)
                .await
                .unwrap();
            let root = tempfile::tempdir().unwrap();
            let mut owned = server
                .environment()
                .lines()
                .filter_map(|s| s.strip_prefix("export ")?.split_once('='))
                .map(|(k, v)| (k.to_owned(), v.trim_matches('\'').to_owned()))
                .collect::<Vec<_>>();
            owned.extend([
                ("SQUAD_PING".into(), "on".into()),
                ("SQUAD_THEME".into(), theme.into()),
            ]);
            let extra = owned
                .iter()
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .collect::<Vec<_>>();
            let mut pty = Pty::spawn_sized(root.path(), None, &extra, width, height);
            pty.wait_for("ping recovery", |s| {
                s.contains("Model check needs attention")
                    && s.contains(reason)
                    && s.contains("r Retry")
                    && s.contains("q Quit")
            });
            let text = pty.contents();
            let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
            assert_eq!(server.ping_requests().len(), 8, "every model was checked");
            if can_continue {
                assert!(
                    flat.contains("7 models answered; 1 did not."),
                    "only the fixture's selected member may fail: {flat}"
                );
            }
            assert_eq!(
                flat.contains("c Continue without the failed ones"),
                can_continue
            );
            assert!(flat.contains("> Enter/r Retry the check") && flat.contains("q Quit"));
            assert!(flat.contains("m Choose different models"));
            if !can_continue {
                assert!(flat.contains("0 models answered"));
            }
            onramp_capture(&format!("{scenario}-{width}x{height}-{theme}"), &pty);
            if width == 80 {
                guided_pty::capture(&pty, &format!("startup-recovery-{scenario}"));
            }
            pty.send(b"\x1b");
            pty.wait_for("Esc keeps startup recovery open", |s| {
                s.contains("Model check needs attention") && s.contains("q Quit")
            });
            assert!(pty.child.try_wait().unwrap().is_none());
            if scenario == "ping-member-failed" {
                pty.send(b"c");
                pty.wait_for("explicit continue without failed member", |s| {
                    s.contains("Input") && !s.contains("Model check needs attention")
                });
                pty.send(b"\x03");
                assert_eq!(pty.wait_exit().exit_code(), 0);
            } else {
                pty.send(b"q");
                assert_eq!(pty.wait_exit().exit_code(), 0);
                assert!(pty.contents().contains("Your saved settings were kept."));
            }
            assert!(pty.cooked());
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn setup_command_with_a_valid_key_opens_the_picker_then_the_room() {
    if pty_deadline::run_test("setup_command_with_a_valid_key_opens_the_picker_then_the_room") {
        return;
    }
    let server = onramp_provider::OfflineServer::start("wizard-free", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("SQUAD_PTY_COMMAND", "setup"),
        ],
        80,
        24,
    );
    finish_recognized_free_scan_to_picker(&mut pty);
    pty.wait_for("CLI model picker", |s| {
        s.contains("Choose models") && s.contains("FREE")
    });
    pty.send(b"\r");
    pty.wait_for("room after squad setup", |s| {
        s.contains("FREE:") && s.contains("Input")
    });
    // The judge is one of the eight advertised free models. Scan each model
    // once, and reuse those passes when the selected room starts.
    let requests = server.ping_requests();
    assert_eq!(requests.len(), 8);
    assert_eq!(
        requests
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        8
    );
    onramp_capture("setup-command-room-80x24", &pty);
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert!(pty.cooked());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn default_roster_upgrade_notice_stays_visible_before_any_provider_call() {
    if pty_deadline::run_test(
        "default_roster_upgrade_notice_stays_visible_before_any_provider_call",
    ) {
        return;
    }
    let server = provider(vec![]).await;
    let root = tempfile::tempdir().unwrap();
    // This existing profile explicitly saved the shipped roster. A truly
    // fresh or key-only profile must take the separately tested setup path.
    let settings = wizard_config_path(root.path());
    std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
    let saved_roster = squad_protocol::config::DEFAULT_MODELS
        .iter()
        .map(|(nick, model)| format!("SQUAD_MODEL_{nick}={model}\n"))
        .collect::<String>();
    std::fs::write(&settings, saved_roster).unwrap();
    let base = server.base_url();
    let mut pty = Pty::spawn(
        root.path(),
        None,
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", &base),
        ],
    );
    const EXPECTED: [&str; 7] = [
        "up to $0.02 per request",
        "$3.00/M",
        "$15.00/M",
        "@all",
        "remove",
        "SQUAD_MODEL_CLAUDE",
        "Enter to continue",
    ];
    // The frame arrives in pieces: wait for the whole notice, not just its first line.
    pty.wait_for("the default roster upgrade notice", |s| {
        s.contains(&format!(
            "Squad {} default roster",
            env!("CARGO_PKG_VERSION")
        )) && EXPECTED.iter().all(|e| s.contains(e))
    });
    let screen = pty.contents();
    for expected in EXPECTED {
        assert!(screen.contains(expected), "{expected}: {screen}");
    }
    assert!(server.captured_bodies().await.is_empty());
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 130);
    assert_restored(&pty);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_switch_then_models_keeps_destination_and_scan_ledger() {
    if pty_deadline::run_test("session_switch_then_models_keeps_destination_and_scan_ledger") {
        return;
    }
    let server = onramp_provider::OfflineServer::start("wizard-free", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(
        root.path(),
        None,
        &[
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_PING", "force"),
            ("SQUAD_FX", "off"),
            ("SQUAD_THEME", "dark"),
        ],
    );
    pty.wait_for("key wizard", |s| s.contains("Creating a key is free"));
    pty.send(b"fixture-key\r");
    pty.wait_for("initial picker", |s| s.contains("Choose models"));
    pty.send(b"\r");
    let attempts = |dir: &Path| -> rusqlite::Result<i64> {
        rusqlite::Connection::open_with_flags(
            dir.join("squad.db"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )?
        .query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))
    };
    let source = session_dir(root.path());
    pty.wait_for("initial room with opened store", |s| {
        s.contains("Input") && s.contains("FREE:") && attempts(&source).is_ok()
    });
    let destination = squad_cli::sessions::select(&root.path().join("data"), None, true).unwrap();
    drop(squad_store::open(destination.data_dir.join("squad.db")).unwrap());
    pty.send(b"/sessions\r");
    pty.wait_for("session picker", |s| s.contains(&destination.id[..8]));
    pty.send(b"\r");
    // The empty destination has no application schema until navigation opens
    // its room. Input and a cleared picker footer can precede that open during
    // a partial terminal redraw. A read-only query must succeed before sampling
    // the ledger; it must never create an empty database on a premature read.
    pty.wait_for("destination room with opened store", |s| {
        s.contains("Input")
            && !s.contains("Enter switch")
            && attempts(&destination.data_dir).is_ok()
    });
    assert_eq!(session_dir(root.path()), destination.data_dir);
    let source_before = attempts(&source).unwrap();
    let destination_before = attempts(&destination.data_dir).unwrap();
    pty.send(b"/models\r");
    pty.wait_for("destination picker", |s| s.contains("Choose models"));
    assert!(
        attempts(&destination.data_dir).unwrap() > destination_before,
        "scan must use destination ledger"
    );
    assert_eq!(
        attempts(&source).unwrap(),
        source_before,
        "source ledger must stay unchanged"
    );
    pty.send(b"q");
    pty.wait_for("destination after cancel", |s| {
        s.contains("Input") && !s.contains("Enter switch")
    });
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert!(String::from_utf8_lossy(&pty.raw()).contains(&format!(
        "Resume this session: squad -r {}",
        &destination.id[..8]
    )));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn foreground_browser_opener_does_not_block_wizard_quit() {
    if pty_deadline::run_test("foreground_browser_opener_does_not_block_wizard_quit") {
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let bin = root.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let pidfile = root.path().join("opener.pid");
    let opener = bin.join(if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    });
    std::fs::write(
        &opener,
        format!(
            "#!/bin/sh\necho $$ > '{}'\nexec /bin/sleep 600\n",
            pidfile.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&opener, std::fs::Permissions::from_mode(0o700)).unwrap();
    struct OpenerCleanup(std::path::PathBuf);
    impl Drop for OpenerCleanup {
        fn drop(&mut self) {
            if let Ok(pid) = std::fs::read_to_string(&self.0) {
                let _ = std::process::Command::new("/bin/kill")
                    .args(["-TERM", pid.trim()])
                    .status();
            }
        }
    }
    let _cleanup = OpenerCleanup(pidfile.clone());
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let mut pty = Pty::spawn(
        root.path(),
        None,
        &[("DISPLAY", ":fixture"), ("PATH", &path)],
    );
    pty.wait_for("key step", |s| s.contains("Creating a key is free"));
    pty.send(b"\x1bo");
    pty.wait_for("nonblocking opener", |s| {
        s.contains("Opening key page. Or copy:")
    });
    pty.send(b"\x1bOP");
    pty.wait_for("responsive help", |s| {
        s.contains("OpenRouter key") && s.contains("What can I do here?")
    });
    squad_test_support::timeout(Duration::from_secs(5), "pty.rs::opener_pidfile", async {
        while !pidfile.exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    pty.send(b"q");
    pty.wait_for("help closes to the unchanged key step", |screen| {
        screen.contains("Opening key page. Or copy:") && !screen.contains("What can I do here?")
    });
    assert!(!pty.cooked(), "closing help must retain the setup terminal");
    pty.send(b"\x1b");
    pty.wait_for("explicit setup exit choices", |screen| {
        screen.contains("Continue setup") && screen.contains("Quit setup?")
    });
    pty.send(b"q");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert!(
        pty.contents()
            .contains("Run squad again when you are ready.")
    );
    assert!(pty.cooked());
    assert!(pidfile.exists());
    assert!(!wizard_config_path(root.path()).exists());
}

#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod guided_offline;
#[path = "support/guided_pty.rs"]
mod guided_pty;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn keyboard_contract_interrupt_retains_completed_sibling_output() {
    if pty_deadline::run_test("keyboard_contract_interrupt_retains_completed_sibling_output") {
        return;
    }
    let server = provider(vec![
        fake_openrouter::streaming("Retained fixture output", "stop"),
        fake_openrouter::delayed(Duration::from_secs(120)),
    ])
    .await;
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn_sized(root.path(), Some(&server), &[], 80, 24);
    pty.wait_for("room", ready_screen);
    pty.send(b"@all hello\r");
    pty.wait_for("completed sibling", |s| {
        s.contains("Retained fixture output")
    });
    pty.send(b"\x03");
    pty.wait_for("unfinished sibling cancelled", |_| {
        work_statuses(root.path())
            .iter()
            .any(|(_, status)| status == "cancelled")
    });
    assert!(pty.child.try_wait().unwrap().is_none());
    pty.wait_for("partial output retained and cancellation settled", |s| {
        s.contains("Retained fixture output") && s.contains("Ctrl+C quit")
    });
    guided_pty::capture(&pty, "cancelled-reply-partial-output");
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}

#[test]
fn keyboard_contract_setup_root_routes_and_terminal_restoration() {
    if pty_deadline::run_test("keyboard_contract_setup_root_routes_and_terminal_restoration") {
        return;
    }
    for (name, bytes) in [
        ("escape", b"\x1b".as_slice()),
        ("letter-q", b"q"),
        ("interrupt", b"\x03"),
        ("question", b"?"),
        ("function-help", b"\x1bOP"),
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn_sized(root.path(), None, &[], 80, 24);
        pty.wait_for("setup root", |s| s.contains("Creating a key is free"));
        pty.send(bytes);
        match name {
            "escape" => {
                pty.wait_for("safe setup quit choices", |s| {
                    s.contains("Continue setup") && s.contains("Quit setup")
                });
                pty.send(b"\r");
                pty.wait_for("setup kept", |s| s.contains("Key: paste it here"));
                assert!(pty.child.try_wait().unwrap().is_none());
                pty.send(b"q");
            }
            "letter-q" => {
                pty.wait_for("q is literal masked text in an empty field", |s| {
                    s.contains('•')
                });
                assert!(pty.child.try_wait().unwrap().is_none());
            }
            "question" => {
                pty.wait_for("question is literal masked text", |s| s.contains('•'));
                assert!(!pty.contents().contains("Paste your key, then press Enter"));
                pty.send(b"q");
                pty.wait_for("q remains literal inside key entry", |s| s.contains("••"));
                assert!(pty.child.try_wait().unwrap().is_none());
                pty.send(b"\x1b");
                pty.wait_for("explicit discard choices", |s| s.contains("Continue setup"));
                pty.send(b"q");
            }
            "function-help" => {
                pty.wait_for("F1 setup help", |s| {
                    s.contains("OpenRouter key") && s.contains("What can I do here?")
                });
                pty.send(b"q");
                pty.wait_for("help closes without quitting setup", |s| {
                    s.contains("Creating a key is free") && !s.contains("What can I do here?")
                });
                assert!(pty.child.try_wait().unwrap().is_none());
                pty.send(b"q");
            }
            _ => (),
        }
        if matches!(name, "escape" | "function-help" | "letter-q") {
            pty.wait_for("letter entry keeps setup open", |s| s.contains('•'));
            assert!(pty.child.try_wait().unwrap().is_none());
            pty.send(b"\x1b");
            pty.wait_for("labelled quit choices", |s| s.contains("Continue setup"));
            if name == "function-help" {
                pty.send(b"\x1bOP");
                pty.wait_for("quit help above setup choices", |s| {
                    s.contains("Help never chooses either option")
                });
                for input in [b"y".as_slice(), b"n", b"\r", b"a"] {
                    pty.send(input);
                    pty.wait_for("help retains setup choices", |s| {
                        s.contains("Help never chooses either option")
                    });
                    assert!(pty.child.try_wait().unwrap().is_none());
                }
                pty.send(b"\x1b");
                pty.wait_for("same setup choice after help", |s| {
                    s.contains("> 1. [n] Continue setup")
                });
            }
            pty.send(b"q");
        }
        assert_eq!(
            pty.wait_exit().exit_code(),
            if name == "interrupt" { 130 } else { 0 },
            "{name}"
        );
        assert_restored(&pty);
        assert!(!wizard_config_path(root.path()).exists());
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn help_setup_key_and_picker_restore_exact_input_and_selection() {
    if pty_deadline::run_test("help_setup_key_and_picker_restore_exact_input_and_selection") {
        return;
    }
    for (width, height) in [(80, 24), (140, 42)] {
        let server = onramp_provider::OfflineServer::start("wizard-free", 0, 0)
            .await
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn_sized(
            root.path(),
            None,
            &[
                ("OPENROUTER_BASE_URL", &server.base_url),
                ("SQUAD_FX", "off"),
            ],
            width,
            height,
        );
        pty.wait_for("key entry", |screen| {
            screen.contains("Creating a key is free")
        });
        pty.send(b"fixture-");
        pty.wait_for("masked partial key", |screen| {
            screen.contains("Key:") && screen.contains('•')
        });
        pty.send(b"\x1bOP");
        pty.wait_for("key help", |screen| {
            screen.contains("What can I do here?") && screen.contains("OpenRouter key")
        });
        onramp_capture(&format!("help-key-{width}x{height}"), &pty);
        let secret = "sk-or-fixture-private-paste-only";
        pty.send(format!("\x1b[200~{secret}\x1b[201~").as_bytes());
        pty.wait_for("key help refuses private paste", |screen| {
            screen.contains("Paste blocked in help")
        });
        assert!(!pty.contents().contains(secret));
        assert!(!String::from_utf8_lossy(&pty.raw()).contains(secret));
        pty.send(b"\x1bOP");
        pty.wait_for("key entry restored", |screen| {
            !screen.contains("What can I do here?") && screen.contains("Creating a key is free")
        });
        // Successful validation proves neither help search nor navigation altered
        // the partial credential: the fixture accepts only this synthetic value.
        pty.send(b"key\r");
        pty.wait_for("model selection", |screen| {
            let text = screen.split_whitespace().collect::<Vec<_>>().join(" ");
            screen.contains("Choose models")
                && screen.contains("FREE")
                && screen.contains("need credits")
                && text.contains("> [x] super")
                && text.contains("super OpenRouter ID:")
        });
        let before_move = pty.contents();
        let initial = before_move.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(initial.contains("> [x] super") && initial.contains("super OpenRouter ID:"));
        pty.send(b"\x1b[B");
        pty.wait_for("highlighted model", |screen| {
            let text = screen.split_whitespace().collect::<Vec<_>>().join(" ");
            screen != before_move
                && text.contains("> [x] ultra")
                && text.contains("ultra OpenRouter ID:")
        });
        let before = pty.contents();
        let requests = server.ping_requests().len();
        pty.send(b"\x1bOP");
        pty.wait_for("picker help", |screen| {
            screen.contains("What can I do here?") && screen.contains("Highlighted member")
        });
        onramp_capture(&format!("help-picker-{width}x{height}"), &pty);
        pty.send(b"r\x1b[B\x1bOP");
        pty.wait_for("same picker after help", |screen| screen == before);
        assert_eq!(
            server.ping_requests().len(),
            requests,
            "help must not rescan or spend"
        );
        pty.send(b"q");
        pty.wait_for("picker back retains key entry", |s| {
            s.contains("Creating a key is free")
        });
        assert!(pty.child.try_wait().unwrap().is_none());
        pty.send(b"\x1b");
        pty.wait_for("explicit setup exit choices", |s| {
            s.contains("Continue setup") && s.contains("Quit setup")
        });
        pty.send(b"q");
        assert_eq!(pty.wait_exit().exit_code(), 0);
        assert!(pty.cooked());
        assert!(!wizard_config_path(root.path()).exists());
        assert!(!String::from_utf8_lossy(&pty.raw()).contains("fixture-key"));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn startup_picker_back_returns_to_recovery_instead_of_exiting() {
    if pty_deadline::run_test("startup_picker_back_returns_to_recovery_instead_of_exiting") {
        return;
    }
    let server = onramp_provider::OfflineServer::start("ping-member-failed", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut owned = server
        .environment()
        .lines()
        .filter_map(|s| s.strip_prefix("export ")?.split_once('='))
        .map(|(k, v)| (k.to_owned(), v.trim_matches('\'').to_owned()))
        .collect::<Vec<_>>();
    owned.push(("SQUAD_PING".into(), "on".into()));
    let extra = owned
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect::<Vec<_>>();
    let mut pty = Pty::spawn_sized(root.path(), None, &extra, 80, 24);
    pty.wait_for("startup recovery", |s| {
        s.contains("Model check needs attention")
    });
    pty.send(b"m");
    pty.wait_for("startup failed-model picker", |s| {
        s.contains("No models answered") && s.contains("Esc Back to change key")
    });
    pty.send(b"\x1b");
    pty.wait_for("picker returns to startup recovery", |s| {
        s.contains("Model check needs attention")
            && s.contains("q Quit")
            && s.contains("0 models answered; 8 did not.")
            && s.contains("Paid models were not checked")
    });
    assert!(pty.child.try_wait().unwrap().is_none());
    guided_pty::capture(&pty, "startup-recovery-after-picker-back");
    pty.send(b"q");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn key_validation_finishes_inside_help_without_dismissing_the_answer() {
    if pty_deadline::run_test("key_validation_finishes_inside_help_without_dismissing_the_answer") {
        return;
    }
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path},
    };
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/key"))
        .respond_with(ResponseTemplate::new(401).set_delay(Duration::from_secs(1)))
        .expect(1)
        .mount(&server)
        .await;
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(
        root.path(),
        None,
        &[
            ("OPENROUTER_BASE_URL", &format!("{}/api/v1", server.uri())),
            ("SQUAD_FX", "off"),
        ],
    );
    pty.wait_for("key entry", |screen| {
        screen.contains("Creating a key is free")
    });
    pty.send(b"fixture-key\r");
    pty.wait_for("key check", |screen| {
        screen.contains("Checking your key with OpenRouter")
    });
    pty.send(b"\x1bOP");
    pty.wait_for("validation help", |screen| {
        screen.contains("Checking your key") && screen.contains("What can I do here?")
    });
    let secret = "sk-or-fixture-validation-paste-only";
    pty.send(format!("\x1b[200~{secret}\x1b[201~").as_bytes());
    pty.wait_for("key-check help refuses private paste", |screen| {
        screen.contains("Paste blocked in help")
    });
    assert!(!pty.contents().contains(secret));
    assert!(!String::from_utf8_lossy(&pty.raw()).contains(secret));
    pty.wait_for("specific completed failure stays in help", |screen| {
        screen.contains("Key rejected") && screen.contains("Close help to return to key entry")
    });
    onramp_capture("help-key-rejection-80x24", &pty);
    assert!(pty.contents().contains("What can I do here?"));
    pty.send(b"\x1bOP");
    pty.wait_for("key repair restored", |screen| {
        screen.contains("Key rejected") && !screen.contains("What can I do here?")
    });
    pty.send(b"\x1b");
    pty.wait_for("safe exit after key repair", |s| {
        s.contains("Continue setup") && s.contains("Quit setup")
    });
    assert!(pty.child.try_wait().unwrap().is_none());
    pty.send(b"q");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert!(pty.cooked());
    assert!(!wizard_config_path(root.path()).exists());
    assert!(!String::from_utf8_lossy(&pty.raw()).contains("fixture-key"));
}

fn review_latest(path: &Path) -> serde_json::Value {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .next_back()
        .map(|record| record["state"].clone())
        .unwrap_or(serde_json::Value::Null)
}
fn review_frame_latest(path: &Path) -> serde_json::Value {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .next_back()
        .unwrap_or(serde_json::Value::Null)
}

fn live_help_contract(
    pty: &mut Pty,
    channel: &Path,
    topic: &str,
    title: &str,
    key: &[u8],
) -> String {
    live_help_contract_at(pty, channel, topic, title, key, None)
}

fn live_help_contract_at(
    pty: &mut Pty,
    channel: &Path,
    topic: &str,
    title: &str,
    key: &[u8],
    frames: Option<&Path>,
) -> String {
    let observed = || {
        frames.map_or_else(
            || review_latest(channel),
            |path| review_frame_latest(path)["structural_state"].clone(),
        )
    };
    let draw = || {
        frames.map_or(0, |path| {
            review_frame_latest(path)["draw"].as_u64().unwrap_or(0)
        })
    };
    if frames.is_some() {
        pty.wait_for("completed origin frame matches structural state", |_| {
            draw() > 0 && observed() == review_latest(channel)
        });
    }
    let before = observed();
    let before_draw = draw();
    pty.send(key);
    pty.wait_for("specific live help title", |screen| {
        screen.contains(title)
            && screen.contains("What can I do here?")
            && !observed()["help"].is_null()
            && (frames.is_none() || draw() > before_draw)
    });
    let open = observed();
    let open_draw = draw();
    assert_eq!(
        open["help"]["topic"], topic,
        "review channel must name the rendered topic: {open}"
    );
    let rendered = pty.contents();
    onramp_capture(&format!("r8-help-{topic}-80x24"), pty);
    pty.send(b"\x1b");
    pty.wait_for("help closed to originating surface", |_| {
        observed()["help"].is_null() && (frames.is_none() || draw() > open_draw)
    });
    assert_eq!(
        observed(),
        before,
        "help must preserve the entire structural origin"
    );
    rendered
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn help_coverage_live_topics_and_origin_roundtrip() {
    if pty_deadline::run_test("help_coverage_live_topics_and_origin_roundtrip") {
        return;
    }
    let server = guided_offline::OfflineServer::start("happy", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let channel = root.path().join("review.jsonl");
    let channel_arg = channel.to_str().unwrap();
    let mut environment = guided_pty::environment(&server.base_url);
    environment.push(("SQUAD_REVIEW_STATE", channel_arg));
    let mut pty = Pty::spawn_sized(root.path(), None, &environment, 80, 24);
    pty.wait_for("guided root", |s| s.contains("What are you here to do?"));
    live_help_contract(&mut pty, &channel, "guided-start", "Choose a task", b"?");
    live_help_contract(
        &mut pty,
        &channel,
        "guided-start",
        "Choose a task",
        b"\x1bOP",
    );
    for door in [
        squad_tui::guided::Door::Build,
        squad_tui::guided::Door::Break,
    ] {
        pty.send(if door == squad_tui::guided::Door::Build {
            b"p"
        } else {
            b"b"
        });
        pty.wait_for("mode menu", |_| {
            review_latest(&channel)["id"] == "wizard.modes"
        });
        let (topic, title) = if door == squad_tui::guided::Door::Build {
            ("guided-build", "Choose how to build")
        } else {
            ("guided-break", "Choose how to review")
        };
        live_help_contract(&mut pty, &channel, topic, title, b"\x1bOP");
        live_help_contract(&mut pty, &channel, topic, title, b"?");
        for (index, (mode, _)) in squad_tui::guided::modes(door).iter().enumerate() {
            for _ in 0..32 {
                let selected = review_latest(&channel)["selected"].as_u64().unwrap() as usize;
                if selected == index {
                    break;
                }
                pty.send(if selected > index {
                    b"\x1b[A"
                } else {
                    b"\x1b[B"
                });
                pty.wait_for("mode selection moved", |_| {
                    review_latest(&channel)["selected"].as_u64() != Some(selected as u64)
                });
            }
            assert_eq!(review_latest(&channel)["selected"], index);
            pty.send(b"\r");
            pty.wait_for("mode material", |_| {
                review_latest(&channel)["mode"] == *mode
                    && review_latest(&channel)["id"] == "wizard.input"
            });
            let context = squad_tui::help::HelpContext::ALL
                .iter()
                .copied()
                .find(|context| squad_tui::help::topic(*context).id == mode.trim_start_matches('$'))
                .expect("each mode has an independently named topic");
            let page = squad_tui::help::topic(context);
            live_help_contract(&mut pty, &channel, page.id, page.title, b"\x1bOP");
            let length = review_latest(&channel)["input_length"].as_u64().unwrap();
            assert!(
                !pty.contents().contains("F1/?"),
                "text fields advertise F1 only"
            );
            pty.send(b"?");
            pty.wait_for("literal question mark", |_| {
                review_latest(&channel)["input_length"] == length + 1
            });
            assert!(review_latest(&channel)["help"].is_null());
            pty.send(b"Material\r");
            pty.wait_for("participants", |_| {
                review_latest(&channel)["id"] == "wizard.participants"
            });
            live_help_contract(
                &mut pty,
                &channel,
                "guided-participants",
                "Choose who takes part",
                b"\x1bOP",
            );
            let length = review_latest(&channel)["input_length"].as_u64().unwrap();
            assert!(
                !pty.contents().contains("F1/?"),
                "participant fields advertise F1 only"
            );
            pty.send(b"?");
            pty.wait_for("literal participant question mark", |_| {
                review_latest(&channel)["input_length"] == length + 1
            });
            assert!(review_latest(&channel)["help"].is_null());
            pty.send(b"\x1b");
            pty.wait_for("back to material", |_| {
                review_latest(&channel)["id"] == "wizard.input"
            });
            pty.send(b"\x1b");
            pty.wait_for("back to modes", |_| {
                review_latest(&channel)["id"] == "wizard.modes"
            });
        }
        pty.send(b"\x1b");
        pty.wait_for("back to root", |_| {
            review_latest(&channel)["id"] == "wizard.start"
        });
    }
    pty.send(b"c");
    pty.wait_for("chat composer", |_| {
        review_latest(&channel)["id"] == "room.ready"
    });
    pty.send(b"\x15/theme\r");
    pty.wait_for("theme picker", |_| {
        review_latest(&channel)["id"] == "theme.picker"
    });
    let selected = review_latest(&channel)["theme_selected"].clone();
    pty.send(b"\x1b[B");
    pty.wait_for("theme preview moved", |_| {
        review_latest(&channel)["theme_selected"] != selected
    });
    live_help_contract(
        &mut pty,
        &channel,
        "theme-picker",
        "Choose a theme",
        b"\x1bOP",
    );
    pty.send(b"\x1b");
    pty.wait_for("theme closed", |_| {
        review_latest(&channel)["id"] == "room.ready"
    });
    pty.send(b"\x10");
    pty.wait_for("palette", |_| review_latest(&channel)["id"] == "palette");
    pty.send(b"help");
    pty.wait_for("palette filter", |_| {
        review_latest(&channel)["palette_filter_length"] == 4
    });
    live_help_contract(&mut pty, &channel, "palette", "Command palette", b"\x1bOP");
    pty.send(b"\x1b");
    pty.wait_for("palette closed", |_| {
        review_latest(&channel)["id"] == "room.ready"
    });
    pty.send(b"\x1b[18~");
    pty.wait_for("status details", |_| {
        review_latest(&channel)["id"] == "details.status"
    });
    live_help_contract(
        &mut pty,
        &channel,
        "status-details",
        "Status details",
        b"\x1bOP",
    );
    pty.send(b"\x1b");
    pty.wait_for("details closed", |_| {
        review_latest(&channel)["id"] == "room.ready"
    });
    pty.master
        .as_ref()
        .unwrap()
        .resize(PtySize {
            rows: 23,
            cols: 79,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    pty.screen.lock().unwrap().screen_mut().set_size(
        std::num::NonZeroU16::new(23).unwrap(),
        std::num::NonZeroU16::new(79).unwrap(),
    );
    pty.wait_for("small terminal", |_| {
        review_latest(&channel)["id"] == "terminal.small"
    });
    live_help_contract(
        &mut pty,
        &channel,
        "toosmall",
        "Terminal too small",
        b"\x1bOP",
    );
    pty.send(b"\x03y");
    assert_eq!(pty.wait_exit().exit_code(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn help_coverage_live_setup_topics_and_origin_roundtrip() {
    if pty_deadline::run_test("help_coverage_live_setup_topics_and_origin_roundtrip") {
        return;
    }
    let server = onramp_provider::OfflineServer::start("wizard-paid", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let channel = root.path().join("review.jsonl");
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_REVIEW_STATE", channel.to_str().unwrap()),
            ("SQUAD_FX", "off"),
        ],
        80,
        24,
    );
    pty.wait_for("setup key", |_| {
        review_latest(&channel)["id"] == "setup.key"
    });
    pty.send(b"?");
    pty.wait_for("literal question mark in key", |_| {
        review_latest(&channel)["input_length"] == 1
    });
    assert!(review_latest(&channel)["help"].is_null());
    assert!(!pty.contents().contains("F1/?"));
    live_help_contract(&mut pty, &channel, "setup-key", "OpenRouter key", b"\x1bOP");
    pty.send(b"\x7ffixture-key\r");
    finish_recognized_populated_setup_key_check(&mut pty);
    pty.wait_for("scan consent", |_| {
        review_latest(&channel)["id"] == "setup.consent"
    });
    live_help_contract(
        &mut pty,
        &channel,
        "scan-approval",
        "Approve a model scan",
        b"?",
    );
    assert!(
        server.ping_requests().is_empty(),
        "help never approves a scan"
    );
    pty.send(b"a");
    pty.wait_for("model roster", |_| {
        review_latest(&channel)["id"] == "setup.picker"
    });
    let before_move = review_latest(&channel);
    let selected = before_move["selected"].as_u64().unwrap();
    pty.send(b"\x1b[B");
    pty.wait_for("roster selection", |_| {
        let current = review_latest(&channel);
        current["id"] == "setup.picker" && current["selected"] == selected + 1
    });
    assert_eq!(
        review_latest(&channel)["checked"],
        before_move["checked"],
        "moving from the Mid preset must preserve its checked models"
    );
    live_help_contract(&mut pty, &channel, "models", "Choose models", b"\x1bOP");
    pty.send(b"\x03");
    pty.wait_for("quit setup confirmation", |screen| {
        screen.contains("Quit setup")
    });
    pty.send(b"q");
    assert_eq!(pty.wait_exit().exit_code(), 130);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn help_coverage_live_results_and_reader_roundtrip() {
    if pty_deadline::run_test("help_coverage_live_results_and_reader_roundtrip") {
        return;
    }
    for scenario in ["happy", "auth-401"] {
        let server = guided_offline::OfflineServer::start(scenario, 0, 0)
            .await
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        let channel = root.path().join("review.jsonl");
        let frames = root.path().join("review-frames.jsonl");
        let mut environment = guided_pty::environment(&server.base_url);
        environment.push(("SQUAD_REVIEW_STATE", channel.to_str().unwrap()));
        environment.push(("SQUAD_REVIEW_FRAMES", frames.to_str().unwrap()));
        let mut pty = Pty::spawn_sized(root.path(), None, &environment, 80, 24);
        pty.wait_for("root", |_| review_latest(&channel)["id"] == "wizard.start");
        pty.send(b"p");
        pty.wait_for("Build", |_| review_latest(&channel)["id"] == "wizard.modes");
        pty.send(b"\r");
        pty.wait_for("Tournament input", |_| {
            review_latest(&channel)["id"] == "wizard.input"
        });
        pty.send(b"Design an offline marketplace\r");
        pty.wait_for("participants", |_| {
            review_latest(&channel)["id"] == "wizard.participants"
        });
        pty.send(b"\r");
        pty.wait_for("result or first whole-chain financial review", |screen| {
            (review_latest(&channel)["id"] == "decision.ready"
                && !screen.contains("Saving result")
                && (scenario != "happy" || screen.contains("Saved to")))
                || screen.contains("Whole guided path")
        });
        if pty.contents().contains("Whole guided path") {
            let screen = pty.contents();
            let flat = screen.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                flat.contains("> 3/t/T Run the paid tournament"),
                "only a covered preselected forward review may advance: {screen}"
            );
            assert!(
                screen.contains("Cancel")
                    && screen.contains("all attempts")
                    && screen.contains("first-pass bound"),
                "the whole-chain bounds and exit must be visible"
            );
            pty.send(b"\r");
        }
        pty.wait_for("result decision", |screen| {
            review_latest(&channel)["id"] == "decision.ready"
                && !screen.contains("Saving result")
                && (scenario != "happy" || screen.contains("Saved to"))
        });
        let rendered = live_help_contract_at(
            &mut pty,
            &channel,
            "result-menu",
            "Choose the next step",
            b"\x1bOP",
            Some(&frames),
        );
        if scenario == "auth-401" {
            assert!(
                rendered.find("Check the OpenRouter key").unwrap()
                    < rendered.find("unusable output").unwrap_or(usize::MAX),
                "key repair must lead the first page"
            );
        }
        if scenario == "happy" {
            pty.send(b"v");
            pty.wait_for("result reader", |_| {
                review_latest(&channel)["id"] == "reader.ready"
            });
            live_help_contract_at(
                &mut pty,
                &channel,
                "read-result",
                "Read the result",
                b"\x1bOP",
                Some(&frames),
            );
            pty.send(b"\x1b");
            pty.wait_for("result menu restored", |_| {
                review_latest(&channel)["id"] == "decision.ready"
            });
        }
        pty.send(b"\x03y");
        assert_eq!(pty.wait_exit().exit_code(), 0);
    }
}

#[test]
fn dumb_terminal_offers_plain_setup_without_fullscreen() {
    if pty_deadline::run_test("dumb_terminal_offers_plain_setup_without_fullscreen") {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(root.path(), None, &[("TERM", "dumb")]);
    pty.wait_for("plain key decision", |screen| {
        screen.contains("Key choices")
            && screen.contains("1. Leave setup without saving (default) (recommended)")
            && screen.contains("2. Enter a hidden key")
            && screen.contains("3. Back")
            && screen.contains("4. Quit")
            && screen.trim_end().ends_with("Choice:")
    });
    pty.send(b"?\n");
    pty.wait_for("plain help", |s| s.contains("Headless commands:"));
    pty.wait_for("fresh key question after help", |screen| {
        screen.trim_end().ends_with("Choice:")
            && String::from_utf8_lossy(&pty.raw())
                .matches("Key choices")
                .count()
                >= 2
    });
    pty.send(b"\n");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    let raw = pty.raw();
    let text = String::from_utf8_lossy(&raw);
    assert!(text.contains("Squad plain mode."));
    assert!(text.contains("The key will not be echoed."));
    assert!(
        !raw.contains(&0x1b),
        "plain setup emitted an escape sequence"
    );
    assert!(!text.contains("open a terminal"));
    assert!(text.contains("squad modes"));
    assert!(text.contains("squad run plan"));
    assert!(!text.contains("\x1b[?1049h"));
    assert!(!root.path().join("data").exists());
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn c_locale_tui_draws_only_ascii_glyphs() {
    if pty_deadline::run_test("c_locale_tui_draws_only_ascii_glyphs") {
        return;
    }
    let server = provider(vec![
        fake_openrouter::streaming(
            "ASCII fixture answer",
            "stop"
        );
        2
    ])
    .await;
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(
        root.path(),
        Some(&server),
        &[
            ("LC_ALL", "C"),
            ("NO_COLOR", "any"),
            ("FORCE_COLOR", "1"),
            ("SQUAD_REDUCED_MOTION", "1"),
        ],
    );
    pty.wait_for("room", ready_screen);
    pty.send(b"@all hello\r");
    pty.wait_for("ASCII provider replies", |s| {
        s.matches("ASCII fixture answer").count() >= 2
    });
    assert!(pty.raw().is_ascii(), "non-ASCII bytes reached the terminal");
    let wire = pty.raw();
    assert_eq!(wire, squad_tui::accessibility::without_color_sgr(&wire));
    assert!(!any_colour(&pty));
    let raw = pty.raw();
    assert!(!raw.windows(2).any(|w| w == b"\xc2\xb7"));
    pty.wait_for("both replies settled before ASCII idle quit", |screen| {
        let statuses = work_statuses(root.path());
        statuses.len() == 2
            && statuses.iter().all(|(_, state)| state == "completed")
            && screen.contains("Ctrl+C quit")
    });
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert!(
        pty.raw().is_ascii(),
        "cleanup or exit hint emitted a non-ASCII glyph"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fresh_key_only_launch_opens_setup_and_enter_saves_demonstrated_free_roster_lane_frame() {
    if pty_deadline::run_test(
        "fresh_key_only_launch_opens_setup_and_enter_saves_demonstrated_free_roster_lane_frame",
    ) {
        return;
    }
    for scenario in ["wizard-free", "wizard-paid"] {
        let server = onramp_provider::OfflineServer::start(scenario, 0, 0)
            .await
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        assert!(!wizard_config_path(root.path()).exists());
        let mut pty = Pty::spawn_sized(
            root.path(),
            None,
            &[
                ("OPENROUTER_API_KEY", "fixture-key"),
                ("OPENROUTER_BASE_URL", &server.base_url),
                ("SQUAD_CATALOG", "off"),
                ("SQUAD_FX", "off"),
            ],
            120,
            36,
        );
        // A blinking key cursor is decoration, not another user decision.
        // Keep all other text so genuine repeated/error decisions still fail
        // the choices assertions below.
        let decision_text = |screen: &str| {
            screen
                .replace('▏', "")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        };
        let mut previous = None::<String>;
        let mut choices = std::collections::BTreeSet::new();
        for _ in 0..4 {
            pty.wait_for("fresh key-only recognized setup default", |screen| {
                previous
                    .as_ref()
                    .is_none_or(|last| decision_text(screen) != *last)
                    && ((screen.contains("Choose models") && screen.contains("Save and open"))
                        || (screen.contains("Check this key")
                            && screen.contains("•••")
                            && !screen.contains("Checking your key")
                            && !screen.contains("Checking saved key"))
                        || (screen.contains("Free scan: $0.00")
                            && (screen.contains("Optional paid scan")
                                || screen.contains("Include paid models for this saved room"))))
            });
            let screen = pty.contents();
            if screen.contains("Choose models") {
                break;
            }
            if screen.contains("Free scan: $0.00") {
                assert!(
                    choices.insert("free scan"),
                    "the same scan default repeated: {screen}"
                );
                let flat = screen.split_whitespace().collect::<Vec<_>>().join(" ");
                assert!(
                    flat.contains("> Free scan: $0.00"),
                    "a fresh profile must preselect free scanning even for a funded key: {screen}"
                );
            } else {
                assert!(
                    choices.insert("key check"),
                    "the same key check repeated: {screen}"
                );
                assert!(
                    screen.contains("•••"),
                    "the process key must remain populated and masked"
                );
                assert!(
                    !screen.contains("fixture-key"),
                    "the supplied key must never be shown"
                );
            }
            guided_pty::capture(&pty, &format!("first-run-{scenario}-recognized-default"));
            previous = Some(decision_text(&screen));
            pty.send(b"\r");
        }
        pty.wait_for("fresh key-only native model setup", |screen| {
            screen.contains("Choose models") && screen.contains("Save and open")
        });
        let picker = pty.contents();
        assert!(
            !picker.contains("Squad 0.6.0"),
            "fresh setup must not be intercepted by a historical upgrade notice"
        );
        assert!(
            !picker.contains("0 answered") && !picker.contains("8 failed"),
            "a fresh launch must not enter the missing-default retry loop"
        );
        assert!(
            picker.contains("3 ticked."),
            "default demo roster must have the three working proven entrants: {picker}"
        );
        guided_pty::capture(&pty, "first-run-key-present-free-picker");
        pty.send(b"\r");
        pty.wait_for("first-run saved room", |s| {
            s.contains("What are you here to do?") || (s.contains("FREE:") && s.contains("Input"))
        });
        let session = session_dir(root.path());
        let roster: serde_json::Value =
            serde_json::from_slice(&std::fs::read(session.join("session-roster.json")).unwrap())
                .unwrap();
        assert_eq!(roster["judge"], "baidu/ernie-5.5-flash-preview:free");
        assert_eq!(roster["members"].as_array().unwrap().len(), 3);
        assert!(
            roster["members"]
                .as_array()
                .unwrap()
                .iter()
                .all(|m| m["model"].as_str().unwrap().ends_with(":free"))
        );
        assert!(wizard_config_path(root.path()).is_file());
        assert!(
            server
                .ping_requests()
                .iter()
                .all(|model| model.ends_with(":free"))
        );
        assert!(
            server
                .probe_requests()
                .iter()
                .all(|request| { request["model"].as_str().unwrap().ends_with(":free") }),
            "the default free scan must never run paid readiness probes for a funded key"
        );
        let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
        let money: (i64, i64) = db.query_row(
            "SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0) FROM spend_daily", [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).unwrap();
        assert_eq!(
            money,
            (0, 0),
            "fresh free defaults must not spend or reserve paid money"
        );
        pty.send(b"\x03");
        assert_eq!(pty.wait_exit().exit_code(), 0);
        assert_restored(&pty);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_c_models_picker_keeps_exact_paid_room_and_saves_without_global_config_lane_frame()
{
    if pty_deadline::run_test(
        "session_c_models_picker_keeps_exact_paid_room_and_saves_without_global_config_lane_frame",
    ) {
        return;
    }
    let server = onramp_provider::OfflineServer::start("session-c-picker", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    // This known synthetic profile deliberately conflicts with C. The explicit
    // null input must isolate the active room, and model changes stay session-only.
    let global = wizard_config_path(root.path());
    std::fs::create_dir_all(global.parent().unwrap()).unwrap();
    let old_global = "# Synthetic previous room, no credential.\nSQUAD_MODEL_SUPER=nvidia/nemotron-3.5-super-vl:free\nSQUAD_MODEL_FABLE=anthropic/claude-fable-5.2\nSQUAD_JUDGE_MODEL=anthropic/claude-fable-5.2\n";
    std::fs::write(&global, old_global).unwrap();
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let exact = [
        ("claude", "anthropic/claude-haiku-5.5"),
        ("openai", "openai/gpt-6.1-sol"),
        ("gemini", "google/gemini-4-neon"),
        ("grok", "x-ai/grok-4.3"),
        ("deepseek", "deepseek/deepseek-v4.1-flash"),
    ];
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_PTY_ENV_FILE", null),
            ("SQUAD_PING", "on"),
            ("SQUAD_CATALOG", "on"),
            ("SQUAD_FX", "off"),
            ("SQUAD_DAILY_MAX_USD", "5"),
            ("SQUAD_JUDGE_MODEL", exact[0].1),
            ("SQUAD_MODEL_CLAUDE", exact[0].1),
            ("SQUAD_MODEL_OPENAI", exact[1].1),
            ("SQUAD_MODEL_GEMINI", exact[2].1),
            ("SQUAD_MODEL_GROK", exact[3].1),
            ("SQUAD_MODEL_DEEPSEEK", exact[4].1),
            ("SQUAD_JUDGE_FALLBACKS", "openai,gemini,grok,deepseek"),
        ],
        120,
        36,
    );
    pty.wait_for("isolated session C room", |s| {
        s.contains("What are you here to do?")
    });
    let session = session_dir(root.path());
    let before: serde_json::Value =
        serde_json::from_slice(&std::fs::read(session.join("session-roster.json")).unwrap())
            .unwrap();
    let wanted = exact
        .iter()
        .map(|(nick, model)| (nick.to_string(), model.to_string()))
        .collect::<std::collections::BTreeMap<_, _>>();
    let pairs = |roster: &serde_json::Value| {
        roster["members"]
            .as_array()
            .unwrap()
            .iter()
            .map(|member| {
                (
                    member["nick"].as_str().unwrap().to_owned(),
                    member["model"].as_str().unwrap().to_owned(),
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    assert_eq!(
        pairs(&before),
        wanted,
        "native active C room must start on exactly its requested five paid members"
    );
    assert_eq!(before["judge"], exact[0].1);
    pty.send(b"\x1b");
    pty.wait_for("session C normal composer", ready_screen);
    pty.send(b"/models\r");
    pty.wait_for("session C saved paid scan consent or picker", |s| {
        s.contains("Choose models") || s.contains("Include paid models for this saved room")
    });
    if !pty.contents().contains("Choose models") {
        pty.send(b"\r");
    }
    pty.wait_for("session C actual roster in picker", |s| {
        s.contains("Choose models") && s.contains("Save and open")
    });
    let frame = pty.contents();
    assert!(
        frame.contains("5 ticked."),
        "proof sorting must not replace C's five members with a mixed old default: {frame}"
    );
    guided_pty::capture(&pty, "session-c-actual-roster-picker");
    pty.send(b"\r");
    pty.wait_for("session C session-only model save", |s| {
        assert!(
            !s.contains("Setup destination must be a regular"),
            "/dev/null input must not become a global model-save destination: {s}"
        );
        ready_screen(s) || s.contains("What are you here to do?")
    });
    let after: serde_json::Value =
        serde_json::from_slice(&std::fs::read(session.join("session-roster.json")).unwrap())
            .unwrap();
    assert_eq!(
        pairs(&after),
        wanted,
        "Enter must retain every actual C member and exact model binding"
    );
    assert_eq!(
        after["judge"], exact[0].1,
        "general model repair must retain the actual Haiku judge"
    );
    assert_eq!(
        std::fs::read_to_string(&global).unwrap(),
        old_global,
        "session model repair must not rewrite the unrelated previous profile"
    );
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_picker_rename_delete_at_both_terminal_sizes_lane_frame() {
    if pty_deadline::run_test("session_picker_rename_delete_at_both_terminal_sizes_lane_frame") {
        return;
    }
    for (cols, rows) in [(80, 24), (120, 36)] {
        let server = provider(vec![fake_openrouter::streaming("unused", "stop"); 2]).await;
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn_sized(
            root.path(),
            Some(&server),
            &[("SQUAD_FX", "off")],
            cols,
            rows,
        );
        pty.wait_for("initial room", ready_screen);
        pty.send(b"\x1b");
        let current = session_dir(root.path());
        let other = squad_cli::sessions::select(&root.path().join("data"), None, true).unwrap();
        squad_cli::sessions::rename(&root.path().join("data"), &other.id, "Saved fixture").unwrap();
        std::fs::write(other.data_dir.join("result.md"), "Keep this result").unwrap();
        pty.send(b"/sessions\r");
        pty.wait_for("session actions", |s| {
            s.contains("r rename") && s.contains("d delete") && s.contains("Saved fixture")
        });
        pty.send(b"r");
        pty.wait_for("prefilled rename", |s| {
            s.contains("Rename session") && s.contains("Saved fixture")
        });
        pty.send(b"\x15abc\x1b[H\x1b[C\x1b[3~\x1b[DX\x1b[F\x7fq");
        pty.send("\x1b[200~λ\x1b[201~".as_bytes());
        pty.wait_for("Unicode rename cursor editing", |s| s.contains("Xaqλ"));
        pty.send(b"\x1bOP");
        pty.wait_for("rename help", |s| s.contains("Help"));
        pty.send(b"\x1b");
        pty.wait_for("rename help returns to field", |s| {
            s.contains("Rename session") && s.contains("Xaqλ")
        });
        pty.send(b"\x15\r");
        pty.wait_for("empty name refused", |s| s.contains("Name cannot be empty"));
        pty.send(b"Cancelled name\x1b");
        pty.wait_for("cancelled rename", |s| {
            s.contains("Saved fixture") && s.contains("r rename")
        });
        pty.send(b"r\x15Renamed fixture\r");
        pty.wait_for("saved rename", |s| {
            s.contains("Renamed fixture") && s.contains("Session renamed")
        });
        assert_eq!(
            squad_cli::sessions::list(&root.path().join("data"))
                .unwrap()
                .iter()
                .find(|s| s.id == other.id)
                .unwrap()
                .name,
            "Renamed fixture"
        );
        pty.send(b"\x1b[3~");
        pty.wait_for("safe delete confirmation", |s| {
            s.contains("Delete session: Renamed fixture")
                && s.contains("> Keep")
                && s.contains("Exports saved elsewhere")
        });
        pty.send(b"\x1b");
        pty.wait_for("delete Escape keeps session", |s| {
            s.contains("r rename") && s.contains("Renamed fixture")
        });
        pty.send(b"d");
        pty.wait_for("delete reopens with Keep", |s| s.contains("> Keep"));
        pty.send(b"\t");
        pty.wait_for("delete Tab chooses conversation", |s| {
            s.contains("> Delete conversation; keep files")
        });
        pty.send(b"\x1b[A");
        pty.wait_for("delete Up chooses Keep", |s| s.contains("> Keep"));
        pty.send(b"\x1b[C");
        pty.wait_for("delete Right chooses conversation", |s| {
            s.contains("> Delete conversation; keep files")
        });
        pty.send(b"\x1b[D");
        pty.wait_for("delete Left chooses Keep", |s| s.contains("> Keep"));
        pty.send(b"\r");
        pty.wait_for("keep returns to list", |s| {
            s.contains("r rename") && s.contains("Renamed fixture")
        });
        assert!(other.data_dir.join("squad.db").exists());
        pty.send(b"d\x1b[B\r");
        pty.wait_for("conversation removed", |s| {
            s.contains("Session deleted") && !s.contains("Renamed fixture")
        });
        assert_eq!(
            std::fs::read_to_string(other.data_dir.join("result.md")).unwrap(),
            "Keep this result"
        );
        assert!(!other.data_dir.join("squad.db").exists());
        assert!(current.join("squad.db").exists());
        pty.send(b"\x1b");
        let disposable =
            squad_cli::sessions::select(&root.path().join("data"), None, true).unwrap();
        squad_cli::sessions::rename(
            &root.path().join("data"),
            &disposable.id,
            "Disposable files",
        )
        .unwrap();
        std::fs::write(
            disposable.data_dir.join("result.md"),
            "Remove only by explicit choice",
        )
        .unwrap();
        pty.send(b"/sessions\r");
        pty.wait_for("disposable session listed", |s| {
            s.contains("Disposable files")
        });
        pty.send(b"d");
        pty.wait_for("disposable confirmation", |s| {
            s.contains("Delete session: Disposable files") && s.contains("> Keep")
        });
        pty.send(b"\t\t");
        pty.wait_for("explicit files option", |s| {
            s.contains("> Delete conversation and session files")
        });
        pty.send(b"\r");
        pty.wait_for("explicit files deletion completes", |s| {
            s.contains("Session deleted") && !s.contains("Disposable files")
        });
        assert!(!disposable.data_dir.exists());
        pty.send(b"d");
        pty.wait_for("current room protected", |s| {
            s.contains("Cannot delete the currently open session")
        });
        pty.send(b"\x1b\x03");
        assert_eq!(pty.wait_exit().exit_code(), 0);
        assert_restored(&pty);
        assert!(server.captured_bodies().await.is_empty());
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fresh_key_only_launch_opens_setup_and_enter_saves_demonstrated_free_roster() {
    if pty_deadline::run_test(
        "fresh_key_only_launch_opens_setup_and_enter_saves_demonstrated_free_roster",
    ) {
        return;
    }
    for scenario in ["wizard-free", "wizard-paid"] {
        let server = onramp_provider::OfflineServer::start(scenario, 0, 0)
            .await
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        assert!(!wizard_config_path(root.path()).exists());
        let channel = root.path().join("first-run-setup-states.jsonl");
        let mut pty = Pty::spawn_sized(
            root.path(),
            None,
            &[
                ("OPENROUTER_API_KEY", "fixture-key"),
                ("SQUAD_REVIEW_STATE", channel.to_str().unwrap()),
                ("OPENROUTER_BASE_URL", &server.base_url),
                ("SQUAD_CATALOG", "off"),
                ("SQUAD_FX", "off"),
            ],
            120,
            36,
        );
        // Setup observations are deduplicated semantic states, emitted before
        // drawing. Match both the state and its rendered decision, so a partial
        // terminal redraw can never be mistaken for a newly entered decision.
        let records = || {
            std::fs::read_to_string(&channel)
                .unwrap_or_default()
                .lines()
                .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                .map(|record| record["state"].clone())
                .collect::<Vec<_>>()
        };
        let mut previous = None::<(String, usize, serde_json::Value, String)>;
        let mut choices = std::collections::BTreeSet::new();
        for _ in 0..4 {
            let accepted = std::cell::RefCell::new(None);
            let wait_label =
                format!("fresh key-only next semantic setup decision; previous={previous:?}");
            pty.wait_for(&wait_label, |screen| {
                let observations = records();
                let Some(state) = observations.last() else {
                    return false;
                };
                let Some(id) = state["id"].as_str() else {
                    return false;
                };
                let departed = previous.as_ref().is_none_or(|(prior, count, _, _)| {
                    observations
                        .iter()
                        .skip(*count)
                        .any(|state| state["id"].as_str() != Some(prior.as_str()))
                });
                if !departed || !state["help"].is_null() {
                    return false;
                }
                let visible = match id {
                    "setup.key" => {
                        screen.contains("Check this key")
                            && screen.contains("•••")
                            && !screen.contains("Checking your key")
                            && !screen.contains("Checking saved key")
                    }
                    "setup.consent" => {
                        screen.contains("Free scan: $0.00")
                            && (screen.contains("Optional paid scan")
                                || screen.contains("Include paid models for this saved room"))
                    }
                    "setup.picker" => {
                        screen.contains("Choose models") && screen.contains("Save and open")
                    }
                    _ => false,
                };
                if visible {
                    accepted.replace(Some((
                        id.to_owned(),
                        observations.len(),
                        state.clone(),
                        screen.to_owned(),
                    )));
                }
                visible
            });
            let (id, count, state, screen) = accepted
                .into_inner()
                .expect("recognized semantic decision and frame");
            if id == "setup.picker" {
                break;
            }
            if id == "setup.consent" {
                assert!(
                    choices.insert("free scan"),
                    "the same scan default repeated; previous={previous:?}; new state={state}; new screen={screen}"
                );
                let flat = screen.split_whitespace().collect::<Vec<_>>().join(" ");
                assert!(
                    flat.contains("> Free scan: $0.00"),
                    "a fresh profile must preselect free scanning even for a funded key: {screen}"
                );
            } else {
                assert!(
                    choices.insert("key check"),
                    "the same key check repeated after a semantic departure; previous={previous:?}; new state={state}; new screen={screen}"
                );
                assert!(
                    !state["problem"].as_bool().unwrap_or(false),
                    "the fixture key unexpectedly failed validation; previous={previous:?}; new state={state}; screen={screen}"
                );
                assert!(
                    screen.contains("•••"),
                    "the process key must remain populated and masked"
                );
                assert!(
                    !screen.contains("fixture-key"),
                    "the supplied key must never be shown"
                );
            }
            guided_pty::capture(&pty, &format!("first-run-{scenario}-recognized-default"));
            previous = Some((id, count, state, screen));
            pty.send(b"\r");
        }
        pty.wait_for("fresh key-only native model setup", |screen| {
            screen.contains("Choose models") && screen.contains("Save and open")
        });
        let picker = pty.contents();
        assert!(
            !picker.contains("Squad 0.6.0"),
            "fresh setup must not be intercepted by a historical upgrade notice"
        );
        assert!(
            !picker.contains("0 answered") && !picker.contains("8 failed"),
            "a fresh launch must not enter the missing-default retry loop"
        );
        assert!(
            picker.contains("3 ticked."),
            "default demo roster must have the three working proven entrants: {picker}"
        );
        guided_pty::capture(&pty, "first-run-key-present-free-picker");
        pty.send(b"\r");
        pty.wait_for("first-run saved room", |s| {
            s.contains("What are you here to do?") || (s.contains("FREE:") && s.contains("Input"))
        });
        let session = session_dir(root.path());
        let roster: serde_json::Value =
            serde_json::from_slice(&std::fs::read(session.join("session-roster.json")).unwrap())
                .unwrap();
        assert_eq!(roster["judge"], "baidu/ernie-5.5-flash-preview:free");
        assert_eq!(roster["members"].as_array().unwrap().len(), 3);
        assert!(
            roster["members"]
                .as_array()
                .unwrap()
                .iter()
                .all(|m| m["model"].as_str().unwrap().ends_with(":free"))
        );
        assert!(wizard_config_path(root.path()).is_file());
        assert!(
            server
                .ping_requests()
                .iter()
                .all(|model| model.ends_with(":free"))
        );
        assert!(
            server
                .probe_requests()
                .iter()
                .all(|request| { request["model"].as_str().unwrap().ends_with(":free") }),
            "the default free scan must never run paid readiness probes for a funded key"
        );
        let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
        let money: (i64, i64) = db.query_row(
            "SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0) FROM spend_daily", [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).unwrap();
        assert_eq!(
            money,
            (0, 0),
            "fresh free defaults must not spend or reserve paid money"
        );
        pty.send(b"\x03");
        assert_eq!(pty.wait_exit().exit_code(), 0);
        assert_restored(&pty);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_picker_rename_delete_at_both_terminal_sizes() {
    if pty_deadline::run_test("session_picker_rename_delete_at_both_terminal_sizes") {
        return;
    }
    for (cols, rows) in [(80, 24), (120, 36)] {
        let server = provider(vec![fake_openrouter::streaming("unused", "stop"); 2]).await;
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn_sized(
            root.path(),
            Some(&server),
            &[("SQUAD_FX", "off")],
            cols,
            rows,
        );
        pty.wait_for("initial room", ready_screen);
        pty.send(b"\x1b");
        let current = session_dir(root.path());
        let other = squad_cli::sessions::select(&root.path().join("data"), None, true).unwrap();
        squad_cli::sessions::rename(&root.path().join("data"), &other.id, "Saved fixture").unwrap();
        std::fs::write(other.data_dir.join("result.md"), "Keep this result").unwrap();
        pty.send(b"/sessions\r");
        pty.wait_for("session actions", |s| {
            s.contains("r rename") && s.contains("d delete") && s.contains("Saved fixture")
        });
        pty.send(b"r");
        pty.wait_for("prefilled rename", |s| {
            s.contains("Rename session") && s.contains("Saved fixture")
        });
        pty.send(b"\x15abc\x1b[H\x1b[C\x1b[3~\x1b[DX\x1b[F\x7fq");
        pty.send("\x1b[200~λ\x1b[201~".as_bytes());
        pty.wait_for("Unicode rename cursor editing", |s| s.contains("Xaqλ"));
        pty.send(b"\x1bOP");
        pty.wait_for("rename help", |s| s.contains("Help"));
        pty.send(b"\x1b");
        pty.wait_for("rename help returns to field", |s| {
            s.contains("Rename session") && s.contains("Xaqλ")
        });
        pty.send(b"\x15\r");
        pty.wait_for("empty name refused", |s| s.contains("Name cannot be empty"));
        pty.send(b"Cancelled name\x1b");
        pty.wait_for("cancelled rename", |s| {
            s.contains("Saved fixture") && s.contains("r rename")
        });
        pty.send(b"r\x15Renamed fixture\r");
        pty.wait_for("saved rename", |s| {
            s.contains("Renamed fixture") && s.contains("Session renamed")
        });
        assert_eq!(
            squad_cli::sessions::list(&root.path().join("data"))
                .unwrap()
                .iter()
                .find(|s| s.id == other.id)
                .unwrap()
                .name,
            "Renamed fixture"
        );
        pty.send(b"\x1b[3~");
        pty.wait_for("safe delete confirmation", |s| {
            s.contains("Delete session: Renamed fixture")
                && s.contains("> Keep")
                && s.contains("Recovery copies can contain earlier conversations")
                && s.contains("Daily spend is retained.")
        });
        pty.send(b"\x1b");
        pty.wait_for("delete Escape keeps session", |s| {
            s.contains("r rename") && s.contains("Renamed fixture")
        });
        pty.send(b"d");
        pty.wait_for("delete reopens with Keep", |s| s.contains("> Keep"));
        pty.send(b"\t");
        pty.wait_for("delete Tab chooses conversation", |s| {
            s.contains("> Delete conversation; keep files")
        });
        pty.send(b"\x1b[A");
        pty.wait_for("delete Up chooses Keep", |s| s.contains("> Keep"));
        pty.send(b"\x1b[C");
        pty.wait_for("delete Right chooses conversation", |s| {
            s.contains("> Delete conversation; keep files")
        });
        pty.send(b"\x1b[D");
        pty.wait_for("delete Left chooses Keep", |s| s.contains("> Keep"));
        pty.send(b"\r");
        pty.wait_for("keep returns to list", |s| {
            s.contains("r rename") && s.contains("Renamed fixture")
        });
        assert!(other.data_dir.join("squad.db").exists());
        pty.send(b"d\x1b[B\r");
        pty.wait_for("conversation removed", |s| {
            s.contains("Session deleted") && !s.contains("Renamed fixture")
        });
        assert_eq!(
            std::fs::read_to_string(other.data_dir.join("result.md")).unwrap(),
            "Keep this result"
        );
        assert!(!other.data_dir.join("squad.db").exists());
        assert!(current.join("squad.db").exists());
        pty.send(b"\x1b");
        let disposable =
            squad_cli::sessions::select(&root.path().join("data"), None, true).unwrap();
        squad_cli::sessions::rename(
            &root.path().join("data"),
            &disposable.id,
            "Disposable files",
        )
        .unwrap();
        std::fs::write(
            disposable.data_dir.join("result.md"),
            "Remove only by explicit choice",
        )
        .unwrap();
        pty.send(b"/sessions\r");
        pty.wait_for("disposable session listed", |s| {
            s.contains("Disposable files")
        });
        pty.send(b"d");
        pty.wait_for("disposable confirmation", |s| {
            s.contains("Delete session: Disposable files") && s.contains("> Keep")
        });
        pty.send(b"\t\t");
        pty.wait_for("explicit files option", |s| {
            s.contains("> Delete conversation and session files")
        });
        pty.send(b"\r");
        pty.wait_for("explicit files deletion completes", |s| {
            s.contains("Session deleted") && !s.contains("Disposable files")
        });
        assert!(!disposable.data_dir.exists());
        pty.send(b"d");
        pty.wait_for("current room protected", |s| {
            s.contains("Cannot delete the currently open session")
        });
        pty.send(b"\x1b\x03");
        assert_eq!(pty.wait_exit().exit_code(), 0);
        assert_restored(&pty);
        assert!(server.captured_bodies().await.is_empty());
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_c_models_picker_keeps_exact_paid_room_and_saves_without_global_config() {
    if pty_deadline::run_test(
        "session_c_models_picker_keeps_exact_paid_room_and_saves_without_global_config",
    ) {
        return;
    }
    let server = onramp_provider::OfflineServer::start("session-c-picker", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    // This known synthetic profile deliberately conflicts with C. The explicit
    // null input must isolate the active room, and model changes stay session-only.
    let global = wizard_config_path(root.path());
    std::fs::create_dir_all(global.parent().unwrap()).unwrap();
    let old_global = "# Synthetic previous room, no credential.\nSQUAD_MODEL_SUPER=nvidia/nemotron-3.5-super-vl:free\nSQUAD_MODEL_FABLE=anthropic/claude-fable-5.2\nSQUAD_JUDGE_MODEL=anthropic/claude-fable-5.2\n";
    std::fs::write(&global, old_global).unwrap();
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let exact = [
        ("claude", "anthropic/claude-haiku-5.5"),
        ("openai", "openai/gpt-6.1-sol"),
        ("gemini", "google/gemini-4-neon"),
        ("grok", "x-ai/grok-4.3"),
        ("deepseek", "deepseek/deepseek-v4.1-flash"),
    ];
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_PTY_ENV_FILE", null),
            ("SQUAD_PING", "on"),
            ("SQUAD_CATALOG", "on"),
            ("SQUAD_FX", "off"),
            ("SQUAD_DAILY_MAX_USD", "5"),
            ("SQUAD_JUDGE_MODEL", exact[0].1),
            ("SQUAD_MODEL_CLAUDE", exact[0].1),
            ("SQUAD_MODEL_OPENAI", exact[1].1),
            ("SQUAD_MODEL_GEMINI", exact[2].1),
            ("SQUAD_MODEL_GROK", exact[3].1),
            ("SQUAD_MODEL_DEEPSEEK", exact[4].1),
            ("SQUAD_JUDGE_FALLBACKS", "openai,gemini,grok,deepseek"),
        ],
        120,
        36,
    );
    pty.wait_for("isolated session C room", |s| {
        s.contains("What are you here to do?")
    });
    let session = session_dir(root.path());
    let before: serde_json::Value =
        serde_json::from_slice(&std::fs::read(session.join("session-roster.json")).unwrap())
            .unwrap();
    let wanted = exact
        .iter()
        .map(|(nick, model)| (nick.to_string(), model.to_string()))
        .collect::<std::collections::BTreeMap<_, _>>();
    let pairs = |roster: &serde_json::Value| {
        roster["members"]
            .as_array()
            .unwrap()
            .iter()
            .map(|member| {
                (
                    member["nick"].as_str().unwrap().to_owned(),
                    member["model"].as_str().unwrap().to_owned(),
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    assert_eq!(
        pairs(&before),
        wanted,
        "native active C room must start on exactly its requested five paid members"
    );
    assert_eq!(before["judge"], exact[0].1);
    pty.send(b"\x1b");
    pty.wait_for("session C normal composer", ready_screen);
    pty.send(b"/models\r");
    pty.wait_for("session C saved paid scan consent or picker", |s| {
        s.contains("Choose models") || s.contains("Include paid models for this saved room")
    });
    if !pty.contents().contains("Choose models") {
        pty.send(b"\r");
    }
    pty.wait_for("session C actual roster in picker", |s| {
        s.contains("Choose models") && s.contains("Save and open")
    });
    let frame = pty.contents();
    assert!(
        frame.contains("5 ticked."),
        "proof sorting must not replace C's five members with a mixed old default: {frame}"
    );
    guided_pty::capture(&pty, "session-c-actual-roster-picker");
    pty.send(b"\r");
    pty.wait_for("session C session-only model save", |s| {
        assert!(
            !s.contains("Setup destination must be a regular"),
            "/dev/null input must not become a global model-save destination: {s}"
        );
        ready_screen(s) || s.contains("What are you here to do?")
    });
    let after: serde_json::Value =
        serde_json::from_slice(&std::fs::read(session.join("session-roster.json")).unwrap())
            .unwrap();
    assert_eq!(
        pairs(&after),
        wanted,
        "Enter must retain every actual C member and exact model binding"
    );
    assert_eq!(
        after["judge"], exact[0].1,
        "general model repair must retain the actual Haiku judge"
    );
    assert_eq!(
        std::fs::read_to_string(&global).unwrap(),
        old_global,
        "session model repair must not rewrite the unrelated previous profile"
    );
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn malformed_writer_marker_does_not_leave_an_empty_startup_session() {
    if pty_deadline::run_test("malformed_writer_marker_does_not_leave_an_empty_startup_session") {
        return;
    }
    let provider = FakeOpenRouter::start().await;
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("writer-version.json"), b"invalid marker").unwrap();
    let mut pty = Pty::spawn(
        root.path(),
        Some(&provider),
        &[("SQUAD_PING", "off"), ("SQUAD_CATALOG", "off")],
    );
    assert_eq!(pty.wait_exit().exit_code(), 4);
    assert!(
        pty.contents()
            .contains("Could not save data directory writer version")
    );
    assert!(
        pty.cooked(),
        "failed startup must leave cooked terminal flags intact"
    );
    assert!(
        squad_cli::sessions::list(&data).unwrap().is_empty(),
        "failed metadata write must discard the empty allocation"
    );
    assert_eq!(
        std::fs::read(data.join("writer-version.json")).unwrap(),
        b"invalid marker"
    );
    assert!(
        provider.captured_bodies().await.is_empty(),
        "no provider work is admitted on metadata failure"
    );
}

fn first_run_authority_surface(pty: &mut Pty) {
    pty.wait_for(
        "first-run setup authority before default-model startup",
        |screen| {
            screen.contains("Check this key")
                || screen.contains("Free scan: $0.00")
                || screen.contains("Choose where to keep setup")
                || screen.contains("default roster includes")
                || screen.contains("What are you here to do?")
        },
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fresh_no_env_file_flag_requires_model_choice_before_default_startup_calls() {
    if pty_deadline::run_test(
        "fresh_no_env_file_flag_requires_model_choice_before_default_startup_calls",
    ) {
        return;
    }
    let server = onramp_provider::OfflineServer::start("wizard-paid", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    assert!(!wizard_config_path(root.path()).exists());
    assert!(!root.path().join(".env").exists());
    // No SQUAD_PTY_ENV_FILE means the actual command has no --env-file flag.
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_CATALOG", "off"),
            ("SQUAD_FX", "off"),
        ],
        100,
        36,
    );
    first_run_authority_surface(&mut pty);
    assert!(
        !pty.contents().contains("default roster includes"),
        "a process credential does not approve paid default members"
    );
    assert!(
        server.ping_requests().is_empty() && server.probe_requests().is_empty(),
        "no model call may precede the explicit scan choice"
    );
    finish_recognized_populated_setup_key_check(&mut pty);
    pty.wait_for("free/paid scan is an explicit choice", |screen| {
        screen.contains("Free scan: $0.00") && screen.contains("Optional paid scan (billed)")
    });
    assert!(server.ping_requests().is_empty() && server.probe_requests().is_empty());
    pty.send(b"q");
    pty.wait_for("unsaved key retained after leaving scan", |screen| {
        screen.contains("OpenRouter key")
    });
    pty.send(b"\x03");
    pty.wait_for("explicit setup exit", |screen| {
        screen.contains("Quit setup?") && screen.contains("Continue setup")
    });
    pty.send(b"q");
    assert_eq!(pty.wait_exit().exit_code(), 130);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn key_only_settings_file_is_not_a_saved_model_roster() {
    if pty_deadline::run_test("key_only_settings_file_is_not_a_saved_model_roster") {
        return;
    }
    for explicit in [false, true] {
        let server = onramp_provider::OfflineServer::start("wizard-paid", 0, 0)
            .await
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        let path = if explicit {
            root.path().join("key-only.conf")
        } else {
            wizard_config_path(root.path())
        };
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "OPENROUTER_API_KEY=fixture-key\n").unwrap();
        let mut env = vec![
            ("OPENROUTER_BASE_URL", server.base_url.as_str()),
            ("SQUAD_CATALOG", "off"),
            ("SQUAD_FX", "off"),
        ];
        if explicit {
            env.push(("SQUAD_PTY_ENV_FILE", path.to_str().unwrap()));
        }
        let mut pty = Pty::spawn_sized(root.path(), None, &env, 100, 36);
        first_run_authority_surface(&mut pty);
        assert!(
            pty.contents().contains("Check this key")
                || pty.contents().contains("Free scan: $0.00"),
            "a key-only file must open first model setup, not a default-roster notice"
        );
        assert!(
            server.ping_requests().is_empty() && server.probe_requests().is_empty(),
            "credential persistence is not paid-model consent"
        );
        assert!(
            pty.contents().contains("•••"),
            "an accepted file credential must transfer in memory into fresh setup"
        );
        assert!(!pty.contents().contains("fixture-key"));
        pty.send(b"\x03");
        pty.wait_for("key-only setup exit choice", |screen| {
            screen.contains("Quit setup?") && screen.contains("Continue setup")
        });
        pty.send(b"q");
        assert_eq!(pty.wait_exit().exit_code(), 130);
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "OPENROUTER_API_KEY=fixture-key\n",
            "an abandoned model choice keeps the synthetic credential file unchanged"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bare_null_env_file_cannot_authorize_paid_defaults_or_skip_destination_choice() {
    if pty_deadline::run_test(
        "bare_null_env_file_cannot_authorize_paid_defaults_or_skip_destination_choice",
    ) {
        return;
    }
    let server = onramp_provider::OfflineServer::start("wizard-paid", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_PTY_ENV_FILE", "/dev/null"),
            ("SQUAD_CATALOG", "off"),
            ("SQUAD_FX", "off"),
        ],
        100,
        36,
    );
    first_run_authority_surface(&mut pty);
    let screen = pty.contents();
    assert!(
        screen.contains("Choose where to keep setup")
            && screen.contains("Continue for this session only")
            && screen.contains("Choose a writable settings file")
            && screen.contains("Exit setup"),
        "null input is not a saved roster or a writable setup destination: {screen}"
    );
    assert!(server.ping_requests().is_empty() && server.probe_requests().is_empty());
    assert!(!wizard_config_path(root.path()).exists());
    pty.send(b"q");
    assert_eq!(pty.wait_exit().exit_code(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn explicit_null_setup_offers_session_only_before_scans_and_never_writes_global_settings() {
    if pty_deadline::run_test(
        "explicit_null_setup_offers_session_only_before_scans_and_never_writes_global_settings",
    ) {
        return;
    }
    let server = onramp_provider::OfflineServer::start("wizard-paid", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_PTY_ENV_FILE", "/dev/null"),
            ("SQUAD_PTY_COMMAND", "setup"),
            ("SQUAD_CATALOG", "off"),
            ("SQUAD_FX", "off"),
        ],
        100,
        36,
    );
    first_run_authority_surface(&mut pty);
    let screen = pty.contents();
    assert!(
        screen.contains("Choose where to keep setup")
            && screen.contains("Continue for this session only")
            && screen.contains("Choose a writable settings file")
            && screen.contains("Exit setup"),
        "invalid destination needs actionable choices before any scan: {screen}"
    );
    assert!(
        screen
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains("> 1. [s] Continue for this session only"),
        "session-only must be an explicit highlighted choice: {screen}"
    );
    assert!(server.ping_requests().is_empty() && server.probe_requests().is_empty());
    pty.send(b"\x1bOP");
    pty.wait_for("destination help opens without choosing", |screen| {
        screen.contains("What can I do here?") && screen.contains("Choose where to keep setup")
    });
    assert!(server.ping_requests().is_empty() && server.probe_requests().is_empty());
    pty.send(b"\x1b");
    pty.wait_for("Esc closes destination help before cancelling", |screen| {
        screen.contains("Choose where to keep setup")
            && screen.contains("> 1. [s] Continue for this session only")
            && !screen.contains("What can I do here?")
    });
    pty.send(b"\r");
    finish_recognized_populated_setup_key_check(&mut pty);
    pty.wait_for("session-only explicit scan choice", |screen| {
        screen.contains("Free scan: $0.00") && screen.contains("Optional paid scan (billed)")
    });
    assert!(server.ping_requests().is_empty() && server.probe_requests().is_empty());
    pty.send(b"\r");
    pty.wait_for("session-only roster", |screen| {
        screen.contains("Choose models") && screen.contains("3 ticked.")
    });
    pty.send(b"\r");
    pty.wait_for("session-only selected free room", |screen| {
        screen.contains("What are you here to do?")
            || screen.contains("FREE:") && screen.contains("Input")
    });
    assert!(!wizard_config_path(root.path()).exists());
    assert!(
        !root.path().join(".env").exists(),
        "null-file setup must not silently choose another global or working-directory credential file"
    );
    let session = session_dir(root.path());
    let roster = std::fs::read_to_string(session.join("session-roster.json")).unwrap();
    assert!(
        !roster.contains("fixture-key") && !roster.contains("OPENROUTER_API_KEY"),
        "only nonsecret roster metadata may survive the session-only choice"
    );
    let roster: serde_json::Value = serde_json::from_str(&roster).unwrap();
    assert_eq!(roster["members"].as_array().unwrap().len(), 3);
    assert!(
        server
            .ping_requests()
            .iter()
            .all(|model| model.ends_with(":free"))
    );
    assert!(
        server
            .probe_requests()
            .iter()
            .all(|request| request["model"].as_str().unwrap().ends_with(":free"))
    );
    let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
    assert_eq!(db.query_row("SELECT COALESCE(SUM(spent_micros),0)+COALESCE(SUM(reserved_micros),0) FROM spend_daily",[],|row|row.get::<_,i64>(0)).unwrap(),0);
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_setup_parent_offers_choices_before_any_http_request() {
    if pty_deadline::run_test("invalid_setup_parent_offers_choices_before_any_http_request") {
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    for case in [
        "readonly-parent",
        "missing-under-readonly",
        "parent-is-file",
        "unreadable-existing-file",
        "pseudo-filesystem",
    ] {
        if case == "pseudo-filesystem" && !cfg!(target_os = "linux") {
            continue;
        }
        let root = tempfile::tempdir().unwrap();
        let server = FakeOpenRouter::start().await;
        let base = server.base_url();
        let parent = root.path().join("destination-parent");
        let (destination, reason) = match case {
            "parent-is-file" => {
                std::fs::write(&parent, b"unrelated synthetic file").unwrap();
                (
                    parent.join("settings.conf"),
                    "parent path is not a directory",
                )
            }
            "unreadable-existing-file" => {
                std::fs::create_dir(&parent).unwrap();
                let target = parent.join("existing.conf");
                std::fs::write(&target, b"SQUAD_USER_NAME=synthetic-fixture\n").unwrap();
                std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o200)).unwrap();
                (target, "cannot be read")
            }
            "pseudo-filesystem" => (
                std::path::PathBuf::from(format!(
                    "/sys/squad-first-run-{}.conf",
                    uuid::Uuid::new_v4()
                )),
                "read-only",
            ),
            _ => {
                std::fs::create_dir(&parent).unwrap();
                std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o555)).unwrap();
                (
                    parent.join(if case == "readonly-parent" {
                        "settings.conf"
                    } else {
                        "missing/child/settings.conf"
                    }),
                    "read-only",
                )
            }
        };
        let mut pty = Pty::spawn_sized(
            root.path(),
            None,
            &[
                ("OPENROUTER_API_KEY", "fixture-key"),
                ("OPENROUTER_BASE_URL", base.as_str()),
                ("SQUAD_PTY_ENV_FILE", destination.to_str().unwrap()),
                ("SQUAD_PTY_COMMAND", "setup"),
                ("SQUAD_CATALOG", "off"),
                ("SQUAD_FX", "off"),
            ],
            120,
            36,
        );
        first_run_authority_surface(&mut pty);
        let shown = pty.contents();
        let correct = shown.contains("Choose where to keep setup")
            && shown.contains("Continue for this session only")
            && shown.contains("Choose a writable settings file")
            && shown.contains("Exit setup")
            && shown.contains(reason);
        // Restore fixture permissions before a possible assertion panic/cleanup.
        if parent.is_dir() {
            std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        assert!(
            correct,
            "{case}: invalid parents need a plain cause and actionable choices BEFORE checking a key or scanning: {shown}"
        );
        assert_eq!(
            server.server.received_requests().await.unwrap().len(),
            0,
            "{case}: destination preflight must precede ALL HTTP, including key and catalog endpoints"
        );
        if case == "unreadable-existing-file" {
            std::fs::set_permissions(&destination, std::fs::Permissions::from_mode(0o600)).unwrap();
            assert_eq!(
                std::fs::read(&destination).unwrap(),
                b"SQUAD_USER_NAME=synthetic-fixture\n"
            );
        } else {
            assert!(!destination.exists());
        }
        if case == "parent-is-file" {
            assert_eq!(std::fs::read(&parent).unwrap(), b"unrelated synthetic file");
        }
        pty.send(b"\x1bOP");
        pty.wait_for("unwritable destination help", |screen| {
            screen.contains("What can I do here?") && screen.contains("Choose where to keep setup")
        });
        assert!(server.server.received_requests().await.unwrap().is_empty());
        pty.send(b"\x1b");
        pty.wait_for("Esc restores invalid-destination choices first", |screen| {
            screen.contains("Choose where to keep setup")
                && screen.contains("> 1. [s] Continue for this session only")
                && !screen.contains("What can I do here?")
        });
        pty.send(b"q");
        assert_eq!(pty.wait_exit().exit_code(), 0);
        assert_restored(&pty);
        assert!(server.server.received_requests().await.unwrap().is_empty());
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn typed_destination_parent_is_rechecked_without_provider_requests_or_shell_exit() {
    if pty_deadline::run_test(
        "typed_destination_parent_is_rechecked_without_provider_requests_or_shell_exit",
    ) {
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let server = FakeOpenRouter::start().await;
    let base = server.base_url();
    let parent = root.path().join("readonly-parent");
    std::fs::create_dir(&parent).unwrap();
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o555)).unwrap();
    let candidate = parent.join("missing/settings.conf");
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", base.as_str()),
            ("SQUAD_PTY_ENV_FILE", "/dev/null"),
            ("SQUAD_PTY_COMMAND", "setup"),
            ("SQUAD_CATALOG", "off"),
            ("SQUAD_FX", "off"),
        ],
        120,
        36,
    );
    pty.wait_for("initial null-destination choices", |screen| {
        screen.contains("Choose where to keep setup")
    });
    pty.send(b"p");
    pty.wait_for("explicit path editor", |screen| {
        screen.contains("Type an absolute path")
    });
    pty.send(format!("{}\r", candidate.display()).as_bytes());
    pty.wait_for("invalid typed path returns to choices", |screen| {
        screen.contains("Choose where to keep setup") && screen.contains("read-only")
            || screen.contains("Check this key")
    });
    let shown = pty.contents();
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert!(
        shown.contains("Choose where to keep setup")
            && shown.contains("Continue for this session only")
            && shown.contains("Choose a writable settings file")
            && shown.contains("Exit setup")
            && shown.contains("read-only"),
        "failed typed-path preflight must return to the destination decision: {shown}"
    );
    assert!(
        server.server.received_requests().await.unwrap().is_empty(),
        "no key/catalog/model request may occur after a failed typed destination"
    );
    assert!(!candidate.exists());
    pty.send(b"q");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unreadable_existing_setup_input_can_continue_session_only_into_a_free_room() {
    if pty_deadline::run_test(
        "unreadable_existing_setup_input_can_continue_session_only_into_a_free_room",
    ) {
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    for directory in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let server = onramp_provider::OfflineServer::start("wizard-paid", 0, 0)
            .await
            .unwrap();
        let original = root.path().join(if directory {
            "settings-directory"
        } else {
            "write-only-settings.conf"
        });
        if directory {
            std::fs::create_dir(&original).unwrap();
        } else {
            std::fs::write(&original, b"SQUAD_USER_NAME=synthetic-preserved-settings\n").unwrap();
            std::fs::set_permissions(&original, std::fs::Permissions::from_mode(0o200)).unwrap();
        }
        let before = std::fs::metadata(&original).unwrap();
        let mut pty = Pty::spawn_sized(
            root.path(),
            None,
            &[
                ("OPENROUTER_API_KEY", "fixture-key"),
                ("OPENROUTER_BASE_URL", &server.base_url),
                ("SQUAD_PTY_ENV_FILE", original.to_str().unwrap()),
                ("SQUAD_PTY_COMMAND", "setup"),
                ("SQUAD_CATALOG", "off"),
                ("SQUAD_FX", "off"),
            ],
            120,
            36,
        );
        first_run_authority_surface(&mut pty);
        assert!(
            pty.contents().contains("Choose where to keep setup")
                && pty
                    .contents()
                    .contains("> 1. [s] Continue for this session only")
        );
        assert_eq!(
            server.all_http_requests(),
            0,
            "an existing unreadable input must stop before ALL HTTP checks"
        );
        pty.send(b"\r");
        finish_recognized_populated_setup_key_check(&mut pty);
        pty.wait_for("unreadable input session-only free consent", |screen| {
            screen.contains("Free scan: $0.00") && screen.contains("Optional paid scan (billed)")
        });
        assert!(
            server.all_http_requests() > 0,
            "only the accepted session-only choice may begin key/catalog checks"
        );
        assert!(server.ping_requests().is_empty() && server.probe_requests().is_empty());
        pty.send(b"\r");
        pty.wait_for("unreadable input session-only roster", |screen| {
            screen.contains("Choose models") && screen.contains("3 ticked.")
        });
        pty.send(b"\r");
        pty.wait_for("unreadable input selected free session", |screen| {
            screen.contains("What are you here to do?")
                || screen.contains("FREE:") && screen.contains("Input")
        });
        assert!(!wizard_config_path(root.path()).exists());
        assert!(!root.path().join(".env").exists());
        let session = session_dir(root.path());
        let raw = std::fs::read_to_string(session.join("session-roster.json")).unwrap();
        assert!(!raw.contains("fixture-key") && !raw.contains("OPENROUTER_API_KEY"));
        let roster: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(roster["members"].as_array().unwrap().len(), 3);
        assert!(
            roster["members"]
                .as_array()
                .unwrap()
                .iter()
                .all(|model| model["model"].as_str().unwrap().ends_with(":free"))
        );
        assert!(
            server
                .ping_requests()
                .iter()
                .all(|model| model.ends_with(":free"))
        );
        assert!(
            server
                .probe_requests()
                .iter()
                .all(|request| request["model"].as_str().unwrap().ends_with(":free"))
        );
        let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
        assert_eq!(db.query_row("SELECT COALESCE(SUM(spent_micros),0)+COALESCE(SUM(reserved_micros),0) FROM spend_daily",[],|row|row.get::<_,i64>(0)).unwrap(),0);
        let after = std::fs::metadata(&original).unwrap();
        assert_eq!(before.modified().unwrap(), after.modified().unwrap());
        assert_eq!(before.permissions(), after.permissions());
        if directory {
            assert_eq!(std::fs::read_dir(&original).unwrap().count(), 0);
        } else {
            std::fs::set_permissions(&original, std::fs::Permissions::from_mode(0o600)).unwrap();
            assert_eq!(
                std::fs::read(&original).unwrap(),
                b"SQUAD_USER_NAME=synthetic-preserved-settings\n"
            );
        }
        pty.send(b"\x03");
        assert_eq!(pty.wait_exit().exit_code(), 0);
        assert_restored(&pty);
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn validated_key_cancel_keeps_existing_credentials_and_model_settings_unchanged() {
    if pty_deadline::run_test(
        "validated_key_cancel_keeps_existing_credentials_and_model_settings_unchanged",
    ) {
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let server = onramp_provider::OfflineServer::start("wizard-paid", 0, 0)
        .await
        .unwrap();
    let path = root.path().join("explicit-setup.conf");
    let original = "# retain existing choices\nOPENROUTER_API_KEY=old-synthetic-credential\nSQUAD_MODEL_CLAUDE=anthropic/claude-haiku-5.5\nSQUAD_JUDGE_MODEL=baidu/ernie-5.5-flash-preview:free\nSQUAD_DAILY_MAX_USD=17\nSQUAD_USER_NAME=Preserved user\n";
    std::fs::write(&path, original).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_PTY_ENV_FILE", path.to_str().unwrap()),
            ("SQUAD_PTY_COMMAND", "setup"),
            ("SQUAD_CATALOG", "off"),
            ("SQUAD_FX", "off"),
        ],
        120,
        36,
    );
    finish_recognized_populated_setup_key_check(&mut pty);
    pty.wait_for(
        "validated credential remains in memory at scan consent",
        |s| {
            s.contains("Free scan: $0.00")
                && (s.contains("Optional paid scan (billed)") || s.contains("Include paid models"))
        },
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o640
    );
    assert!(server.ping_requests().is_empty() && server.probe_requests().is_empty());
    assert!(!pty.contents().contains("fixture-key"));
    pty.send(b"q");
    pty.wait_for("unsaved validated key retained on return", |s| {
        s.contains("OpenRouter key")
    });
    pty.send(b"\x1b");
    pty.wait_for("explicit setup cancellation", |s| {
        s.contains("Quit setup?") && s.contains("Continue setup")
    });
    pty.send(b"\x1b[B\r");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn blocked_free_setup_saves_key_and_enter_can_try_later() {
    if pty_deadline::run_test("blocked_free_setup_saves_key_and_enter_can_try_later") {
        return;
    }
    for scenario in ["wizard-free-rate-limit", "wizard-free-account-quota"] {
        let root = tempfile::tempdir().unwrap();
        let server = onramp_provider::OfflineServer::start(scenario, 0, 0)
            .await
            .unwrap();
        let mut pty = Pty::spawn_sized(
            root.path(),
            None,
            &[
                ("OPENROUTER_API_KEY", "fixture-key"),
                ("OPENROUTER_BASE_URL", &server.base_url),
                ("SQUAD_CATALOG", "off"),
                ("SQUAD_FX", "off"),
            ],
            120,
            42,
        );
        finish_recognized_populated_setup_key_check(&mut pty);
        pty.wait_for("free consent or blocked scan result", |s| {
            s.contains("Free scan: $0.00") || s.contains("No usable models right now")
        });
        if pty.contents().contains("Free scan: $0.00") {
            pty.send(b"\r");
        }
        pty.wait_for("blocked free scan choices", |s| {
            s.contains("No usable models right now")
                && s.contains("Save my key and try again later")
        });
        let screen = pty.contents();
        assert!(
            screen.contains("> 1. [s] Save my key and try again later")
                && screen.contains("Choose paid models")
                && screen.contains("Quit without saving the key")
        );
        if scenario == "wizard-free-account-quota" {
            assert!(
                screen.contains("daily") && screen.contains("local"),
                "account-wide quota must disclose its cause and local reset time; screen was:\n{screen}"
            );
        } else {
            assert!(!screen.contains("daily reset"));
        }
        assert!(!wizard_config_path(root.path()).exists());
        assert!(server.ping_requests().iter().all(|m| m.ends_with(":free")));
        assert!(
            server
                .probe_requests()
                .iter()
                .all(|r| r["model"].as_str().unwrap().ends_with(":free"))
        );
        let before = server.all_http_requests();
        pty.send(b"\x1bOP");
        pty.wait_for("blocked scan help", |s| {
            s.contains("Help") && s.contains("Save my key and try again later")
        });
        pty.send(b"\x1b");
        pty.wait_for("help closes before decision", |s| {
            s.contains("No usable models right now") && !s.contains("Help ·")
        });
        pty.send(b"\r");
        assert_eq!(pty.wait_exit().exit_code(), 0);
        assert_eq!(
            server.all_http_requests(),
            before,
            "save-later must not rescan or validate again"
        );
        assert_restored(&pty);
        let settings = std::fs::read_to_string(wizard_config_path(root.path())).unwrap();
        assert_eq!(settings, "OPENROUTER_API_KEY=fixture-key\n");
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(wizard_config_path(root.path()))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        assert!(
            pty.contents().contains("Run squad again"),
            "saved-key exit must explain retry: {}",
            pty.contents()
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn blocked_free_setup_paid_choice_opens_fresh_priced_consent_before_paid_calls() {
    if pty_deadline::run_test(
        "blocked_free_setup_paid_choice_opens_fresh_priced_consent_before_paid_calls",
    ) {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let server = onramp_provider::OfflineServer::start("wizard-free-account-quota", 0, 0)
        .await
        .unwrap();
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_DAILY_MAX_USD", "17"),
            ("SQUAD_CATALOG", "off"),
            ("SQUAD_FX", "off"),
        ],
        120,
        42,
    );
    finish_recognized_populated_setup_key_check(&mut pty);
    pty.wait_for("first free consent", |s| s.contains("Free scan: $0.00"));
    pty.send(b"\r");
    pty.wait_for("account quota choices", |s| {
        s.contains("No usable models right now")
    });
    assert!(!wizard_config_path(root.path()).exists());
    let ping_before = server.ping_requests().len();
    let probe_before = server.probe_requests().len();
    pty.send(b"p");
    pty.wait_for("new funded paid consent", |s| {
        s.contains("Include paid models") && s.contains("> Enter/a")
    });
    assert!(!wizard_config_path(root.path()).exists());
    assert_eq!(server.ping_requests().len(), ping_before);
    assert_eq!(server.probe_requests().len(), probe_before);
    assert!(
        pty.contents().contains("Session limit: $17.00"),
        "the free scan must not erase the original approved session limit"
    );
    pty.send(b"\r");
    pty.wait_for("approved paid roster", |s| {
        s.contains("Choose models") && s.contains("Mid")
    });
    assert!(server.ping_requests().iter().any(|m| !m.ends_with(":free")));
    assert!(!wizard_config_path(root.path()).exists());
    // Normal final model selection is the other explicitly authorized save.
    pty.send(b"\r");
    pty.wait_for("normal paid setup saved and room opened", |screen| {
        screen.contains("What are you here to do?")
            || screen.contains("Input") && screen.contains("PAID:")
    });
    let settings = std::fs::read_to_string(wizard_config_path(root.path())).unwrap();
    assert!(settings.contains("OPENROUTER_API_KEY=fixture-key"));
    let members = settings
        .lines()
        .filter(|line| line.starts_with("SQUAD_MODEL_"))
        .collect::<Vec<_>>();
    assert_eq!(members.len(), 3);
    assert!(members.iter().all(|line| !line.ends_with(":free")));
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(
        std::fs::metadata(wizard_config_path(root.path()))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    assert!(!String::from_utf8_lossy(&pty.raw()).contains("fixture-key"));
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mixed_free_quota_keeps_the_actual_usable_model_selectable() {
    if pty_deadline::run_test("mixed_free_quota_keeps_the_actual_usable_model_selectable") {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let server = onramp_provider::OfflineServer::start("wizard-free-mixed-quota", 0, 0)
        .await
        .unwrap();
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_CATALOG", "off"),
            ("SQUAD_FX", "off"),
        ],
        120,
        42,
    );
    finish_recognized_populated_setup_key_check(&mut pty);
    pty.wait_for("mixed quota offers the one actually ready model", |s| {
        s.contains("Fewer than three ready models")
            && s.contains("1 models are ready for contests.")
            && s.contains("> Enter/u Use the ones that are ready (recommended)")
    });
    assert!(!pty.contents().contains("No usable models right now"));
    // Accept only the displayed free, ready-model selection. This acknowledges
    // the tournament quorum warning; it does not save or launch a contest.
    pty.send(b"\r");
    pty.wait_for("mixed quota normal picker", |s| s.contains("Choose models"));
    assert!(!pty.contents().contains("No usable models right now"));
    assert!(pty.contents().contains("1 ticked."));
    assert!(!wizard_config_path(root.path()).exists());
    assert!(server.ping_requests().iter().all(|m| m.ends_with(":free")));
    pty.send(b"\x1b");
    pty.wait_for("mixed picker Back reaches retained key", |s| {
        s.contains("OpenRouter key") && s.contains("Check this key")
    });
    pty.send(b"\x1b");
    pty.wait_for("cancel mixed quota setup", |s| {
        s.contains("Quit setup?") && s.contains("Continue setup")
    });
    pty.send(b"q");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn blocked_free_setup_cannot_use_an_unfunded_key_to_skip_paid_consent() {
    if pty_deadline::run_test("blocked_free_setup_cannot_use_an_unfunded_key_to_skip_paid_consent")
    {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let server = onramp_provider::OfflineServer::start("wizard-free-rate-limit", 0, 0)
        .await
        .unwrap();
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_CATALOG", "off"),
            ("SQUAD_FX", "off"),
        ],
        120,
        42,
    );
    finish_recognized_populated_setup_key_check(&mut pty);
    pty.wait_for("unfunded quota choices", |s| {
        s.contains("No usable models right now")
    });
    let pings = server.ping_requests().len();
    let probes = server.probe_requests().len();
    pty.send(b"p");
    pty.wait_for("paid requires funded key", |s| {
        s.contains("OpenRouter key") && s.contains("no paid credits")
    });
    assert!(pty.contents().contains("•••"));
    pty.send(b"\r");
    pty.wait_for(
        "same unfunded key remains an explicit funding decision",
        |s| s.contains("This key still has no paid credits"),
    );
    assert_eq!(server.ping_requests().len(), pings);
    assert_eq!(server.probe_requests().len(), probes);
    assert!(!pty.contents().contains("Choose models"));
    assert!(!wizard_config_path(root.path()).exists());
    pty.send(b"\x1b");
    pty.wait_for("unfunded exit choices", |s| s.contains("Quit setup?"));
    pty.send(b"q");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn typed_key_saved_after_quota_restarts_bare_without_authorizing_a_roster() {
    if pty_deadline::run_test(
        "typed_key_saved_after_quota_restarts_bare_without_authorizing_a_roster",
    ) {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let server = onramp_provider::OfflineServer::start("wizard-free-account-quota", 0, 0)
        .await
        .unwrap();
    // Neither launch supplies a process key, env-file flag, model override,
    // subcommand, or implicit resume. Only the credential typed below can survive.
    let extra = [
        ("OPENROUTER_BASE_URL", server.base_url.as_str()),
        ("SQUAD_TEST_NO_AUTO_RESUME", "1"),
        ("SQUAD_CATALOG", "off"),
        ("SQUAD_FX", "off"),
    ];
    let mut first = Pty::spawn_sized(root.path(), None, &extra, 120, 42);
    first.wait_for("empty first-run key entry", |s| {
        s.contains("Check this key") && !s.contains("Checking")
    });
    assert!(!first.contents().contains("•••"));
    assert_eq!(server.all_http_requests(), 0);
    first.send(b"fixture-key\r");
    first.wait_for("typed funded key free-first consent", |s| {
        s.contains("> Free scan: $0.00")
    });
    assert!(server.ping_requests().is_empty() && server.probe_requests().is_empty());
    first.send(b"\r");
    first.wait_for("typed key account quota save-later", |s| {
        s.contains("No usable models right now")
            && s.contains("> 1. [s] Save my key and try again later")
    });
    assert!(!wizard_config_path(root.path()).exists());
    first.send(b"\r");
    assert_eq!(first.wait_exit().exit_code(), 0);
    assert_restored(&first);
    let settings = std::fs::read_to_string(wizard_config_path(root.path())).unwrap();
    assert_eq!(settings, "OPENROUTER_API_KEY=fixture-key\n");
    let pings = server.ping_requests().len();
    let probes = server.probe_requests().len();
    drop(first);
    // The first scan may have created sessions.db. Opting out here is essential:
    // this is a real fresh invocation, never a synthetic `squad -r` recovery.
    let mut restarted = Pty::spawn_sized(root.path(), None, &extra, 120, 42);
    restarted.wait_for("bare restart loads saved masked credential", |s| {
        s.contains("Check this key") && s.contains("•••") && !s.contains("Checking")
    });
    assert!(!restarted.contents().contains("fixture-key"));
    assert!(!restarted.contents().contains("default roster includes"));
    restarted.send(b"\r");
    restarted.wait_for(
        "key-only settings never count as paid roster authority",
        |s| s.contains("> Free scan: $0.00") && s.contains("Optional paid scan (billed)"),
    );
    assert!(
        !restarted
            .contents()
            .contains("Include paid models for this saved room")
    );
    assert_eq!(server.ping_requests().len(), pings);
    assert_eq!(server.probe_requests().len(), probes);
    assert!(
        server
            .ping_requests()
            .iter()
            .all(|model| model.ends_with(":free"))
    );
    restarted.send(b"q");
    restarted.wait_for("bare restart exits through key choices", |s| {
        s.contains("OpenRouter key")
    });
    restarted.send(b"\x1b");
    restarted.wait_for("bare restart quit", |s| s.contains("Quit setup?"));
    restarted.send(b"q");
    assert_eq!(restarted.wait_exit().exit_code(), 0);
    assert_restored(&restarted);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_only_quota_try_later_never_claims_or_writes_a_saved_key() {
    if pty_deadline::run_test("session_only_quota_try_later_never_claims_or_writes_a_saved_key") {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let server = onramp_provider::OfflineServer::start("wizard-free-account-quota", 0, 0)
        .await
        .unwrap();
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_PTY_ENV_FILE", "/dev/null"),
            ("SQUAD_TEST_NO_AUTO_RESUME", "1"),
            ("SQUAD_CATALOG", "off"),
            ("SQUAD_FX", "off"),
        ],
        120,
        42,
    );
    pty.wait_for("null destination session-only choice", |s| {
        s.contains("Choose where to keep setup")
    });
    assert_eq!(server.all_http_requests(), 0);
    pty.send(b"\r");
    pty.wait_for("session-only empty key field", |s| {
        s.contains("Check this key") && s.contains("key stays in memory")
    });
    pty.send(b"fixture-key\r");
    pty.wait_for("session-only free-first consent", |s| {
        s.contains("> Free scan: $0.00")
    });
    pty.send(b"\r");
    pty.wait_for("honest session-only try-later choice", |s| {
        s.contains("No usable models right now") && s.contains("Try later (key is not saved)")
    });
    assert!(pty.contents().contains("forgotten on exit"));
    assert!(
        !pty.contents()
            .contains("Your validated key is saved privately")
    );
    pty.send(b"\r");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
    assert!(!wizard_config_path(root.path()).exists() && !root.path().join(".env").exists());
    let transcript = String::from_utf8_lossy(&pty.raw()).into_owned();
    assert!(!transcript.contains("A validated key was saved privately"));
    assert!(!transcript.contains("fixture-key"));
    assert!(
        server
            .ping_requests()
            .iter()
            .all(|model| model.ends_with(":free"))
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn blocked_free_setup_quit_or_interrupt_never_saves_the_validated_key() {
    if pty_deadline::run_test("blocked_free_setup_quit_or_interrupt_never_saves_the_validated_key")
    {
        return;
    }
    for (action, code) in [(b"q".as_slice(), 0), (b"\x03".as_slice(), 130)] {
        let root = tempfile::tempdir().unwrap();
        let server = onramp_provider::OfflineServer::start("wizard-free-account-quota", 0, 0)
            .await
            .unwrap();
        let mut pty = Pty::spawn_sized(
            root.path(),
            None,
            &[
                ("OPENROUTER_API_KEY", "fixture-key"),
                ("OPENROUTER_BASE_URL", &server.base_url),
                ("SQUAD_CATALOG", "off"),
                ("SQUAD_FX", "off"),
            ],
            120,
            42,
        );
        finish_recognized_populated_setup_key_check(&mut pty);
        pty.wait_for("no-write free scan consent", |s| {
            s.contains("> Free scan: $0.00")
        });
        assert!(!wizard_config_path(root.path()).exists());
        pty.send(b"\r");
        pty.wait_for("explicit key-save choice still unaccepted", |s| {
            s.contains("No usable models right now")
                && s.contains("Save my key and try again later")
        });
        assert!(!wizard_config_path(root.path()).exists());
        let before = server.all_http_requests();
        pty.send(action);
        assert_eq!(pty.wait_exit().exit_code(), code);
        assert_eq!(server.all_http_requests(), before);
        assert!(!wizard_config_path(root.path()).exists() && !root.path().join(".env").exists());
        assert!(!String::from_utf8_lossy(&pty.raw()).contains("fixture-key"));
        assert_restored(&pty);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn blocked_free_setup_explicit_key_save_preserves_all_model_settings() {
    if pty_deadline::run_test("blocked_free_setup_explicit_key_save_preserves_all_model_settings") {
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let server = onramp_provider::OfflineServer::start("wizard-free-account-quota", 0, 0)
        .await
        .unwrap();
    let path = root.path().join("explicit-settings.conf");
    let old = "# retain settings\nOPENROUTER_API_KEY=old-fixture\nSQUAD_MODEL_CLAUDE=anthropic/claude-haiku-5.5\nSQUAD_JUDGE_MODEL=baidu/ernie-5.5-flash-preview:free\nSQUAD_DAILY_MAX_USD=17\nSQUAD_USER_NAME=Preserved user\n";
    std::fs::write(&path, old).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
    let mut pty = Pty::spawn_sized(
        root.path(),
        None,
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", &server.base_url),
            ("SQUAD_PTY_ENV_FILE", path.to_str().unwrap()),
            ("SQUAD_PTY_COMMAND", "setup"),
            ("SQUAD_CATALOG", "off"),
            ("SQUAD_FX", "off"),
        ],
        120,
        42,
    );
    finish_recognized_populated_setup_key_check(&mut pty);
    pty.wait_for("existing room still requires scan authorization", |s| {
        s.contains("Free scan: $0.00") && s.contains("Include paid models")
    });
    assert_eq!(std::fs::read_to_string(&path).unwrap(), old);
    assert!(server.ping_requests().is_empty() && server.probe_requests().is_empty());
    pty.send(b"f");
    pty.wait_for("explicit save without rebuilding existing roster", |s| {
        s.contains("No usable models right now") && s.contains("Save my key and try again later")
    });
    assert_eq!(std::fs::read_to_string(&path).unwrap(), old);
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o640
    );
    pty.send(b"\r");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        old.replace("old-fixture", "fixture-key")
    );
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(pty.contents().contains("Run squad again"));
    assert!(
        server
            .ping_requests()
            .iter()
            .all(|model| model.ends_with(":free"))
    );
    assert!(!String::from_utf8_lossy(&pty.raw()).contains("fixture-key"));
    assert_restored(&pty);
}
