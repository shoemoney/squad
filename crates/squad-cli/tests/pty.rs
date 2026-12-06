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

fn paid_scan_approval_screen(screen: &str) -> bool {
    screen.contains("Approve this exact paid scan") && screen.contains("Exact scan maximum:")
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
        s.contains("Status details") && s.contains(&format!("Session: {}", session.id))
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

fn cancelled_unknown_usage(root: &Path) -> i64 {
    let db = rusqlite::Connection::open_with_flags(
        session_dir(root).join("squad.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    db.query_row(
        "SELECT COUNT(DISTINCT json_extract(payload,'$.workId')) FROM events
         WHERE kind='usage.record' AND json_extract(payload,'$.outcome')='cancelled'
         AND json_extract(payload,'$.providerMetadata.resultUnknown')=1",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

fn wait_for_unknown_results(pty: &Pty, expected: i64) {
    pty.wait_for(
        "interrupted work retained without automatic resend",
        |screen| {
            if !screen.contains("Cost unknown")
                || !screen.contains("may remain billable")
                || !screen.contains("Output stopped")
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
        interrupted.iter().all(|(_, status)| status == "cancelled"),
        "interrupted work was not durably cancelled: {interrupted:?}"
    );

    assert_eq!(cancelled_unknown_usage(root.path()), 2);
    let fresh = provider(vec![]).await;
    let mut pty = Pty::spawn(root.path(), Some(&fresh), &[]);
    pty.wait_for("retained possible charge", |screen| {
        screen.contains("Cost unknown")
    });
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
    let recovered = work_statuses(root.path());
    assert_eq!(
        recovered,
        [
            ("a".into(), "cancelled".into()),
            ("b".into(), "cancelled".into())
        ]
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

#[path = "support/canonical_pty_audit.rs"]
mod canonical_pty_audit;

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
            && screen.contains("Enter/Esc Back (recommended) · Y Run")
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
    let scan_starts = |dir: &Path| -> rusqlite::Result<i64> {
        rusqlite::Connection::open_with_flags(
            dir.join("squad.db"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )?
        .query_row(
            "SELECT COUNT(*) FROM admission_starts WHERE job_id LIKE 'setup-scan:%' AND state='settled'",
            [],
            |r| r.get(0),
        )
    };
    let source = session_dir(root.path());
    pty.wait_for("initial room with opened store", |s| {
        s.contains("Input") && s.contains("FREE:") && scan_starts(&source).is_ok()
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
            && scan_starts(&destination.data_dir).is_ok()
    });
    assert_eq!(session_dir(root.path()), destination.data_dir);
    let source_before = scan_starts(&source).unwrap();
    let destination_before = scan_starts(&destination.data_dir).unwrap();
    pty.send(b"/models\r");
    pty.wait_for("destination picker", |s| s.contains("Choose models"));
    assert!(
        scan_starts(&destination.data_dir).unwrap() > destination_before,
        "scan must use destination ledger"
    );
    assert_eq!(
        scan_starts(&source).unwrap(),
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

#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod guided_offline;
#[path = "support/guided_pty.rs"]
mod guided_pty;

fn review_latest(path: &Path) -> serde_json::Value {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .next_back()
        .map(|record| record["state"].clone())
        .unwrap_or(serde_json::Value::Null)
}
#[test]
fn dumb_terminal_refuses_fullscreen_before_configuration() {
    // Isolate this PTY as the other terminal journeys do. The portable-pty
    // openpty/CLOEXEC interval can leak a slave into a concurrent fork in the
    // test parent and prevent the unchanged strict reader-EOF check.
    if pty_deadline::run_test("dumb_terminal_refuses_fullscreen_before_configuration") {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(root.path(), None, &[("TERM", "dumb")]);
    assert_eq!(pty.wait_exit().exit_code(), 0);
    let raw = pty.raw();
    let text = String::from_utf8_lossy(&raw);
    assert!(text.contains("Plain mode has no interactive menus yet"));
    assert!(!text.contains("open a terminal"));
    assert!(text.contains("squad modes"));
    assert!(text.contains("squad run plan"));
    assert!(!text.contains("\x1b[?1049h"));
    assert!(!root.path().join("data").exists());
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
    pty.wait_for(
        "session C saved paid scan consent",
        paid_scan_approval_screen,
    );
    assert!(
        pty.contents()
            .contains("> [Enter/Esc/q] Back (recommended)")
    );
    pty.send(b"a");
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
            .contains("The data folder writer-version marker could not be saved")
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
    pty.wait_for("new funded paid consent", paid_scan_approval_screen);
    assert!(
        pty.contents()
            .contains("> [Enter/Esc/q] Back (recommended)")
    );
    assert!(!wizard_config_path(root.path()).exists());
    assert_eq!(server.ping_requests().len(), ping_before);
    assert_eq!(server.probe_requests().len(), probe_before);
    assert!(
        pty.contents().contains("Session limit: $17.00"),
        "the free scan must not erase the original approved session limit"
    );
    pty.send(b"a");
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
    pty.wait_for("mixed quota normal picker", |s| {
        s.contains("Choose models") && s.contains("1 ticked.")
    });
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
