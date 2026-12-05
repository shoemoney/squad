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
    fn resize(&self, cols: u16, rows: u16) {
        self.master
            .as_ref()
            .unwrap()
            .resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        self.screen.lock().unwrap().screen_mut().set_size(
            std::num::NonZeroU16::new(rows).unwrap(),
            std::num::NonZeroU16::new(cols).unwrap(),
        );
    }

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
        s.contains("Free scan: $0.00")
            && if saved_paid {
                s.contains("Back (recommended)") && s.contains("Approve this exact paid scan")
            } else {
                s.contains("Optional paid scan (billed)")
            }
    });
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
    events.extend([
        ("Shift+Enter", b"\x1b[13;2u".as_slice()),
        ("Alt+Enter", b"\x1b[13;3u".as_slice()),
        ("Ctrl+Enter", b"\x1b[13;5u".as_slice()),
        ("Super+Enter", b"\x1b[13;9u".as_slice()),
        ("Repeat(Enter)", b"\x1b[13;1:2u".as_slice()),
    ]);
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
                && s.contains(if saved_paid {
                    "Approve this exact paid scan"
                } else {
                    "(billed)"
                })
                && !s.contains("Approve a model scan")
        });
    }
    // A fresh, advertised plain choice still starts the paid scan.
    pty.send(b"a");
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clipped_saved_paid_consent_help_describes_back_and_resize() {
    let root = tempfile::tempdir().unwrap();
    let server = scan_provider::OfflineServer::start("wizard-paid", 0, 0)
        .await
        .unwrap();
    let mut pty = consent(root.path(), &server.base_url, true, (80, 24));
    let clipped = |s: &str| {
        s.contains("> [Enter/Esc/q] Back (recommended)")
            && s.contains("Make the window taller or wider")
    };
    pty.resize(80, 6);
    pty.wait_for("saved-paid resize fallback", clipped);
    pty.send(b"a\x1bOP");
    pty.wait_for("Help opened in short viewport", |s| {
        s.contains("Terminal too small")
    });
    assert!(server.ping_requests().is_empty());
    assert!(server.probe_requests().is_empty());
    pty.resize(80, 24);
    pty.wait_for("Help describes the clipped consent controls", |s| {
        s.contains("Enter goes Back without checks") && s.contains("Make the window larger")
    });
    pty.resize(80, 6);
    pty.wait_for("Help remains open after shrinking", |s| {
        s.contains("Terminal too small")
    });
    pty.send(b"\x1b");
    pty.wait_for("clipped saved-paid consent restored", clipped);
    pty.send(b"\r");
    pty.wait_for("Enter consumed at 80×6", |s| !clipped(s));
    pty.resize(80, 24);
    pty.wait_for("Enter returns to key entry", |s| {
        s.contains("Check this key")
    });
    assert!(server.ping_requests().is_empty());
    assert!(server.probe_requests().is_empty());
    exit_setup(&mut pty);
}

fn assert_hidden_scan_keys_keep_clipped_consent(
    pty: &Pty,
    server: &scan_provider::OfflineServer,
    clipped: impl Fn(&str) -> bool,
) {
    pty.wait_for("clipped consent choices", &clipped);
    for &key in b"fa" {
        // Opening Help acknowledges that the preceding key was processed.
        pty.send(&[key, b'\x1b', b'O', b'P']);
        pty.wait_for("Help or an unintended scan", |screen| {
            (screen.contains("Terminal too small") || screen.contains("Resize · Ctrl+C"))
                || !server.ping_requests().is_empty()
                || !server.probe_requests().is_empty()
        });
        assert!(
            server.ping_requests().is_empty(),
            "hidden {} sent a ping",
            char::from(key)
        );
        assert!(
            server.probe_requests().is_empty(),
            "hidden {} sent a probe",
            char::from(key)
        );
        pty.send(b"\x1b");
        pty.wait_for("same clipped consent after Help", &clipped);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compact_saved_paid_ignores_hidden_scan_keys() {
    for (cols, rows) in [(20, 2), (30, 3), (17, 1)] {
        let root = tempfile::tempdir().unwrap();
        let server = scan_provider::OfflineServer::start("wizard-paid", 0, 0)
            .await
            .unwrap();
        let mut pty = consent(root.path(), &server.base_url, true, (80, 24));
        pty.resize(cols, rows);
        assert_hidden_scan_keys_keep_clipped_consent(&pty, &server, |screen| {
            if rows == 1 {
                return screen.contains("Resize · Esc Back");
            }
            screen.contains("> Back (recommended)")
                && screen.contains("↵/Esc Back · Resize")
                && !screen.contains("Free scan")
                && !screen.contains("Approve")
        });
        pty.resize(80, 24);
        pty.wait_for("restored consent", |screen| {
            screen.contains("Approve this exact paid scan")
        });
        assert!(server.ping_requests().is_empty());
        assert!(server.probe_requests().is_empty());
        pty.send(b"a");
        pty.wait_for("approved saved paid scan", |screen| {
            screen.contains("Choose models")
        });
        assert!(
            server
                .ping_requests()
                .iter()
                .any(|model| !model.ends_with(":free"))
        );
        exit_setup(&mut pty);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compact_free_first_resize_restores_paid_maximum_before_approval() {
    for (cols, rows) in [(20, 2), (30, 3), (17, 1)] {
        let root = tempfile::tempdir().unwrap();
        let server = scan_provider::OfflineServer::start("wizard-paid", 0, 0)
            .await
            .unwrap();
        let mut pty = consent(root.path(), &server.base_url, false, (80, 24));
        pty.resize(cols, rows);
        assert_hidden_scan_keys_keep_clipped_consent(&pty, &server, |screen| {
            if rows == 1 {
                return screen.contains("Resize · Esc Back");
            }
            screen.contains("> Free (recommended)") && screen.contains("↵ Esc Back · Resize")
        });
        pty.resize(80, 24);
        pty.wait_for("restored exact paid maximum", |screen| {
            screen.contains("Exact scan maximum: $")
                && screen.contains("Optional paid scan (billed)")
        });
        assert!(server.ping_requests().is_empty());
        assert!(server.probe_requests().is_empty());
        pty.send(b"a");
        pty.wait_for("approved scan", |screen| screen.contains("Choose models"));
        assert!(
            server
                .ping_requests()
                .iter()
                .any(|model| !model.ends_with(":free"))
        );
        exit_setup(&mut pty);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn narrow_setup_enter_checks_free_and_escape_goes_back() {
    for key in [b"\r".as_slice(), b"\x1b".as_slice()] {
        let root = tempfile::tempdir().unwrap();
        let server = scan_provider::OfflineServer::start("wizard-paid", 0, 0)
            .await
            .unwrap();
        let mut pty = consent(root.path(), &server.base_url, false, (80, 24));
        pty.resize(20, 2);
        pty.wait_for("compact setup choices", |s| {
            s.contains("> Free (recommended)") && s.contains("↵ Esc Back · Resize")
        });
        pty.send(key);
        pty.wait_for("key consumed at 20×2", |s| {
            !s.contains("> Free (recommended)")
        });
        pty.resize(80, 24);
        if key == b"\r" {
            pty.wait_for("free scan complete", |s| s.contains("Choose models"));
            assert!(!server.ping_requests().is_empty());
            assert!(
                server
                    .ping_requests()
                    .iter()
                    .all(|model| model.ends_with(":free"))
            );
        } else {
            pty.wait_for("back to key entry", |s| s.contains("Check this key"));
            assert!(server.ping_requests().is_empty());
            assert!(server.probe_requests().is_empty());
        }
        exit_setup(&mut pty);
    }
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
        (KeyCode::Enter, KeyModifiers::CONTROL, KeyEventKind::Press),
        (KeyCode::Enter, KeyModifiers::ALT, KeyEventKind::Press),
        (KeyCode::Enter, KeyModifiers::SUPER, KeyEventKind::Press),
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
    pty.send(b"\x1b[97;3u\x1b[97;5u\x1b[97;9u\x1b[97;1:2u\x1b[13;5u\x1b[13;3u\x1b[13;9u\x1b[13;2u\x1b[13;1:2u");
    pty.wait_for("decoder checked actual crossterm events", |s| {
        s.contains("KEY DECODER VERIFIED")
    });
    assert_eq!(pty.wait_exit().exit_code(), 0);
}

fn native_session_db(root: &Path) -> rusqlite::Connection {
    let data = root.join("data");
    let index = rusqlite::Connection::open_with_flags(
        data.join("sessions.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let id: String = index
        .query_row(
            "SELECT id FROM sessions ORDER BY opened DESC,id DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    rusqlite::Connection::open_with_flags(
        data.join("sessions").join(id).join("squad.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
}
async fn native_modified_enter_preserves_exact_quote(size: (u16, u16)) {
    let root = tempfile::tempdir().unwrap();
    let server = scan_provider::OfflineServer::start("happy", 0, 0)
        .await
        .unwrap();
    let extra = [
        ("OPENROUTER_API_KEY", "fixture-key"),
        ("OPENROUTER_BASE_URL", server.base_url.as_str()),
        ("SQUAD_MODEL_MEMBER0", "fixture/member0"),
        ("SQUAD_MODEL_MEMBER1", "fixture/member1"),
        ("SQUAD_MODEL_MEMBER2", "fixture/member2"),
        ("SQUAD_JUDGE_MODEL", "fixture/judge"),
        ("SQUAD_PING", "off"),
        ("SQUAD_ROUNDS", "1"),
        ("SQUAD_DAILY_MAX_USD", "200"),
        ("SQUAD_DEBATE_CONFIRM_USD", "0.000001"),
        ("SQUAD_FX", "off"),
        ("SQUAD_CATALOG", "off"),
    ];
    let mut pty = Pty::spawn_sized(root.path(), &extra, size.0, size.1);
    pty.wait_for("room start", |s| s.contains("What are you here to do?"));
    pty.send(b"\x07");
    pty.wait_for("expert start", |s| s.contains("[p]lan"));
    pty.send(b"@all $tournament Design an offline guard test\r");
    let native_review =
        |s: &str| s.contains("Preflight") && s.contains("Enter: Back") && s.contains("Y Run");
    pty.wait_for("complete native paid quote", native_review);
    let db = native_session_db(root.path());
    let quote = || {
        db.query_row("SELECT plan_id,plan_json FROM contests WHERE kind='tournament' ORDER BY rowid DESC LIMIT 1", [], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))).unwrap()
    };
    let frozen = quote();
    let raw: serde_json::Value = serde_json::from_str(&frozen.1).unwrap();
    assert_eq!(raw["base"]["planId"].as_str(), Some(frozen.0.as_str()));
    assert!(
        db.query_row(
            "SELECT EXISTS(SELECT 1 FROM events WHERE kind='tournament.preflight')",
            [],
            |row| row.get::<_, bool>(0)
        )
        .unwrap()
    );
    let count = |table: &str| {
        db.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get::<_, i64>(0)
        })
        .unwrap()
    };
    let receipts = count("receipts");
    assert_eq!(count("attempts"), 0);
    let calls = server.chat_log().len();
    for (label, bytes) in [
        ("Ctrl+Enter", b"\x1b[13;5u".as_slice()),
        ("Alt+Enter", b"\x1b[13;3u".as_slice()),
        ("Super+Enter", b"\x1b[13;9u".as_slice()),
        ("Shift+Enter", b"\x1b[13;2u".as_slice()),
    ] {
        pty.send(bytes);
        pty.send(b"\x1bOP");
        pty.wait_for("help processing barrier after modified Enter", |s| {
            s.contains("Help") && s.contains("Tab index")
        });
        assert_eq!(
            count("receipts"),
            receipts,
            "{label} produced a durable request receipt"
        );
        assert_eq!(count("attempts"), 0, "{label} started provider work");
        assert_eq!(quote(), frozen, "{label} changed the durable quote");
        assert_eq!(
            server.chat_log().len(),
            calls,
            "{label} called the local provider"
        );
        pty.send(b"\x1b");
        pty.wait_for("identical native quote after help closes", native_review);
        assert_eq!(
            quote(),
            frozen,
            "help close changed the quote after {label}"
        );
        assert_eq!(count("receipts"), receipts);
        assert_eq!(count("attempts"), 0);
    }
    pty.send(b"y");
    pty.wait_for("fresh plain y confirms that exact native plan", |_| {
        db.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE kind='contest.preflight.result' AND json_extract(payload,'$.planId')=?1 AND json_extract(payload,'$.status')='confirmed')", [&frozen.0], |row| row.get::<_,bool>(0)).unwrap()
    });
    pty.wait_for("approved plan starts local fixture work", |_| {
        count("attempts") > 0
    });
    let unrelated: i64 = db.query_row("SELECT COUNT(*) FROM events WHERE kind='contest.preflight.result' AND json_extract(payload,'$.status')='confirmed' AND json_extract(payload,'$.planId')!=?1", [&frozen.0], |row| row.get(0)).unwrap();
    assert_eq!(
        unrelated, 0,
        "fresh approval must bind only the displayed plan"
    );
    pty.send(b"\x03");
    pty.wait_for("work cancellation settles", |_| {
        db.query_row(
            "SELECT NOT EXISTS(SELECT 1 FROM work WHERE status IN ('queued','running'))",
            [],
            |row| row.get::<_, bool>(0),
        )
        .unwrap()
    });
    // A settled SQL cancellation can arrive before the App processes its feed.
    // Close the settled notice, then wait for the real idle controls before
    // sending the distinct quit intent. No deadline or financial assertion changes.
    pty.send(b"\x1b");
    pty.wait_for("idle controls after stopped work", |s| {
        s.contains("Ctrl+C quit") && !s.contains("Cancelling work")
    });
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn native_modified_enter_preserves_quote_and_zero_attempts_80x24() {
    native_modified_enter_preserves_exact_quote((80, 24)).await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn native_modified_enter_preserves_quote_and_zero_attempts_120x36() {
    native_modified_enter_preserves_exact_quote((120, 36)).await;
}

async fn raw_shorter_plan_enter_navigates_without_spending(size: (u16, u16)) {
    let root = tempfile::tempdir().unwrap();
    let server = scan_provider::OfflineServer::start("chaos-chain-paid", 0, 0)
        .await
        .unwrap();
    let extra = [
        ("OPENROUTER_API_KEY", "fixture-key"),
        ("OPENROUTER_BASE_URL", server.base_url.as_str()),
        ("SQUAD_MODEL_MEMBER0", "fixture/member0"),
        ("SQUAD_MODEL_MEMBER1", "fixture/member1"),
        ("SQUAD_MODEL_MEMBER2", "fixture/member2"),
        ("SQUAD_MODEL_MEMBER3", "fixture/member3"),
        ("SQUAD_JUDGE_MODEL", "fixture/judge"),
        ("SQUAD_PING", "off"),
        ("SQUAD_ROUNDS", "1"),
        ("SQUAD_DAILY_MAX_USD", "200"),
        ("SQUAD_DEBATE_CONFIRM_USD", "100"),
        ("SQUAD_FX", "off"),
        ("SQUAD_CATALOG", "off"),
    ];
    let mut pty = Pty::spawn_sized(root.path(), &extra, size.0, size.1);
    pty.wait_for("guided start", |s| s.contains("What are you here to do?"));
    pty.send(b"\r");
    pty.wait_for("guided build", |s| {
        s.contains("Compete to choose the best plan")
    });
    pty.send(b"\r");
    pty.wait_for("guided question", |s| s.contains("Type below"));
    let brief = "NO_CONSENSUS Design a bounded offline marketplace";
    pty.send(format!("{brief}\r").as_bytes());
    pty.wait_for("guided participants", |s| s.contains("Who takes part"));
    pty.send(b"\r");
    pty.wait_for("actual computed shorter-plan context repair", |s| {
        s.contains("Shorter plans for all 4 entrants")
            && s.contains("Currently selected:")
            && s.contains("forecast $")
    });
    let repair = pty.contents();
    let normalized = repair.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        normalized
            .contains("> 1. [1] Shorter plans for all 4 entrants (recommended) · forecast $0.04"),
        "the real context-repair row is a forecast, not paid authority: {repair}"
    );
    let db = native_session_db(root.path());
    let calls_before = (
        server.chat_log().len(),
        server.ping_requests().len(),
        server.probe_requests().len(),
    );
    let no_spend = || {
        let (attempts, holds, reserved): (i64, i64, i64) = db.query_row(
            "SELECT (SELECT COUNT(*) FROM attempts), (SELECT COUNT(*) FROM reservations), (SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily)", [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        ).unwrap();
        assert_eq!(
            (attempts, holds, reserved),
            (0, 0, 0),
            "review navigation must not start or reserve provider work"
        );
        assert_eq!(
            (
                server.chat_log().len(),
                server.ping_requests().len(),
                server.probe_requests().len()
            ),
            calls_before,
            "review navigation must not call a model"
        );
    };
    no_spend();
    pty.send(b"\r");
    pty.wait_for("whole-chain review reached without spending", |s| {
        // Run this assertion on every observed transition, including before the
        // complete whole-chain review has become visible.
        no_spend();
        s.contains("Whole guided path · before paid work")
            && s.contains("Cancel · keep the brief")
            && s.contains("Planned full-attempt bounds:")
            && !s.contains("Preflight")
    });
    no_spend();
    // Setup is deliberately deferred until the distinct review is approved.
    // Before approval, the durable pending request owns the retained brief.
    let pending: String = db.query_row(
        "SELECT pending_request_json FROM contests WHERE kind='tournament' ORDER BY rowid DESC LIMIT 1",
        [], |row| row.get(0),
    ).unwrap();
    let pending: serde_json::Value = serde_json::from_str(&pending).unwrap();
    let retained: squad_protocol::UserMessageInput =
        serde_json::from_value(pending["input"].clone()).unwrap_or_else(|error| {
            panic!("invalid frozen UserMessageInput: {error}; pending={pending:#}")
        });
    let frozen: String = db
        .query_row(
            "SELECT plan_json FROM contests WHERE kind='tournament' ORDER BY rowid DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let frozen: squad_protocol::TournamentPreflight = serde_json::from_str(&frozen).unwrap();
    let context = squad_protocol::parser::ParseContext {
        roster: frozen.base.participants,
        ..Default::default()
    };
    // Recovery can rebuild the native command with a newline after the mode.
    // Decode the saved contract with the real parser rather than assuming its
    // command spelling or whitespace; the prompt itself must remain exact.
    let parsed = squad_protocol::parser::parse(
        retained.text.as_str(),
        &squad_protocol::parser::SubmissionMeta {
            quote: retained.quote.unwrap_or_default(),
            reply_to: retained.reply_to.unwrap_or_default(),
        },
        &context,
    )
    .unwrap_or_else(|error| panic!("invalid frozen tournament: {error:?}; pending={pending:#}"));
    let squad_protocol::ParsedInput::Tournament { prompt, .. } = parsed else {
        panic!("expected frozen tournament, got {parsed:?}; pending={pending:#}");
    };
    assert_eq!(
        prompt, brief,
        "the frozen request must retain the exact original brief before approval"
    );
    let setups_before: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM events WHERE kind='tournament.setup'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        setups_before, 0,
        "navigation must not publish the future paid setup"
    );
    let plan: String = db
        .query_row(
            "SELECT plan_id FROM contests WHERE kind='tournament' ORDER BY rowid DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    // Enter navigates to the shorter plan without spending. The planner
    // requires explicit approval even when its frozen ceiling fits the limit.
    let screen = pty.contents();
    assert!(
        screen.contains("3/t/T") && screen.contains("Run"),
        "{screen}"
    );
    assert!(screen.contains("Enter Back"), "{screen}");
    assert!(
        screen.contains("> 4/q Cancel · keep the brief (recommended)"),
        "{screen}"
    );
    pty.send(b"t");
    pty.wait_for("explicit review approval starts this plan", |_| {
        db.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE kind='contest.preflight.result' AND json_extract(payload,'$.planId')=?1 AND json_extract(payload,'$.status')='confirmed') AND EXISTS(SELECT 1 FROM attempts)", [&plan], |row| row.get::<_,bool>(0)).unwrap()
    });
    let setup: String = db
        .query_row(
            "SELECT payload FROM events WHERE kind='tournament.setup' ORDER BY seq DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let setup: serde_json::Value = serde_json::from_str(&setup).unwrap();
    assert_eq!(
        setup["prompt"].as_str(),
        Some(brief),
        "approved setup must retain the exact original brief"
    );

    pty.send(b"\x03");
    pty.wait_for("stop approved work", |_| {
        db.query_row(
            "SELECT NOT EXISTS(SELECT 1 FROM work WHERE status IN ('queued','running'))",
            [],
            |row| row.get::<_, bool>(0),
        )
        .unwrap()
    });
    // A settled SQL cancellation can arrive before the App processes its feed.
    // Close the settled notice, then wait for the real idle controls before
    // sending the distinct quit intent. No deadline or financial assertion changes.
    pty.send(b"\x1b");
    pty.wait_for("idle controls after stopped work", |s| {
        s.contains("Ctrl+C quit") && !s.contains("Cancelling work")
    });
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn raw_shorter_plan_enter_only_reviews_80x24() {
    raw_shorter_plan_enter_navigates_without_spending((80, 24)).await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn raw_shorter_plan_enter_only_reviews_120x36() {
    raw_shorter_plan_enter_navigates_without_spending((120, 36)).await;
}
