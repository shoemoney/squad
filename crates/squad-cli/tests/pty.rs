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

struct Pty {
    child: Box<dyn Child + Send + Sync>,
    master: Box<dyn MasterPty + Send>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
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
        let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_squad"));
        command.env_clear();
        if provider.is_some() {
            command.env("SQUAD_PING", "off");
        }
        command.env("HOME", root);
        command.env("TERM", "xterm-256color");
        command.env("PATH", "/usr/bin:/bin");
        command.cwd(root);
        command.arg("--data-dir");
        command.arg(root.join("data"));
        if let Some((_, subcommand)) = extra.iter().find(|(key, _)| *key == "SQUAD_PTY_COMMAND") {
            command.arg(*subcommand);
        }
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
        let deadline = Instant::now() + WAIT;
        loop {
            let contents = self.contents();
            if ready(&contents) {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {what}; screen was:\n{contents}"
            );
            std::thread::sleep(POLL);
        }
    }

    fn wait_exit(&mut self) -> portable_pty::ExitStatus {
        let deadline = Instant::now() + WAIT;
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                // Let the reader drain what the child wrote before it exited.
                self.drain();
                return status;
            }
            assert!(
                Instant::now() < deadline,
                "process did not exit; screen was:\n{}",
                self.contents()
            );
            std::thread::sleep(POLL);
        }
    }

    /// Wait until the raw byte count stops changing across consecutive polls.
    fn drain(&self) {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut last = usize::MAX;
        let mut stable = 0;
        while Instant::now() < deadline && stable < 5 {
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
    let deadline = Instant::now() + WAIT;
    while server.captured_bodies().await.len() < 2 {
        assert!(
            Instant::now() < deadline,
            "provider never received both requests; screen:\n{}",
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
fn missing_key_starts_masked_wizard_and_quit_restores_terminal_without_saving() {
    if pty_deadline::run_test(
        "missing_key_starts_masked_wizard_and_quit_restores_terminal_without_saving",
    ) {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(root.path(), None, &[]);
    pty.wait_for("setup key screen", |screen| {
        screen.contains("Creating a key is free") && screen.contains("Esc Quit")
    });
    pty.send(b"offline-masked-value");
    pty.wait_for("masked field", |screen| screen.contains("•••"));
    assert!(!String::from_utf8_lossy(&pty.raw()).contains("offline-masked-value"));
    pty.send(b"\x1b");
    let status = pty.wait_exit();
    assert_eq!(status.exit_code(), 130);
    assert!(!root.path().join(".config/squad/.env").exists());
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
        s.contains("Terminal too small: 60×15. Required: 80×24.")
    });
    assert!(pty.contents().contains("Resize to continue"));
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
        let deadline = Instant::now() + WAIT;
        while !overridden
            && divider_cell(&pty).map(|(colour, _)| colour) != Some(expected)
            && Instant::now() < deadline
        {
            std::thread::sleep(POLL);
        }
        let (colour, _) = divider_cell(&pty).expect("divider");
        assert_eq!(colour, expected, "{extra:?}");
        pty.send(b"\x03");
    }
}

#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod onramp_provider;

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
                && s.contains("smartest free one")
                && s.contains("FREE")
                && s.contains("paid models need credits")
        });
        let screen = pty.contents();
        assert!(screen.contains("FREE") && screen.contains("paid models need credits"));
        assert!(server.ping_requests().iter().all(|m| m.ends_with(":free")));
        onramp_capture(&format!("wizard-picker-{width}x{height}-{theme}"), &pty);
        pty.send(b"\r");
        pty.wait_for("free room", |s| s.contains("FREE:") && s.contains("Input"));
        onramp_capture(&format!("free-room-{width}x{height}-{theme}"), &pty);
        let config = root.path().join(".config/squad/.env");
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
    pty.send(b"o");
    pty.wait_for("browser fallback", |s| s.contains("Copy this link"));
    pty.send(b"bad-fixture-key\r");
    pty.wait_for("rejected key", |s| s.contains("Key rejected"));
    pty.send(b"fixture-key\r");
    pty.wait_for("model picker", |s| s.contains("Choose models"));
    pty.send(b"q");
    assert_eq!(pty.wait_exit().exit_code(), 130);
    assert!(!root.path().join(".config/squad/.env").exists());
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
        s.contains("Choose models") && s.contains("not found")
    });
    pty.send(b"\r");
    pty.wait_for("minimum selection remedy", |s| s.contains("choose 1 to 12"));
    onramp_capture("wizard-all-failed-80x24", &pty);
    pty.send(b"\x1b");
    pty.wait_for("back to key", |s| {
        s.contains("OpenRouter key") && s.contains("Nothing saved")
    });
    pty.send(b"\x1b");
    assert_eq!(pty.wait_exit().exit_code(), 130);
    assert!(!root.path().join(".config/squad/.env").exists());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wizard_paid_scan_needs_consent_and_enforces_twelve_seats() {
    if pty_deadline::run_test("wizard_paid_scan_needs_consent_and_enforces_twelve_seats") {
        return;
    }
    let server = onramp_provider::OfflineServer::start("wizard-paid", 0, 0)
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
    pty.wait_for("paid scan consent", |s| s.contains("Include paid defaults"));
    assert!(server.ping_requests().is_empty());
    onramp_capture("paid-scan-consent-80x24", &pty);
    pty.send(b"a");
    pty.wait_for("paid candidates", |s| {
        s.contains("Choose models") && s.contains("PAID")
    });
    pty.send(b"\r");
    pty.wait_for("maximum remedy", |s| {
        s.contains("Selected 14") && s.contains("1 to 12")
    });
    onramp_capture("picker-too-many-80x24", &pty);
    pty.send(b"f\r");
    pty.wait_for("free room after paid scan", |s| {
        s.contains("FREE:") && s.contains("Input")
    });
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
    quit.wait_for("consent", |s| s.contains("Include paid defaults"));
    quit.send(b"q");
    assert_eq!(quit.wait_exit().exit_code(), 130);
    assert!(!fresh.path().join(".config/squad/.env").exists());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn startup_ping_recovery_cases_at_both_sizes() {
    if pty_deadline::run_test("startup_ping_recovery_cases_at_both_sizes") {
        return;
    }
    for (scenario, reason, theme, can_continue) in [
        ("ping-member-failed", "not found", "dark", true),
        ("ping-rate-limited", "rate limited", "light", true),
        ("ping-timeout", "timed out", "mono", true),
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
                ("SQUAD_PING_TIMEOUT_SECONDS".into(), "1".into()),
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
            assert_eq!(text.contains("c Continue"), can_continue);
            assert!(text.contains("r Retry") && text.contains("q Quit"));
            if !can_continue {
                assert!(text.contains("at least 1 working member"));
            }
            onramp_capture(&format!("{scenario}-{width}x{height}-{theme}"), &pty);
            if scenario == "ping-member-failed" {
                pty.send(b"c");
                pty.wait_for("explicit continue without failed member", |s| {
                    s.contains("Input") && !s.contains("Model check needs attention")
                });
                pty.send(b"\x03");
                assert_eq!(pty.wait_exit().exit_code(), 0);
            } else {
                pty.send(b"q");
                assert_eq!(pty.wait_exit().exit_code(), 130);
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
    pty.wait_for("CLI model picker", |s| {
        s.contains("Choose models") && s.contains("FREE")
    });
    pty.send(b"\r");
    pty.wait_for("room after squad setup", |s| {
        s.contains("FREE:") && s.contains("Input")
    });
    assert_eq!(server.ping_requests().len(), 8);
    onramp_capture("setup-command-room-80x24", &pty);
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert!(pty.cooked());
}
