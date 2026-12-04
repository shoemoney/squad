//! Real setup consent through an isolated PTY and localhost-only provider.
//! CSI-u inputs carry actual modifier and repeat kinds through Crossterm.
#![cfg(unix)]
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::{
    io::{Read, Write},
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

const WAIT: Duration = Duration::from_secs(30);
const POLL: Duration = Duration::from_millis(15);

struct Pty {
    root: std::path::PathBuf,
    child: Box<dyn Child + Send + Sync>,
    master: Option<Box<dyn MasterPty + Send>>,
    writer: Option<Arc<Mutex<Box<dyn Write + Send>>>>,
    reader_stop: Arc<std::sync::atomic::AtomicBool>,
    reader: Option<std::thread::JoinHandle<()>>,
    screen: Arc<Mutex<vt100::Parser>>,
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
    fn spawn_sized(root: &Path, extra: &[(&str, &str)], cols: u16, rows: u16) -> Self {
        Self::spawn_answering(root, extra, cols, rows, Answers::default())
    }

    fn spawn_answering(
        root: &Path,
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
        let decoder = extra
            .iter()
            .any(|(key, _)| *key == "SQUAD_PAID_SCAN_DECODE");
        let binary = if decoder {
            Some(std::env::current_exe().unwrap().into_os_string())
        } else {
            std::env::var_os("SQUAD_E2E_BINARY")
        }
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
        command.env("HOME", root);
        command.env("TERM", "xterm-256color");
        command.env("PATH", "/usr/bin:/bin");
        command.cwd(root);
        if decoder {
            command.args([
                "--exact",
                "decode_kitty_key_event_child",
                "--nocapture",
                "--test-threads=1",
            ]);
        } else {
            command.arg("--data-dir");
            command.arg(root.join("data"));
            if let Some((_, path)) = extra.iter().find(|(key, _)| *key == "SQUAD_PTY_ENV_FILE") {
                command.arg("--env-file");
                command.arg(*path);
            }
            if let Some((_, subcommand)) = extra.iter().find(|(key, _)| *key == "SQUAD_PTY_COMMAND")
            {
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
        let reader_stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stop = reader_stop.clone();
        let fd = pair.master.as_raw_fd().unwrap();
        let reader_thread = {
            let (writer, screen) = (writer.clone(), screen.clone());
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
                    screen.lock().unwrap().process(&buffer[..n]);
                    tail.extend_from_slice(&buffer[..n]);
                    // The background query is asynchronous and unfenced; the
                    // attributes query is its own request. Answer each when seen.
                    let background = tail.windows(6).any(|w| w == b"\x1b]11;?");
                    let attributes = tail.windows(3).any(|w| w == b"\x1b[c");
                    let keyboard = tail.windows(4).any(|w| w == b"\x1b[?u");
                    if background || attributes || keyboard {
                        let mut reply = Vec::new();
                        if background {
                            reply.extend_from_slice(answers.background.unwrap_or_default());
                        }
                        if keyboard {
                            reply.extend_from_slice(b"\x1b[?3u");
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

    fn send(&self, bytes: &[u8]) {
        let mut writer = self.writer.as_ref().unwrap().lock().unwrap();
        writer.write_all(bytes).unwrap();
        writer.flush().unwrap();
    }

    fn contents(&self) -> String {
        self.screen.lock().unwrap().screen().contents()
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

#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod scan_provider;

fn consent(root: &Path, base: &str, saved_paid: bool, size: (u16, u16)) -> Pty {
    let settings = root.join("fixture-settings.conf");
    if saved_paid {
        std::fs::write(&settings, "OPENROUTER_API_KEY=fixture-key\nSQUAD_MODEL_CLAUDE=anthropic/claude-haiku-5.5\nSQUAD_JUDGE_MODEL=anthropic/claude-haiku-5.5\nSQUAD_DAILY_MAX_USD=150\n").unwrap();
        // Saved room consent derives from the durable active-roster class,
        // not from model-setting text alone. Seed the exact SavedRoster wire
        // schema used by sessions::remember_config, matching the loaded config.
        let options = squad_protocol::config::LoadOptions {
            env_file: Some(settings.clone()),
            data_dir: Some(root.join("data")),
            working_dir: root.into(),
            config_dir: Some(root.join("config")),
            default_data_dir: root.join("data"),
        };
        let config = squad_protocol::SquadConfig::load_with_env(
            &options,
            &std::collections::BTreeMap::from([(
                "OPENROUTER_API_KEY".into(),
                "fixture-key".into(),
            )]),
        )
        .unwrap();
        let members: Vec<_> = config
            .agents
            .iter()
            .map(|agent| {
                serde_json::json!({
                    "nick": agent.nick, "model": agent.model, "effort": agent.reasoning_effort,
                })
            })
            .collect();
        let roster = serde_json::json!({"members": members, "judge": config.judge.model,
            "judge_effort": config.judge.reasoning_effort, "paid": true});
        std::fs::create_dir_all(&config.data_dir).unwrap();
        std::fs::write(
            config.data_dir.join("session-roster.json"),
            serde_json::to_vec(&roster).unwrap(),
        )
        .unwrap();
    }
    let mut extra = vec![
        ("OPENROUTER_API_KEY", "fixture-key"),
        ("OPENROUTER_BASE_URL", base),
        ("SQUAD_FX", "off"),
        ("SQUAD_CATALOG", "off"),
        ("SQUAD_PTY_COMMAND", "setup"),
    ];
    if saved_paid {
        extra.push(("SQUAD_PTY_ENV_FILE", settings.to_str().unwrap()));
    }
    let pty = Pty::spawn_sized(root, &extra, size.0, size.1);
    pty.wait_for("populated key or consent", |s| {
        s.contains("Free scan: $0.00")
            || (s.contains("Check this key") && s.contains("•••") && !s.contains("Checking"))
    });
    if !pty.contents().contains("Free scan: $0.00") {
        pty.send(b"\r");
    }
    pty.wait_for("real paid-scan consent", |s| {
        s.contains("Free scan: $0.00") && s.contains("(billed)")
    });
    assert_eq!(
        pty.contents()
            .contains("Include paid models for this saved room"),
        saved_paid,
        "{}",
        pty.contents()
    );
    pty
}
fn exit_setup(pty: &mut Pty) {
    pty.send(b"\x03");
    pty.wait_for("explicit setup exit", |s| {
        s.contains("Quit setup?") || s.contains("Continue setup")
    });
    pty.send(b"q");
    assert_eq!(
        pty.wait_exit().exit_code(),
        130,
        "Quit setup is an intentional cancellation"
    );
}

async fn rejects_nonplain_approval(size: (u16, u16), saved_paid: bool) {
    let root = tempfile::tempdir().unwrap();
    let server = scan_provider::OfflineServer::start("wizard-paid", 0, 0)
        .await
        .unwrap();
    let mut pty = consent(root.path(), &server.base_url, saved_paid, size);
    let mut events: Vec<(&str, &[u8])> = vec![
        ("Alt+a", b"\x1b[97;3u"),
        ("Ctrl+a", b"\x1b[97;5u"),
        ("Super+a", b"\x1b[97;9u"),
        ("Repeat(a)", b"\x1b[97;1:2u"),
        ("Release(a)", b"\x1b[97;1:3u"),
    ];
    if saved_paid {
        events.extend([
            ("Shift+Enter", b"\x1b[13;2u".as_slice()),
            ("Alt+Enter", b"\x1b[13;3u".as_slice()),
            ("Ctrl+Enter", b"\x1b[13;5u".as_slice()),
            ("Super+Enter", b"\x1b[13;9u".as_slice()),
            ("Repeat(Enter)", b"\x1b[13;1:2u".as_slice()),
        ]);
    }
    // Each independently named red reaches a different unintended input first.
    let first = match (saved_paid, size.0) {
        (false, 80) => "Alt+a",
        (false, _) => "Repeat(a)",
        (true, 80) => "Shift+Enter",
        (true, _) => "Repeat(Enter)",
    };
    let start = events
        .iter()
        .position(|(label, _)| *label == first)
        .unwrap();
    events.rotate_left(start);
    for (label, bytes) in events {
        assert!(server.ping_requests().is_empty() && server.probe_requests().is_empty());
        pty.send(bytes);
        // A following F1 event is a processing barrier, not a fixed sleep.
        pty.send(b"\x1bOP");
        pty.wait_for("consent help barrier or unintended scan", |s| {
            s.contains("Approve a model scan")
                || !server.ping_requests().is_empty()
                || !server.probe_requests().is_empty()
        });
        assert!(
            server.ping_requests().is_empty() && server.probe_requests().is_empty(),
            "{label} must not leave consent or invoke any model: {}",
            pty.contents()
        );
        assert!(
            pty.contents().contains("Approve a model scan"),
            "{label}: {}",
            pty.contents()
        );
        pty.send(b"\x1b");
        pty.wait_for("same consent after help", |s| {
            s.contains("Free scan: $0.00")
                && s.contains("(billed)")
                && !s.contains("Approve a model scan")
        });
    }
    // A fresh, advertised plain choice still starts the paid scan.
    pty.send(if saved_paid { b"\r" } else { b"a" });
    pty.wait_for("explicit paid scan completed", |s| {
        s.contains("Choose models") && s.contains("PAID")
    });
    assert!(
        server
            .ping_requests()
            .iter()
            .any(|model| !model.ends_with(":free")),
        "a fresh advertised choice must reach paid model checking"
    );
    exit_setup(&mut pty);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn paid_scan_rejects_modified_and_repeat_a_80x24() {
    rejects_nonplain_approval((80, 24), false).await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn paid_scan_rejects_modified_and_repeat_a_120x36() {
    rejects_nonplain_approval((120, 36), false).await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn saved_paid_scan_rejects_modified_and_repeat_enter_80x24() {
    rejects_nonplain_approval((80, 24), true).await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn saved_paid_scan_rejects_modified_and_repeat_enter_120x36() {
    rejects_nonplain_approval((120, 36), true).await;
}

#[test]
fn decode_kitty_key_event_child() {
    if std::env::var_os("SQUAD_PAID_SCAN_DECODE").is_none() {
        return;
    }
    use crossterm::{
        event::{Event, KeyCode, KeyEventKind, KeyModifiers},
        terminal::{disable_raw_mode, enable_raw_mode},
    };
    enable_raw_mode().unwrap();
    println!("KEY DECODER READY");
    let expected = [
        (KeyCode::Char('a'), KeyModifiers::ALT, KeyEventKind::Press),
        (
            KeyCode::Char('a'),
            KeyModifiers::CONTROL,
            KeyEventKind::Press,
        ),
        (KeyCode::Char('a'), KeyModifiers::SUPER, KeyEventKind::Press),
        (KeyCode::Char('a'), KeyModifiers::NONE, KeyEventKind::Repeat),
        (KeyCode::Enter, KeyModifiers::SHIFT, KeyEventKind::Press),
        (KeyCode::Enter, KeyModifiers::NONE, KeyEventKind::Repeat),
    ];
    for (code, modifiers, kind) in expected {
        let event = crossterm::event::read().unwrap();
        assert!(
            matches!(event, Event::Key(key) if key.code == code && key.modifiers == modifiers && key.kind == kind),
            "expected {code:?}/{modifiers:?}/{kind:?}, decoded {event:?}"
        );
    }
    disable_raw_mode().unwrap();
    println!("KEY DECODER VERIFIED");
}
#[test]
fn kitty_sequences_decode_real_modifiers_and_repeat_events() {
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn_sized(root.path(), &[("SQUAD_PAID_SCAN_DECODE", "1")], 80, 24);
    pty.wait_for("decoder ready", |s| s.contains("KEY DECODER READY"));
    pty.send(b"\x1b[97;3u\x1b[97;5u\x1b[97;9u\x1b[97;1:2u\x1b[13;2u\x1b[13;1:2u");
    pty.wait_for("decoder checked actual crossterm events", |s| {
        s.contains("KEY DECODER VERIFIED")
    });
    assert_eq!(pty.wait_exit().exit_code(), 0);
}
