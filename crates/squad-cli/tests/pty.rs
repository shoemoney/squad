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

struct Pty {
    child: Box<dyn Child + Send + Sync>,
    master: Box<dyn MasterPty + Send>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    screen: Arc<Mutex<vt100::Parser>>,
    raw: Arc<Mutex<Vec<u8>>>,
}

/// A test that ends with the room still running (Ctrl+C sent, nothing awaited) must not leave
/// `squad` behind: once its terminal is gone, nothing tells it to quit. Kill and reap it here.
impl Drop for Pty {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            if let Some(pid) = self.child.process_id() {
                let _ = std::process::Command::new("kill")
                    .args(["-KILL", &pid.to_string()])
                    .status();
            }
            let _ = self.child.wait();
        }
    }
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
        let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_squad"));
        command.env_clear();
        command.env("HOME", root);
        command.env("TERM", "xterm-256color");
        command.env("PATH", "/usr/bin:/bin");
        command.cwd(root);
        command.arg("--data-dir");
        command.arg(root.join("data"));
        // Recovery tests explicitly resume the last session after the first launch.
        if root.join("data/sessions.db").exists() {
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
        {
            let (writer, screen, raw) = (writer.clone(), screen.clone(), raw.clone());
            std::thread::spawn(move || {
                let mut buffer = [0u8; 8192];
                // Terminal capability probes get an answer a real emulator would give.
                let mut tail = Vec::new();
                while let Ok(n) = reader.read(&mut buffer) {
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
            });
        }
        Self {
            child,
            master: pair.master,
            writer,
            screen,
            raw,
        }
    }

    fn send(&self, bytes: &[u8]) {
        let mut writer = self.writer.lock().unwrap();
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
                return;
            }
            assert!(
                !deadline.expired(),
                "{}; {what}; screen was:\n{contents}",
                deadline.error()
            );
            std::thread::sleep(POLL);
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

    /// Wait until the raw byte count stops changing across consecutive polls.
    fn drain(&self) {
        let deadline =
            squad_test_support::Deadline::new(Duration::from_secs(2), "pty.rs completion");
        let mut last = usize::MAX;
        let mut stable = 0;
        while !deadline.expired() && stable < 5 {
            let len = self.raw.lock().unwrap().len();
            stable = if len == last { stable + 1 } else { 0 };
            last = len;
            std::thread::sleep(Duration::from_millis(10));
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
        let termios = self.master.get_termios().expect("termios");
        let flags = libc::termios::from(termios).c_lflag;
        flags & libc::ICANON != 0 && flags & libc::ECHO != 0
    }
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
    assert!(show > hide, "cursor shown after the last hide");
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
    screen.contains("SQUAD   /")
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
    assert!(pty.contents().contains(&session.id));
    pty.send(b"@all hello");
    pty.wait_for("the draft in the input", |s| s.contains("@all hello"));
    pty.send(b"\r");
    pty.wait_for("both streamed replies", |s| {
        s.contains("fixture answer") && s.matches("fixture answer").count() >= 2
    });
    assert!(!pty.contents().contains("PRIVATE REASONING"));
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
    assert!(hint.contains("a bare squad starts a new one."), "{hint}");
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
    let mut pty = Pty::spawn(root.path(), Some(&server), &[]);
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
    pty.signal("HUP");
    let status = pty.wait_exit();
    drop(pty);
    // The process is gone (wait_exit has a deadline), however it handled the hangup.
    eprintln!("hangup exit status: {status:?}");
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

    // Next start: a fresh provider answers, and the interrupted work completes.
    let fresh = provider(vec![
        fake_openrouter::streaming("Recovered alpha answer", "stop"),
        fake_openrouter::streaming("Recovered beta answer", "stop"),
    ])
    .await;
    let mut pty = Pty::spawn(root.path(), Some(&fresh), &[]);
    pty.wait_for("recovered replies", |s| s.matches("Recovered").count() >= 2);
    // Visible deltas precede the provider finish/usage and durable result commit.
    let deadline = squad_test_support::Deadline::new(WAIT, "pty.rs recovered work commit");
    while work_statuses(root.path())
        .iter()
        .any(|(_, status)| status != "completed")
    {
        deadline.check("recovered work never committed");
        std::thread::sleep(POLL);
    }
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
    let recovered = work_statuses(root.path());
    assert!(
        recovered.iter().all(|(_, status)| status == "completed"),
        "interrupted work completed after restart: {recovered:?}"
    );
    assert!(integrity_ok(root.path()));
    // A clean shutdown leaves no write-ahead log behind.
    assert!(!session_dir(root.path()).join("squad.db-wal").exists());
}

#[test]
fn missing_key_prints_the_message_and_never_enters_the_alternate_screen() {
    if pty_deadline::run_test(
        "missing_key_prints_the_message_and_never_enters_the_alternate_screen",
    ) {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(root.path(), None, &[]);
    let status = pty.wait_exit();
    assert_eq!(status.exit_code(), 3);
    let screen = pty.contents();
    assert!(
        screen
            .contains("OPENROUTER_API_KEY is required. Add it to .env or the process environment."),
        "screen was:\n{screen}"
    );
    for expected in [
        "https://openrouter.ai/keys",
        "OS config file:",
        "Setup file:",
        "set -C",
        "squad doctor",
    ] {
        assert!(
            String::from_utf8_lossy(&pty.raw()).contains(expected),
            "missing {expected}"
        );
    }
    let raw = pty.raw();
    assert!(
        last(&raw, b"\x1b[?1049h").is_none(),
        "alternate screen never entered"
    );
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
    let coloured = Pty::spawn(other.path(), Some(&server), &[("COLORTERM", "truecolor")]);
    coloured.wait_for("the room to render", ready_screen);
    assert!(
        any_colour(&coloured),
        "colour is used when NO_COLOR is unset"
    );
    coloured.send(b"\x03");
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
                .set_delay(Duration::from_secs(5)),
        )
        .mount(&provider.server)
        .await;
    let root = tempfile::tempdir().unwrap();
    let started = Instant::now();
    let mut pty = Pty::spawn(root.path(), Some(&provider), &[]);
    pty.wait_for("startup checklist", |s| {
        s.contains("Resolving 3 models") && s.contains("Ctrl+C to quit") && s.contains("judge")
    });
    // Leave scheduling slack in CI; the measured local first frame is reported
    // separately. A five-second catalog must never gate terminal output.
    assert!(started.elapsed() < Duration::from_secs(2));
    let cancel = Instant::now();
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 130);
    assert!(cancel.elapsed() < Duration::from_secs(2));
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
    provider.catalog(fake_openrouter::catalog()).await;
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
        s.contains(&format!("✓ a → {MODEL}")) && s.contains("⏳ b") && s.contains("✓ judge")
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
        let pty = Pty::spawn(root.path(), Some(&server), &vars);
        pty.wait_for("the room to render", ready_screen);
        assert!(
            !String::from_utf8_lossy(&pty.raw()).contains("\x1b]11;?"),
            "{vars:?} must not probe"
        );
        pty.send(b"\x03");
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
        let pty = Pty::spawn_answering(root.path(), Some(&server), &extra, 100, 32, white);
        pty.wait_for("the room to render", ready_screen);
        pty.wait_for("the divider", |s| s.contains("Input"));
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
    let proxy = tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let upstream = upstream.clone();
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
    pty.wait_exit();
    drop(pty);
    proxy.abort();
    let fresh = provider(vec![fake_openrouter::streaming(
        "RECOVERED_SIGNAL_REPLY",
        "stop",
    )])
    .await;
    fresh
        .generation(
            "signal-original",
            serde_json::json!({"tokens_prompt":11,"tokens_completion":17,"total_cost":0.000045}),
        )
        .await;
    let mut resumed = Pty::spawn(root.path(), Some(&fresh), &[]);
    resumed.wait_for("recovered signal reply", |s| {
        s.contains("RECOVERED_SIGNAL_REPLY")
    });
    resumed.send(b"\x03");
    assert_eq!(resumed.wait_exit().exit_code(), 0);
    let db = rusqlite::Connection::open(session_dir(root.path()).join("squad.db")).unwrap();
    let calls: i64 = db
        .query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))
        .unwrap();
    assert_eq!(calls, 2, "original call and the authorized recovery call");
    let rows: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM attempts WHERE reported_cost_micros IS NOT NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        rows, 2,
        "each provider call has exactly one durable accounting row"
    );
    let spent: i64 = db
        .query_row("SELECT SUM(spent_micros) FROM spend_daily", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(
        spent, 90,
        "two distinct calls charged once each, with no duplicate settlement"
    );
    assert_eq!(
        fresh.captured_bodies().await.len(),
        1,
        "one recovery dispatch"
    );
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
    let base = server.base_url();
    let mut pty = Pty::spawn(
        root.path(),
        None,
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", &base),
        ],
    );
    pty.wait_for("the default roster upgrade notice", |s| {
        s.contains("Squad 0.6.0 added @perplexity")
    });
    let screen = pty.contents();
    for expected in [
        "$0.018",
        "$3/M",
        "$15/M",
        "@all",
        "remove",
        "SQUAD_MODEL_CLAUDE",
        "Enter to continue",
    ] {
        assert!(screen.contains(expected), "{expected}: {screen}");
    }
    assert!(server.captured_bodies().await.is_empty());
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 130);
    assert_restored(&pty);
}
