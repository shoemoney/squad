#![cfg(unix)]
#![allow(dead_code, clippy::duplicate_mod)]
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
#[path = "../src/plain_document.rs"]
mod plain_reading;
use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use std::{
    io::{Read, Write},
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

struct Plain {
    child: Box<dyn portable_pty::Child + Send + Sync>,
    master: Box<dyn portable_pty::MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    output: Arc<Mutex<Vec<u8>>>,
    offset: usize,
    sent: Vec<String>,
    reader_stop: Arc<std::sync::atomic::AtomicBool>,
    reader_thread: Option<std::thread::JoinHandle<()>>,
}
impl Plain {
    fn start(root: &Path, base: &str, resume: bool, budget: &str) -> Self {
        Self::start_setup(root, base, resume, budget, false)
    }
    fn start_setup(root: &Path, base: &str, resume: bool, budget: &str, setup: bool) -> Self {
        Self::start_options(root, base, resume, budget, setup, false, false)
    }
    fn start_options(
        root: &Path,
        base: &str,
        resume: bool,
        budget: &str,
        setup: bool,
        human_review: bool,
        ping: bool,
    ) -> Self {
        Self::start_parameters(
            root,
            base,
            resume,
            budget,
            setup,
            (human_review, ping, None),
        )
    }
    fn start_parameters(
        root: &Path,
        base: &str,
        resume: bool,
        budget: &str,
        setup: bool,
        flags: (bool, bool, Option<&str>),
    ) -> Self {
        Self::start_parameters_with_free_member(root, base, resume, budget, setup, flags, false)
    }

    fn start_parameters_with_free_member(
        root: &Path,
        base: &str,
        resume: bool,
        budget: &str,
        setup: bool,
        flags: (bool, bool, Option<&str>),
        free_member: bool,
    ) -> Self {
        let (human_review, ping, threshold) = flags;
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: 24,
                cols: 80,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let mut command = CommandBuilder::new(
            std::env::var_os("SQUAD_PLAIN_TEST_BINARY")
                .unwrap_or_else(|| env!("CARGO_BIN_EXE_squad").into()),
        );
        command.env_clear();
        for (key, value) in squad_test_support::isolated_process_environment() {
            command.env(key, value);
        }
        command.env("HOME", root);
        command.env("PATH", "/usr/bin:/bin");
        command.env("TERM", "dumb");
        if !setup {
            command.env("OPENROUTER_API_KEY", "fixture-key");
        }
        command.env("OPENROUTER_BASE_URL", base);
        command.env("SQUAD_CATALOG", "off");
        command.env("SQUAD_PING", if ping { "on" } else { "off" });
        command.env("SQUAD_ROUNDS", "1");
        command.env("SQUAD_GRILL_ROUNDS", "1");
        if human_review {
            command.env("SQUAD_PRD_HUMAN_REVIEW", "1");
        }
        command.env("SQUAD_DAILY_MAX_USD", budget);
        // Navigation journeys can accept the disclosed operation bound. The
        // financial-policy journeys supply a specific lower threshold.
        command.env("SQUAD_CONFIRM_USD", threshold.unwrap_or("20000"));
        command.env("SQUAD_DEBATE_CONFIRM_USD", threshold.unwrap_or("20000"));
        command.env("SQUAD_JUDGE_MODEL", "fixture/judge");
        for i in 0..6 {
            command.env(
                format!("SQUAD_MODEL_MEMBER{i}"),
                if i == 0 && free_member {
                    "fixture/member0:free".into()
                } else {
                    format!("fixture/member{i}")
                },
            );
        }
        command.cwd(root);
        command.args(["--plain", "--env-file"]);
        if setup {
            command.arg(root.join("setup.env"));
        } else {
            command.arg("/dev/null");
        }
        command.arg("--data-dir");
        command.arg(root.join("data"));
        if resume {
            command.arg("-r");
        }
        let child = pair.slave.spawn_command(command).unwrap();
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader().unwrap();
        let writer = pair.master.take_writer().unwrap();
        let output = Arc::new(Mutex::new(Vec::new()));
        let target = output.clone();
        let reader_stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stopped = reader_stop.clone();
        let master_fd = pair.master.as_raw_fd().expect("Unix PTY descriptor");
        let reader_thread = std::thread::spawn(move || {
            let mut buf = [0; 8192];
            while !stopped.load(std::sync::atomic::Ordering::Acquire) {
                let mut ready = filedescriptor::pollfd {
                    fd: master_fd,
                    events: filedescriptor::POLLIN,
                    revents: 0,
                };
                // The owning master outlives this joined reader, including on hangup.
                if filedescriptor::poll(
                    std::slice::from_mut(&mut ready),
                    Some(Duration::from_millis(100)),
                )
                .unwrap_or(0)
                    == 0
                {
                    continue;
                }
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => target.lock().unwrap().extend_from_slice(&buf[..n]),
                }
            }
        });
        Self {
            child,
            master: pair.master,
            writer,
            output,
            offset: 0,
            sent: Vec::new(),
            reader_stop,
            reader_thread: Some(reader_thread),
        }
    }
    fn hangup(&mut self) {
        self.reader_stop
            .store(true, std::sync::atomic::Ordering::Release);
        self.reader_thread.take().unwrap().join().unwrap();
        self.writer = Box::new(std::io::sink());
        let replacement = native_pty_system()
            .openpty(PtySize {
                rows: 24,
                cols: 80,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        // Closing every master descriptor creates an actual terminal hangup;
        // no process signal or EOF keystroke substitutes for this event.
        self.master = replacement.master;
        drop(replacement.slave);
    }
    fn resize(&self, rows: u16, cols: u16) {
        self.master
            .resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.output.lock().unwrap()).into_owned()
    }
    fn until(&mut self, needle: &str) -> String {
        let deadline = Instant::now() + Duration::from_secs(90);
        let mut decisions = String::new();
        loop {
            let text = self.text();
            // Existing journeys type a literal answer after asking for its entry
            // label. Select the explicit custom-text step when the new numbered
            // decision precedes it; tests of defaults wait for Choice instead.
            if needle.ends_with(':') && needle != "Choice:" {
                let marker = format!("{} choices", needle.trim_end_matches(':'));
                if let Some(index) = text[self.offset..].find(&marker)
                    && let Some(choice) = text[self.offset + index..].find("Choice:")
                {
                    let end = self.offset + index + choice + "Choice:".len();
                    let decision = &text[self.offset..end];
                    assert!(
                        decision.contains("1. ")
                            && decision.contains("(default)")
                            && decision.contains("(recommended)"),
                        "Missing numbered recommended default: {decision}"
                    );
                    assert!(
                        (decision.contains("2. Enter custom")
                            || decision.contains("2. Enter a hidden key"))
                            && decision.contains("3. Back")
                            && decision.contains("4. Quit"),
                        "Missing text entry or navigation: {decision}"
                    );
                    decisions.push_str(decision);
                    self.offset = end;
                    self.send("2\n");
                    continue;
                }
            }
            if let Some(index) = text[self.offset..].find(needle) {
                let end = self.offset + index + needle.len();
                decisions.push_str(&text[self.offset..end]);
                let result = decisions;
                self.offset = end;
                assert!(!text.contains('\x1b'), "escape sequence: {text}");
                return result;
            }
            assert!(
                self.child.try_wait().unwrap().is_none(),
                "child exited while waiting for {needle}: {text}"
            );
            assert!(Instant::now() < deadline, "waiting for {needle}: {text}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    fn until_question(&mut self) -> String {
        let deadline = Instant::now() + Duration::from_secs(90);
        loop {
            let text = self.text();
            for label in ["Answer:", "Models (default shown):"] {
                if text[self.offset..].contains(&format!("{} choices", label.trim_end_matches(':')))
                {
                    return self.until(label);
                }
            }
            let needles = ["Choice:", "Answer:", "Models (default shown):"];
            if let Some(needle) = needles
                .iter()
                .filter_map(|needle| {
                    text[self.offset..]
                        .find(needle)
                        .map(|index| (index, *needle))
                })
                .min_by_key(|(index, _)| *index)
                .map(|(_, needle)| needle)
            {
                return self.until(needle);
            }
            assert!(Instant::now() < deadline, "No next question: {text}");
            assert!(self.child.try_wait().unwrap().is_none(), "Exited: {text}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    fn send(&mut self, text: &str) {
        self.sent.push(text.to_owned());
        self.writer.write_all(text.as_bytes()).unwrap();
        self.writer.flush().unwrap();
    }
    fn finish(&mut self, code: u32) {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert_eq!(status.exit_code(), code, "{}", self.text());
                break;
            }
            assert!(
                Instant::now() < deadline,
                "child did not exit: {}",
                self.text()
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(!self.text().contains('\x1b'));
        let output = self.output.lock().unwrap();
        for (index, byte) in output.iter().enumerate() {
            assert!(
                *byte != b'\r' || output.get(index + 1) == Some(&b'\n'),
                "Carriage return outside a line ending"
            );
        }
        drop(output);
        assert!(
            self.output
                .lock()
                .unwrap()
                .iter()
                .all(|byte| !byte.is_ascii_control() || matches!(*byte, b'\n' | b'\r')),
            "Unexpected terminal control byte"
        );
    }
}
impl Drop for Plain {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        self.reader_stop
            .store(true, std::sync::atomic::Ordering::Release);
        if let Some(reader) = self.reader_thread.take() {
            let _ = reader.join();
        }
    }
}

// Fresh preliminary replies have their own price-bearing approval, before
// the later Debate/Grill quote and answer selection.
fn approve_preliminary_replies(p: &mut Plain) {
    let quote = p.until("Choice:");
    assert!(quote.contains("Approve preliminary replies"), "{quote}");
    assert!(
        quote.contains("Cost bound up to ")
            && quote.contains("Remaining daily limit")
            && quote.contains("dollars"),
        "{quote}"
    );
    assert!(
        quote.contains("1. ") && quote.contains("(default) (recommended)"),
        "{quote}"
    );
    p.send("\n");
}

// Inspect the delivered document, rather than treating a save notification as
// evidence that the requested mode produced its promised outcome.
fn saved_documents(root: &Path) -> String {
    let documents = std::fs::read_dir(root)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "md"))
        .map(|entry| std::fs::read_to_string(entry.path()).unwrap())
        .collect::<Vec<_>>();
    assert!(!documents.is_empty(), "No Markdown deliverable saved");
    documents.join("\n")
}

// A stage notification alone cannot establish the guided chain. Require a
// different file for each stage and the fixture's actual delivered contents.
fn assert_saved_chain(root: &Path) {
    let files = std::fs::read_dir(root)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "md"))
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                std::fs::read_to_string(entry.path()).unwrap(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        files.len(),
        5,
        "Expected five distinct saved stages: {files:?}"
    );
    let stages: [(&str, &[&str]); 4] = [
        (
            "-blown-up.md",
            &["Any outsider submits requests.", "Mitigation:"],
        ),
        (
            "-patched.md",
            &["PATCHED_CHAIN_PLAN", "requests now require authorization"],
        ),
        (
            "-nancy.md",
            &[
                "Require authenticated requests",
                "named operator before release",
            ],
        ),
        (
            "-prd.md",
            &[
                "Deploy the public status page",
                "HTTP request",
                "Restart test",
            ],
        ),
    ];
    for (suffix, expected) in stages {
        let matching = files
            .iter()
            .filter(|(name, _)| name.ends_with(suffix))
            .collect::<Vec<_>>();
        assert_eq!(matching.len(), 1, "Expected one {suffix} stage: {files:?}");
        for text in expected {
            assert!(
                matching[0].1.contains(text),
                "{suffix} is missing {text:?}: {}",
                matching[0].1
            );
        }
    }
    let initial = files
        .iter()
        .filter(|(name, _)| {
            !["-blown-up.md", "-patched.md", "-nancy.md", "-prd.md"]
                .iter()
                .any(|suffix| name.ends_with(suffix))
        })
        .collect::<Vec<_>>();
    assert_eq!(initial.len(), 1, "Expected one initial Tournament result");
    assert!(
        initial[0].1.contains("SOURCE_fixture/"),
        "Initial champion missing: {}",
        initial[0].1
    );
}

fn assert_mode_outcome(root: &Path, mode: &str) {
    let document = saved_documents(root);
    let expected: &[&str] = match mode {
        "forge" => &["Fused deliverable with the best opening."],
        "forecast" => &["55", "Public production release"],
        "decide" => &["Build", "Validate cost estimates"],
        "negotiate" => &["Ask about priorities", "Cash pressure is inferred"],
        "survey" => &["Testing catches regressions.", "Models share blind spots"],
        "blow_it_up" => &["Any outsider submits requests.", "Mitigation:"],
        "tune" => &["PROMPT improved and concise", "Held-out case"],
        "trace" => &["Keep the service reliable.", "Source findings"],
        "rank" => &[
            "Supported by the pairwise comparisons",
            "Close gaps are uncertain",
        ],
        "crosscheck" => &["Missing handling", "Add a concrete control"],
        "probe" => &["No checks performed", "Read the light"],
        "grill" => &["A complete revised plan with bounded queues and backpressure."],
        _ => panic!("No content contract for {mode}"),
    };
    for expected in expected {
        assert!(
            document.to_lowercase().contains(&expected.to_lowercase()),
            "{mode} deliverable is missing {expected:?}: {document}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn guided_chain_enter_only_and_resume() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_parameters(
            root.path(),
            &base,
            false,
            "200",
            false,
            (false, false, Some("200")),
        );
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        let task = p.until("Choice:");
        assert!(task.contains("Task choices"), "{task}");
        p.send("\n");
        let participants = p.until("Choice:");
        assert!(
            participants.contains("Participants choices"),
            "{participants}"
        );
        p.send("\n");
        let mut prd = false;
        for _ in 0..160 {
            let chunk = p.until("Choice:");
            if p.text().matches("Saved file:").count() >= 5 {
                prd = true;
            }
            if prd && chunk.contains("Next step") {
                p.send("quit\n");
                break;
            }
            p.send("\n");
        }
        assert!(prd, "{}", p.text());
        assert_eq!(p.sent.last().map(String::as_str), Some("quit\n"));
        assert!(
            p.sent[..p.sent.len() - 1].iter().all(|line| line == "\n"),
            "The Enter-only chain used other input: {:?}",
            p.sent
        );
        p.finish(0);
        let transcript = p.text();
        if let Some(path) = std::env::var_os("SQUAD_PLAIN_TRANSCRIPT") {
            std::fs::write(path, &transcript).unwrap();
        }
        assert!(transcript.contains("Saved file:"));
        assert!(transcript.contains("Patch"));
        assert!(transcript.contains("Stage: Tournament. Round 1."));
        let patch_numbers = transcript
            .lines()
            .filter(|line| line.contains("Patch."))
            .filter_map(|line| {
                line.split_once(". ")
                    .and_then(|(number, _)| number.parse::<usize>().ok())
            })
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(patch_numbers, std::collections::BTreeSet::from([106]));
        assert!(transcript.contains("Negative Nancy"));
        assert_saved_chain(root.path());
        let mut resumed = Plain::start_parameters(
            root.path(),
            &base,
            true,
            "200",
            false,
            (false, false, Some("200")),
        );
        resumed.until("Choice:");
        resumed.send("quit\n");
        resumed.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn twelve_modes_have_saved_results_without_escape_sequences() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        for mode in [
            "forge",
            "forecast",
            "decide",
            "negotiate",
            "survey",
            "blow_it_up",
            "tune",
            "trace",
            "rank",
            "crosscheck",
            "probe",
            "grill",
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut p = Plain::start(root.path(), &base, false, "200");
            p.until("Choice:");
            p.send("\n");
            let mode_menu = p.until("Choice:");
            assert!(
                mode_menu.contains("blow it up") && !mode_menu.contains("blow_it_up"),
                "{mode_menu}"
            );
            p.send(&format!("{mode}\n"));
            p.until("Task:");
            p.send("Build a reliable task service -- Keep it simple\n");
            p.until("Participants:");
            p.send("\n");
            if mode == "grill" {
                approve_preliminary_replies(&mut p);
            }
            if ["tune", "trace", "rank", "crosscheck"].contains(&mode) {
                p.until("Material:");
                p.send("\n");
            }
            for _ in 0..40 {
                let chunk = p.until("Choice:");
                if chunk.contains("Saved file:") || p.text().contains("Saved file:") {
                    p.send("quit\n");
                    break;
                }
                if mode == "grill" && chunk.contains("Choose answers") {
                    assert!(
                        p.text().find("Answer from member1.").unwrap()
                            < p.text().find("Choose answers").unwrap(),
                        "Grill lead selection precedes preliminary answers"
                    );
                    p.send("2\n");
                } else {
                    p.send("\n");
                }
            }
            assert!(p.text().contains("Saved file:"), "{mode}: {}", p.text());
            p.finish(0);
            assert_mode_outcome(root.path(), mode);
        }
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn help_budget_refusal_and_interrupt_leave_resumable_session() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "0.000001");
        p.until("Choice:");
        p.send("?\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Task:");
        p.send("\n");
        p.until("Participants:");
        p.send("\n");
        p.until("Choice:");
        assert!(
            p.text().contains("not started") || p.text().contains("Work stopped"),
            "{}",
            p.text()
        );
        p.send("\x03");
        p.finish(130);
        assert!(
            p.text()
                .lines()
                .any(|line| line.trim() == "squad --plain -r")
        );
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn first_run_hides_key_and_saves_free_roster() {
    let server = offline::OfflineServer::start("wizard-free", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
        p.until("Key:");
        p.send("fixture-secret-only-for-setup\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Models (default shown):");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("forge\n");
        p.until("Task:");
        p.send("\n");
        p.until("Participants:");
        p.send("\n");
        for _ in 0..30 {
            p.until("Choice:");
            if p.text().contains("Saved file:") {
                p.send("quit\n");
                break;
            }
            p.send("\n");
        }
        p.finish(0);
        assert!(p.text().contains("Saved file:"), "{}", p.text());
        assert!(!p.text().contains("fixture-secret-only-for-setup"));
        assert!(p.text().contains("Setup saved"));
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(root.path().join("setup.env"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn interrupt_at_each_initial_prompt_and_resume() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        for stage in 0..4 {
            let root = tempfile::tempdir().unwrap();
            let mut p = Plain::start(root.path(), &base, false, "200");
            p.until("Choice:");
            if stage > 0 {
                p.send("\n");
                p.until("Choice:");
            }
            if stage > 1 {
                p.send("\n");
                p.until("Task:");
            }
            if stage > 2 {
                p.send("\n");
                p.until("Participants:");
                p.send("\n");
                p.until("Choice:");
            }
            p.send("\x03");
            p.finish(130);
            assert!(p.text().contains("Interrupted."));
            if stage > 0 {
                let mut resumed = Plain::start(root.path(), &base, true, "200");
                resumed.until("Choice:");
                resumed.send("quit\n");
                resumed.finish(0);
            }
        }
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
        p.until("Key:");
        p.send("\x03");
        p.finish(130);
        assert!(!root.path().join("setup.env").exists());
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn member_failure_keeps_results_and_offers_recovery() {
    let server = offline::OfflineServer::start("one-member-offline", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("forge\n");
        p.until("Task:");
        p.send("Write a service announcement\n");
        p.until("Participants:");
        p.send("\n");
        let mut retried = false;
        let mut first_saved = String::new();
        for _ in 0..100 {
            let chunk = p.until("Choice:");
            if chunk.contains("Next step") || chunk.contains("Recovery") {
                assert!(p.text().contains("member0 failed"), "{}", p.text());
                if !retried {
                    first_saved = saved_documents(root.path());
                    assert!(
                        first_saved.contains("Fused deliverable with the best opening."),
                        "Healthy first result missing: {first_saved}"
                    );
                    let retry = chunk
                        .lines()
                        .find(|line| {
                            line.contains("Rematch.")
                                || line.contains("Retry.")
                                || line.contains("Retry with ")
                        })
                        .and_then(|line| line.trim().split_once(". "))
                        .and_then(|(number, _)| number.parse::<usize>().ok())
                        .expect("Recovery must expose a numbered retry");
                    p.send(&format!("{retry}\n"));
                    retried = true;
                    continue;
                }
                if p.text().matches("Saved file:").count() >= 2 {
                    let after = saved_documents(root.path());
                    assert!(
                        after
                            .matches("Fused deliverable with the best opening.")
                            .count()
                            >= 2,
                        "Retry did not save another healthy result: {after}"
                    );
                    assert!(
                        after.contains(&first_saved),
                        "Retry discarded healthy original result"
                    );
                    p.send("quit\n");
                    p.finish(0);
                    return;
                }
            }
            p.send("\n");
        }
        panic!(
            "retry did not complete and preserve healthy results: {}",
            p.text()
        );
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn human_pause_and_two_answer_selection_are_line_oriented() {
    let server = offline::OfflineServer::start("human-steps", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        for mode in ["readback", "debug", "debate", "census"] {
            let root = tempfile::tempdir().unwrap();
            let mut p = Plain::start(root.path(), &base, false, "200");
            p.until("Choice:");
            p.send("\n");
            p.until("Choice:");
            p.send(&format!("{mode}\n"));
            p.until("Task:");
            p.send(if mode == "readback" {
                "The service retains records. The operator deletes backups. The client retries requests.\n"
            } else {
                "The resolver returned no address. The operator checks DNS.\n"
            });
            p.until("Participants:");
            p.send("\n");
            if mode == "debate" {
                approve_preliminary_replies(&mut p);
            }
            for _ in 0..60 {
                let chunk = p.until("Choice:");
                if p.text().contains("Saved file:") {
                    p.send("quit\n");
                    p.finish(0);
                    break;
                }
                if chunk.contains("Human input") && mode == "debug" {
                    p.send("2\n");
                    p.until("Answer:");
                    p.send("O1 resolver returned no address\n");
                } else {
                    p.send("\n");
                }
            }
            assert!(p.text().contains("Saved file:"), "{mode}: {}", p.text());
            let delivered = saved_documents(root.path());
            match mode {
                "readback" => assert!(delivered.contains("3 open items"), "{delivered}"),
                "debug" => assert!(delivered.to_lowercase().contains("isolated"), "{delivered}"),
                "census" => assert!(delivered.contains("pass 2") && delivered.contains("No backup process"), "{delivered}"),
                "debate" => assert!(delivered.contains("member0") && delivered.contains("member1"), "{delivered}"),
                _ => unreachable!(),
            }
            if mode == "debate" {
                assert!(p.text().contains("Choose answers"));
                assert!(
                    p.text().find("Answer from member0.").unwrap()
                        < p.text().find("Choose answers").unwrap()
                );
            }
            if mode == "debug" {
                assert!(p.text().contains("Human input"));
            }
        }
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn interrupt_setup_roster_and_save_prompts_without_writing_credentials() {
    let server = offline::OfflineServer::start("wizard-free", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        for stage in 0..3 {
            let root = tempfile::tempdir().unwrap();
            let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
            p.until("Key:");
            p.send("fixture-hidden-key\n");
            p.until("Choice:");
            if stage > 0 {
                p.send("\n");
                p.until("Choice:");
                p.send("\n");
                p.until("Models (default shown):");
            }
            if stage > 1 {
                p.send("\n");
                p.until("Choice:");
            }
            p.send("\x03");
            p.finish(130);
            assert!(!p.text().contains("fixture-hidden-key"));
            assert!(!root.path().join("setup.env").exists());
        }
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn interrupt_document_section_result_quote_and_human_prompts() {
    let server = offline::OfflineServer::start("human-steps", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        for target in ["document", "section", "result", "quote", "human", "answer"] {
            let root = tempfile::tempdir().unwrap();
            let mut p = Plain::start(root.path(), &base, false, "200");
            p.until("Choice:");
            p.send("\n");
            p.until("Choice:");
            let mode = if target == "human" || target == "answer" {
                "debug"
            } else {
                "tournament"
            };
            p.send(&format!("{mode}\n"));
            p.until("Task:");
            p.send("DNS resolution fails\n");
            p.until("Participants:");
            p.send("\n");
            for _ in 0..40 {
                let chunk = p.until("Choice:");
                if chunk.contains("Human input") {
                    if target == "answer" {
                        p.send("2\n");
                        p.until("Answer:");
                    }
                    break;
                }
                if chunk.contains("Read document") {
                    match target {
                        "document" => break,
                        "section" => {
                            p.send("2\n");
                            p.until("Choice:");
                            break;
                        }
                        _ => p.send("3\n"),
                    }
                } else if chunk.contains("Next step") {
                    if target == "quote" {
                        p.send("\n");
                        p.until("Choice:");
                    }
                    break;
                } else {
                    p.send("\n");
                }
            }
            p.send("\x03");
            p.finish(130);
            assert!(
                p.text()
                    .lines()
                    .any(|line| line.trim() == "squad --plain -r")
            );
            let mut resumed = Plain::start(root.path(), &base, true, "200");
            resumed.until("Choice:");
            resumed.send("quit\n");
            resumed.finish(0);
        }
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn startup_failure_has_recovery_and_saved_sessions_can_be_listed() {
    let server = offline::OfflineServer::start("catalog-down", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        let failed = p.until("Choice:");
        assert!(failed.contains("Opening models failed"), "{failed}");
        assert!(failed.contains("Retry opening models") && failed.contains("Change models"));
        p.send("\x03");
        p.finish(130);
        let mut listed = Plain::start(root.path(), &base, false, "200");
        listed.until("Choice:");
        listed.send("2\n");
        let sessions = listed.until("Choice:");
        assert!(
            sessions.contains("Sessions") && sessions.contains("opened"),
            "{sessions}"
        );
        listed.send("back\n");
        listed.until("Choice:");
        listed.send("quit\n");
        listed.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn resume_after_attack_continues_patch_nancy_and_prd() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_parameters(
            root.path(),
            &base,
            false,
            "200",
            false,
            (false, false, Some("200")),
        );
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Task:");
        p.send("\n");
        p.until("Participants:");
        p.send("\n");
        for _ in 0..60 {
            let chunk = p.until("Choice:");
            if p.text().matches("Saved file:").count() >= 2 && chunk.contains("Next step") {
                p.send("quit\n");
                break;
            }
            p.send("\n");
        }
        p.finish(0);
        let mut resumed = Plain::start_parameters(
            root.path(),
            &base,
            true,
            "200",
            false,
            (false, false, Some("200")),
        );
        let menu = resumed.until("Choice:");
        assert!(
            menu.contains("Next step") && menu.contains("Patch."),
            "{menu}"
        );
        resumed.send("\n");
        for _ in 0..100 {
            let chunk = resumed.until("Choice:");
            if resumed.text().matches("Saved file:").count() >= 3 && chunk.contains("Next step") {
                resumed.send("quit\n");
                break;
            }
            resumed.send("\n");
        }
        resumed.finish(0);
        let text = resumed.text();
        assert!(
            text.contains("-patched.md") && text.contains("-nancy.md") && text.contains("-prd.md"),
            "{text}"
        );
        assert_saved_chain(root.path());
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn text_answers_are_literal_and_cancelled_requests_keep_the_draft() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        for mode in ["forge", "forecast", "decide"] {
            for (typed, expected) in [
                ("1", "1"),
                ("2", "2"),
                ("3", "3"),
                ("\\back", "back"),
                ("\\quit", "quit"),
                ("", "Build a task service"),
                (
                    "@member0 @member1 @member2 task line one\\nline two",
                    "task line one\r\nline two",
                ),
            ] {
                let root = tempfile::tempdir().unwrap();
                let mut p = Plain::start(root.path(), &base, false, "200");
                p.until("Choice:");
                p.send("\n");
                p.until("Choice:");
                p.send(&format!("{mode}\n"));
                p.until("Task:");
                p.send(&format!("{typed}\n"));
                p.until("Participants:");
                p.send("\n");
                let preview = p.until("Choice:");
                assert!(preview.contains("Cost preview"), "{preview}");
                p.send("2\n");
                let draft = p.until("Choice:");
                let target = if typed.starts_with("@member0") {
                    "@member0 @member1 @member2"
                } else {
                    "@all"
                };
                assert!(
                    draft.contains(&format!("{target} ${mode} {expected}\r\n")),
                    "{draft}"
                );
                assert!(
                    draft.contains("Edit request")
                        && draft.contains("Run request")
                        && draft.contains("Discard request"),
                    "{draft}"
                );
                p.send("quit\n");
                p.finish(0);
            }
        }
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn setup_quota_requires_an_explicit_save_and_destination_precedes_key() {
    let server = offline::OfflineServer::start("wizard-free-account-quota", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        for save in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
            p.until("Key:");
            p.send("fixture-key\n");
            p.until("Choice:");
            p.send("\n");
            p.until("Choice:");
            assert!(!root.path().join("setup.env").exists());
            p.send("\n");
            let quota = p.until("Choice:");
            assert!(
                quota.contains("Free model quota exhausted")
                    && quota.contains("Choose paid models"),
                "{quota}"
            );
            assert!(!root.path().join("setup.env").exists());
            p.send(if save { "1\n" } else { "quit\n" });
            p.finish(0);
            assert_eq!(root.path().join("setup.env").is_file(), save);
        }
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("setup.env")).unwrap();
        let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
        let destination = p.until("Choice:");
        assert!(destination.contains("Setup destination"));
        assert!(!destination.contains("Key:"));
        p.send("quit\n");
        p.finish(0);
        assert_eq!(
            std::fs::read_dir(root.path().join("setup.env"))
                .unwrap()
                .count(),
            0
        );
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn human_text_prompts_accept_numbers_defaults_and_literal_command_words() {
    let server = offline::OfflineServer::start("human-steps", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        for mode in ["readback", "debug", "bass_ackwards_prd"] {
            for answer in ["1", "2", "3", "back", "quit", "", "\\back", "\\quit"] {
                let root = tempfile::tempdir().unwrap();
                let mut p = Plain::start_options(root.path(), &base, false, "200", false, mode == "bass_ackwards_prd", false);
                p.until("Choice:");
                p.send("\n");
                p.until("Choice:");
                p.send(&format!("{mode}\n"));
                p.until("Task:");
                p.send(if mode == "readback" { "The service retains records. The operator deletes backups. The client retries requests.\n" } else { "The resolver returned no address. The operator checks DNS.\n" });
                p.until("Participants:");
                p.send("\n");
                loop {
                    let menu = p.until("Choice:");
                    if menu.contains("Human input") {
                        break;
                    }
                    assert!(
                        !menu.contains("Saved file:"),
                        "Expected a human pause for {mode}: {menu}"
                    );
                    p.send("\n");
                }
                p.send("2\n");
                let prompt = p.until("Answer:");
                assert!(prompt.contains("Numbers are literal answers here"), "{prompt}");
                p.send(&format!("{answer}\n"));
                if answer != "quit" {
                    let next = p.until_question();
                    assert!(
                        !next.contains("Session saved."),
                        "{mode} swallowed {answer}: {next}"
                    );
                    p.send("quit\n");
                }
                p.finish(0);
                if mode == "bass_ackwards_prd" && matches!(answer, "1" | "2" | "3" | "\\back" | "\\quit") {
                    let sessions = squad_cli::sessions::list(&root.path().join("data")).unwrap();
                    let db = rusqlite::Connection::open(&sessions[0].store_path).unwrap();
                    let stored: String = db.query_row(
                        "SELECT json_extract(payload,'$.text') FROM events WHERE kind='contest.human_answered' ORDER BY seq DESC LIMIT 1",
                        [], |row| row.get(0),
                    ).unwrap();
                    assert_eq!(stored, answer.trim_start_matches('\\'), "The numeric or escaped human note was interpreted as navigation");
                }
            }
        }
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pasted_task_lines_cannot_approve_a_future_quote() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        for paste in [
            "Why test software?\n\n",
            "Why test software?\n\n\n\n",
            "Why test software?\n1\n1\n",
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut p = Plain::start(root.path(), &base, false, "200");
            p.until("Choice:");
            p.send("\n");
            p.until("Choice:");
            p.send("survey\n");
            p.until("Task:");
            p.send(paste);
            p.until("Participants:");
            p.send("\n");
            let quote = p.until("Choice:");
            assert!(quote.contains("Cost preview"), "{quote}");
            std::thread::sleep(Duration::from_millis(500));
            let after = p.text();
            assert!(
                !after.contains("answered.")
                    && !after.contains("Work completed.")
                    && !after.contains("Saved file:"),
                "{after}"
            );
            p.send("quit\n");
            p.finish(0);
        }
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn typeahead_during_progress_cannot_start_the_next_paid_step() {
    let server = offline::OfflineServer::start("happy", 0, 100)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Task:");
        p.send("\n");
        p.until("Participants:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.send(&"1\n".repeat(100));
        loop {
            let menu = p.until("Choice:");
            if menu.contains("Next step") {
                break;
            }
            p.send("\n");
        }
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(p.text().matches("Saved file:").count(), 1, "{}", p.text());
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_debug_answers_repeat_the_same_question() {
    let server = offline::OfflineServer::start("human-steps", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("debug\n");
        p.until("Task:");
        p.send("DNS resolution fails\n");
        p.until("Participants:");
        p.send("\n");
        loop {
            let menu = p.until("Choice:");
            if menu.contains("Human input") {
                break;
            }
            p.send("\n");
        }
        p.send("2\n");
        p.until("Answer:");
        for answer in ["999".to_owned(), "banana".to_owned(), "Z".repeat(600)] {
            p.send(&format!("{answer}\n"));
            let repeated = p.until("Answer:");
            assert!(
                repeated.contains("DNS fails") && repeated.contains("DNS works"),
                "Outcome choices were not repeated: {repeated}"
            );
        }
        p.send("banana\nO1 resolver returned no address\n");
        p.until("Answer:");
        p.send("O1 resolver returned no address\n");
        p.until("Choice:");
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn long_lines_and_file_tasks_do_not_lock_navigation_or_ring_a_bell() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.resize(4, 12);
        for line in [
            "999".to_owned(),
            "not-an-option".to_owned(),
            "X".repeat(2048),
            "X".repeat(65538),
        ] {
            p.send(&format!("{line}\n"));
            p.until("Choice:");
        }
        p.send("\n");
        p.until("Choice:");
        p.send("survey\n");
        p.until("Task:");
        let path = root.path().join("task.txt");
        std::fs::write(
            &path,
            "Why test software?\nA second line.\nLiteral backslash n: \\n\n",
        )
        .unwrap();
        p.send(&format!("file:{}\n", path.display()));
        p.until("Participants:");
        p.send("\n");
        p.until("Choice:");
        p.send("2\n");
        let draft = p.until("Choice:");
        assert!(
            draft.contains("Why test software?\r\nA second line.")
                && draft.contains("Literal backslash n: \\n"),
            "{draft}"
        );
        p.send("quit\n");
        p.finish(0);
        assert!(
            !p.output.lock().unwrap().contains(&7),
            "Terminal bell emitted"
        );
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn large_result_pages_are_speakable_and_bounded_before_navigation() {
    let server = offline::OfflineServer::start("large-plans", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Task:");
        p.send("\n");
        p.until("Participants:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        let first = p.until("Read document");
        let documents = saved_documents(root.path());
        let (body, _) = squad_tui::markdown::split_run_details(&documents);
        let rendered = plain_reading::render(&body);
        let assert_page = |chunk: &str, start: usize| {
            let end = (start + 10).min(rendered.lines.len());
            let expected = &rendered.lines[start..end];
            assert!(expected.len() <= 10);
            assert!(
                expected.iter().all(|line| line.chars().count() <= 100),
                "Body line exceeds100 characters"
            );
            let normalized = chunk.replace("\r\n", "\n");
            assert!(
                normalized.contains(&expected.join("\n")),
                "Displayed page differs from saved body at{start}: {normalized}"
            );
            // Nothing may be inserted between those bounded body lines and
            // the next navigation question (except the end-of-document label).
            let marker = if end == rendered.lines.len() {
                "End of document."
            } else {
                "Read document"
            };
            let before_menu = normalized.split(marker).next().unwrap();
            let body_before_navigation = before_menu.trim_end().strip_suffix(
                "Choose one of the following options. Enter chooses the option marked default and recommended.",
            ).unwrap_or(before_menu.trim_end()).trim_end();
            assert!(
                body_before_navigation.ends_with(&expected.join("\n")),
                "Unexpected unbounded body before navigation: {before_menu}"
            );
        };
        assert_page(&first, 0);
        p.until("Choice:");
        p.send("\n");
        let more = p.until("Choice:");
        assert_page(&more, 10);
        p.send("2\n");
        let sections = p.until("Choice:");
        assert!(sections.contains("Choose a section"), "{sections}");
        p.send("back\n");
        let reader = p.until("Choice:");
        assert!(
            reader.contains("Read document"),
            "Back left the reader: {reader}"
        );
        assert_page(&reader, 10);
        p.send("2\n");
        p.until("Choice:");
        assert!(rendered.sections.len() >= 3, "Fixture needs three sections");
        let (section_start, title) = &rendered.sections[2];
        p.send("3\n");
        let section_page = p.until("Choice:");
        assert!(
            section_page.contains(title),
            "Section title missing at destination: {section_page}"
        );
        assert_page(&section_page, *section_start);
        p.send("3\n");
        let result = p.until("Choice:");
        assert!(
            result.contains("Next step"),
            "Done did not return to results: {result}"
        );
        assert_eq!(
            saved_documents(root.path()),
            documents,
            "Reading changed the saved artifact"
        );
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn just_chat_sends_addressed_messages_and_prints_replies() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        let modes = p.until("Choice:");
        assert!(modes.contains("Just chat"));
        p.send("Just chat\n");
        p.until("Room message:");
        p.send("@all hello\n");
        p.until("Choice:");
        p.send("\n");
        let replies = p.until("Room message:");
        assert!(
            replies.contains("Reply from member0.") && replies.contains("Reply from member5."),
            "{replies}"
        );
        p.send("@member0 follow up\n");
        p.until("Choice:");
        p.send("\n");
        let reply = p.until("Room message:");
        assert!(
            reply.contains("Reply from member0.") && !reply.contains("Reply from member1."),
            "{reply}"
        );
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn paid_roster_numbers_and_setup_back_steps_are_unambiguous() {
    let server = offline::OfflineServer::start("wizard-paid", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
        p.until("Key:");
        p.send("sk-or-v1-paid-review-synthetic-only\n");
        p.until("Choice:");
        p.send("2\n");
        p.until("Choice:");
        p.send("\n");
        let roster = p.until("Models (default shown):");
        assert!(
            roster.contains("dollars per reply")
                && roster.contains("500 input and 500 output tokens")
                && roster.contains("Readiness:"),
            "{roster}"
        );
        assert!(
            !roster.contains("2. Back") && !roster.contains("3. Quit"),
            "{roster}"
        );
        p.send("2 nonsense\n");
        let invalid = p.until_question();
        assert!(
            invalid.contains("Models (default shown):"),
            "Invalid roster reached save: {invalid}"
        );
        p.send("2\n");
        p.until("Choice:");
        p.send("back\n");
        let saved_selection = p.until("Models (default shown):");
        assert!(
            saved_selection.contains("Default models: 2."),
            "{saved_selection}"
        );
        p.send("back\n");
        let prices = p.until("Choice:");
        assert!(prices.contains("Choose model prices"));
        p.send("back\n");
        p.until("Key:");
        p.send("quit\n");
        p.finish(0);
        assert!(!root.path().join("setup.env").exists());
        assert!(!p.text().contains("sk-or-v1-paid-review-synthetic-only"));
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn material_back_returns_to_the_retained_task() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("trace\n");
        p.until("Task:");
        p.send("Build a database service\n");
        p.until("Participants:");
        p.send("1 2\n");
        let material = p.until("Material:");
        assert!(material.contains("Keep the service reliable."));
        p.send("back\n");
        let participants = p.until("Participants:");
        assert!(participants.contains("@member0 @member1"), "{participants}");
        p.send("back\n");
        let task = p.until("Task:");
        assert!(task.contains("Build a database service"));
        p.send("back\n");
        p.until("Choice:");
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn startup_budget_refusal_uses_words_instead_of_json() {
    let server = Arc::new(offline::OfflineServer::start("happy", 0, 0).await.unwrap());
    let fixture = server.clone();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_options(root.path(), &base, false, "0", false, false, true);
        p.until("Choice:");
        p.send("\n");
        let refusal = p.until("Choice:");
        assert!(
            refusal.contains("Startup checks")
                && refusal.contains("Cost bound up to 0 dollars")
                && refusal.contains("Remaining daily limit: 0 dollars"),
            "{refusal}"
        );
        assert!(
            refusal.contains("2. Cancel this operation (default) (recommended)"),
            "A zero budget must have a safe named default: {refusal}"
        );
        assert!(
            !refusal.contains("\"models\"") && !refusal.contains("cachedAgeSeconds"),
            "{refusal}"
        );
        assert!(fixture.ping_requests().is_empty());
        assert!(fixture.chat_bodies().is_empty());
        p.send("\n");
        let start = p.until("Choice:");
        assert!(
            start.contains("Start"),
            "Budget refusal lost navigation: {start}"
        );
        assert!(
            !p.text().contains("Opening models."),
            "Zero-budget Enter admitted model checks"
        );
        assert!(fixture.ping_requests().is_empty());
        assert!(fixture.chat_bodies().is_empty());
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_during_progress_keeps_the_plain_session_open() {
    let server = offline::OfflineServer::start("happy", 0, 1000)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("survey\n");
        p.until("Task:");
        p.send("Why test software?\n");
        p.until("Participants:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Models are working.");
        p.send("stop\n");
        let next = p.until("Choice:");
        assert!(next.contains("Stopping work."), "{next}");
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn selected_participants_reach_the_engine_without_unselected_models() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        let doors = p.until("Choice:");
        assert!(
            doors.contains("Build a plan")
                && doors.contains("Break something")
                && doors.contains("Just chat")
        );
        p.send("survey\n");
        p.until("Task:");
        p.send("Why test software?\n");
        let participants = p.until("Participants:");
        assert!(participants.contains("Who takes part"));
        p.send("1 2 3\n");
        p.until("Choice:");
        p.send("\n");
        loop {
            let menu = p.until("Choice:");
            if p.text().contains("Saved file:") {
                p.send("quit\n");
                break;
            }
            assert!(!menu.contains("Recovery"), "{menu}");
            p.send("\n");
        }
        p.finish(0);
    })
    .await
    .unwrap();
    let probes = server.chat_bodies();
    assert!(
        probes
            .iter()
            .any(|request| request["model"] == "fixture/member0")
    );
    assert!(!probes.iter().any(|request| matches!(
        request["model"].as_str(),
        Some("fixture/member3" | "fixture/member4" | "fixture/member5")
    )));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failed_setup_checks_offer_a_safe_default_and_quit_without_saving() {
    let server = offline::OfflineServer::start("wizard-all-fail", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
        p.until("Key:");
        p.send("fixture-key\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        let failed = p.until("Choice:");
        assert!(
            failed.contains("No usable models")
                && failed.contains("Save my key and try again later (default)"),
            "{failed}"
        );
        assert!(!root.path().join("setup.env").exists());
        p.send("quit\n");
        p.finish(0);
        assert!(!root.path().join("setup.env").exists());
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn changed_save_destination_requires_fresh_consent_and_can_be_cancelled() {
    let server = offline::OfflineServer::start("wizard-free", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
        p.until("Key:");
        p.send("fixture-key\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Models (default shown):");
        p.send("\n");
        p.until("Choice:");
        std::fs::create_dir(root.path().join("setup.env")).unwrap();
        std::fs::write(root.path().join("blocked"), "Not a directory").unwrap();
        p.send("\n");
        let recovery = p.until("Choice:");
        assert!(recovery.contains("Setup could not be saved"));
        p.send("1\n");
        p.until("Settings file:");
        p.send("blocked/settings.conf\n");
        let recovery = p.until("Choice:");
        assert!(recovery.contains("Setup could not be saved"));
        p.send("1\n");
        p.until("Settings file:");
        p.send("replacement.conf\n");
        let save = p.until("Choice:");
        assert!(save.contains("Save key and roster"));
        assert!(!root.path().join("replacement.conf").exists());
        p.send("quit\n");
        p.finish(0);
        assert!(!root.path().join("replacement.conf").exists());
        assert_eq!(
            std::fs::read_dir(root.path().join("setup.env"))
                .unwrap()
                .count(),
            0
        );
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mode_descriptions_and_question_help_match_the_shared_catalogue() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        let modes = p.until("Choice:");
        let description = squad_tui::typeahead::MODES
            .iter()
            .find(|(token, _)| *token == "$forge")
            .unwrap()
            .1;
        assert!(modes.contains(description), "{modes}");
        p.send("?\n");
        let help = p.until("Choice:");
        assert!(
            help.contains("Help for Choose a mode")
                && help.contains(description)
                && help.contains("fresh answer"),
            "{help}"
        );
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn escaped_file_words_and_other_leading_backslashes_stay_literal() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        for file_word in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let file = root.path().join("content.txt");
            std::fs::write(&file, "This file must not become the task.").unwrap();
            let (typed, expected) = if file_word {
                (
                    format!("\\file:{}", file.display()),
                    format!("file:{}", file.display()),
                )
            } else {
                ("\\path".into(), "\\path".into())
            };
            let mut p = Plain::start(root.path(), &base, false, "200");
            p.until("Choice:");
            p.send("\n");
            p.until("Choice:");
            p.send("forge\n");
            p.until("Task:");
            p.send(&format!("{typed}\n"));
            p.until("Participants:");
            p.send("\n");
            p.until("Choice:");
            p.send("2\n");
            let draft = p.until("Choice:");
            assert!(draft.contains(&expected), "{draft}");
            assert!(
                !draft.contains("This file must not become the task."),
                "{draft}"
            );
            p.send("quit\n");
            p.finish(0);
        }
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn paid_setup_does_not_start_additional_paid_checks_after_save() {
    let server = Arc::new(
        offline::OfflineServer::start("wizard-paid", 0, 0)
            .await
            .unwrap(),
    );
    let fixture = server.clone();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_options(root.path(), &base, false, "200", true, false, true);
        p.until("Key:");
        p.send("fixture-key\n");
        p.until("Choice:");
        p.send("2\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Models (default shown):");
        p.send("\n");
        p.until("Choice:");
        let paid = || {
            fixture
                .ping_requests()
                .iter()
                .filter(|model| !model.ends_with(":free"))
                .count()
                + fixture
                    .probe_requests()
                    .iter()
                    .filter(|request| {
                        request["model"]
                            .as_str()
                            .is_some_and(|model| !model.ends_with(":free"))
                    })
                    .count()
        };
        let before = paid();
        assert!(before > 0, "The approved scan must exercise paid checks");
        p.send("\n");
        let start = p.until("Choice:");
        assert!(start.contains("Start"), "{start}");
        p.send("\n");
        let approval = p.until("Choice:");
        assert!(
            approval.contains("Startup checks")
                && approval.contains("Cost bound")
                && approval.contains("Remaining daily limit"),
            "{approval}"
        );
        assert_eq!(
            paid(),
            before,
            "Opening checks started before the new price approval"
        );
        p.send("\n");
        let opened = p.until("Choice:");
        assert!(opened.contains("Choose a mode"), "{opened}");
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(
            paid(),
            before,
            "Opening the room repeated paid checks without another quote"
        );
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

// R2 acceptance: a listener hears the recommendation and navigation before
// responding, rather than inferring a default from visual selection.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_start_prompt_names_recommended_default_and_exit() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        let prompt = p.until("Choice:");
        assert!(prompt.contains("(default) (recommended)"), "{prompt}");
        assert!(
            prompt.contains("Choose one of the following options."),
            "{prompt}"
        );
        assert!(
            prompt.contains("Back") && prompt.contains("Quit"),
            "{prompt}"
        );
        assert!(
            prompt.contains("type quit, then run squad without --plain"),
            "{prompt}"
        );
        assert!(prompt.contains("model-repair overlays"), "{prompt}");
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

// Independent review journey 1: an empty key is an exit, not an empty credential.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_no_key_enter_leaves_setup_without_provider_work() {
    let server = offline::OfflineServer::start("wizard-free", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
        let key = p.until("Choice:");
        assert!(
            key.contains("Key choices")
                && key.contains("Leave setup without saving")
                && key.contains("(recommended)"),
            "{key}"
        );
        assert!(key.contains("Enter without a key leaves setup."), "{key}");
        assert!(key.contains("https://openrouter.ai/keys"), "{key}");
        assert!(key.contains("4. Quit") && key.contains("3. Back"), "{key}");
        p.send("\n");
        p.finish(0);
        assert!(!root.path().join("setup.env").exists());
    })
    .await
    .unwrap();
    assert!(server.ping_requests().is_empty());
    assert!(server.probe_requests().is_empty());
    assert!(server.chat_bodies().is_empty());
}

// Compare the line interface with the shared full-screen Picker using real
// fixture checks. No golden roster hides a change in the Picker's defaults.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_free_setup_defaults_and_judge_match_shared_picker() {
    use squad_protocol::config::{AgentConfig, LoadOptions, SquadConfig};
    let server = offline::OfflineServer::start("wizard-free", 0, 0)
        .await
        .unwrap();
    let reference = tempfile::tempdir().unwrap();
    let options = LoadOptions {
        env_file: Some("/dev/null".into()),
        data_dir: Some(reference.path().join("data")),
        working_dir: reference.path().into(),
        config_dir: None,
        default_data_dir: reference.path().join("data"),
    };
    let mut environment = server
        .environment()
        .lines()
        .filter_map(|line| line.strip_prefix("export ")?.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.trim_matches('\'').to_owned()))
        .collect::<std::collections::BTreeMap<_, _>>();
    environment.insert("SQUAD_CATALOG".into(), "off".into());
    let catalog = squad_cli::catalog::for_setup(&options, &environment, &server.base_url).await;
    let candidates = squad_cli::catalog::picker_candidates(&catalog)
        .into_iter()
        .filter(|candidate| candidate.free)
        .collect::<Vec<_>>();
    let mut config = SquadConfig::load_with_env(&options, &environment).unwrap();
    config.agents = candidates
        .iter()
        .filter(|candidate| !candidate.hidden)
        .map(|candidate| AgentConfig {
            nick: candidate.nick.parse().unwrap(),
            model: candidate.id.clone(),
            persona: String::new(),
            reasoning_effort: None,
        })
        .collect();
    config.judge.model = squad_protocol::roster::DEFAULT_FREE_JUDGE.into();
    config.ping.enabled = true;
    config.budget.daily_max_usd = 0.0;
    let report = squad_core::ping::diagnose(&config).await.unwrap();
    let mut picker = squad_tui::wizard::Picker::new(candidates, report, true);
    picker.preferred_judge = catalog
        .candidates
        .iter()
        .find(|candidate| candidate.recommended_judge && candidate.free)
        .map(|candidate| candidate.model_id.clone());
    picker.apply_proven(catalog.proven);
    assert!(
        picker.valid(),
        "Reference fixture must offer a valid free roster"
    );
    let defaults = picker
        .checked
        .iter()
        .enumerate()
        .filter_map(|(index, checked)| checked.then_some((index + 1).to_string()))
        .collect::<Vec<_>>()
        .join(" ");
    let judge = squad_cli::wizard::debate_judge(&picker)
        .unwrap()
        .0
        .to_owned();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
        p.until("Key:");
        p.send("fixture-key\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        let roster = p.until("Choice:");
        assert!(
            roster.contains("Models (default shown) choices")
                && roster.contains("1. Use the displayed default text (default) (recommended)"),
            "{roster}"
        );
        assert!(
            roster.contains(&format!("Default models: {defaults}.")),
            "{roster}"
        );
        assert!(roster.contains("Zero dollars per reply"), "{roster}");
        assert!(
            !roster.contains("2. Back") && !roster.contains("3. Quit"),
            "{roster}"
        );
        p.send("\n");
        let save = p.until("Choice:");
        assert!(save.contains(&format!("Judge: {judge}.")), "{save}");
        p.send("quit\n");
        p.finish(0);
        assert!(!root.path().join("setup.env").exists());
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_slow_survey_interrupt_resumes_to_complete_content() {
    let server = offline::OfflineServer::start("slow", 0, 1000)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("survey\n");
        p.until("Task:");
        p.send("Why test software?\n");
        p.until("Participants:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Models are working.");
        p.send("\x03");
        p.finish(130);
        assert!(p.text().contains("squad --plain -r"));
        assert!(!p.text().contains("Saved file:"));
        let mut resumed = Plain::start(root.path(), &base, true, "200");
        for _ in 0..40 {
            let menu = resumed.until("Choice:");
            if resumed.text().contains("Saved file:") {
                resumed.send("quit\n");
                break;
            }
            assert!(
                !menu.contains("Choose a mode"),
                "Resume lost the Survey: {menu}"
            );
            resumed.send("\n");
        }
        assert!(resumed.text().contains("Saved file:"), "{}", resumed.text());
        resumed.finish(0);
        assert_mode_outcome(root.path(), "survey");
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_direct_prd_human_steps_needs_no_forced_intervention() {
    let server = offline::OfflineServer::start("human-steps", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        // Deliberately do not set SQUAD_PRD_HUMAN_REVIEW for review journey 35.
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("bass_ackwards_prd\n");
        p.until("Task:");
        p.send("Build a public status page and alerts.\n");
        p.until("Participants:");
        p.send("\n");
        for _ in 0..80 {
            let menu = p.until("Choice:");
            assert!(
                !menu.contains("Human input"),
                "Unexpected forced intervention: {menu}"
            );
            if p.text().contains("Saved file:") {
                p.send("quit\n");
                break;
            }
            p.send("\n");
        }
        assert!(p.text().contains("Saved file:"), "{}", p.text());
        p.finish(0);
        let document = saved_documents(root.path());
        for expected in [
            "PRD",
            "Deploy the public status page",
            "HTTP request",
            "Restart test",
        ] {
            assert!(
                document.contains(expected),
                "Missing {expected}: {document}"
            );
        }
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_paid_setup_retains_the_selected_roster_when_opening_room() {
    let server = offline::OfflineServer::start("wizard-paid", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
        p.until("Key:");
        p.send("fixture-key\n");
        p.until("Choice:");
        p.send("2\n");
        let consent = p.until("Choice:");
        assert!(
            consent.contains("dollars") && consent.contains("limit"),
            "{consent}"
        );
        p.send("\n");
        let roster = p.until("Models (default shown):");
        assert!(
            roster.contains("dollars per reply")
                && roster.contains("500 input and 500 output tokens"),
            "{roster}"
        );
        let selected = roster
            .lines()
            .find_map(|line| line.strip_prefix("2. "))
            .expect("Second model must be offered")
            .split(". Model ")
            .next()
            .unwrap()
            .to_owned();
        p.send("2\n");
        p.until("Choice:");
        p.send("back\n");
        let retained = p.until("Models (default shown):");
        assert!(retained.contains("Default models: 2."), "{retained}");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("survey\n");
        p.until("Task:");
        p.send("Why test software?\n");
        let participants = p.until("Participants:");
        assert!(
            participants.contains(&format!("1. {selected}. Model ")),
            "{participants}"
        );
        assert!(
            !participants
                .lines()
                .any(|line| line.starts_with("2. ") && line.contains(". Model ")),
            "Roster changed on room opening: {participants}"
        );
        p.send("quit\n");
        p.finish(0);
        assert!(p.text().contains("Setup saved"));
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_back_returns_one_step_and_human_defaults_name_the_consequence() {
    let server = offline::OfflineServer::start("human-steps", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        for (mode, consequence) in [
            ("debug", "unknown test result"),
            ("readback", "questions unresolved"),
        ] {
            let retained_task = if mode == "readback" {
                "The service retains records. The operator deletes backups. The client retries requests."
            } else {
                "The resolver returned no address. The operator checks DNS."
            };
            let root = tempfile::tempdir().unwrap();
            let mut p = Plain::start(root.path(), &base, false, "200");
            p.until("Choice:");
            p.send("\n");
            p.until("Choice:");
            p.send(&format!("{mode}\n"));
            p.until("Task:");
            p.send(&format!("{retained_task}\n"));
            p.until("Participants:");
            p.send("back\n");
            let task = p.until("Task:");
            assert!(task.contains(retained_task), "{task}");
            p.send("\n");
            p.until("Participants:");
            p.send("\n");
            loop {
                let menu = p.until("Choice:");
                if menu.contains("Human input") {
                    let decision = menu.rsplit_once("Human input").unwrap().1;
                    assert_eq!(decision.matches("(recommended)").count(), 1, "{decision}");
                    if let Some((_, working)) = menu.split_once("Models are working.") {
                        let controls = working.split("Stage:").next().unwrap();
                        assert_eq!(controls.matches("(recommended)").count(), 1, "{controls}");
                    }
                    let default = decision
                        .lines()
                        .find(|line| line.contains("(default)"))
                        .unwrap();
                    assert!(
                        default.contains(consequence) && default.contains("(recommended)"),
                        "{menu}"
                    );
                    assert!(menu.contains("Back; keep this work paused"), "{menu}");
                    break;
                }
                assert!(!menu.contains("Saved file:"), "Missing human pause: {menu}");
                p.send("\n");
            }
            p.send("2\n");
            let answer = p.until("Answer:");
            assert!(answer.contains(consequence), "{answer}");
            p.send("back\n");
            let human = p.until("Choice:");
            assert!(
                human.contains("Human input")
                    && !human.contains("Choose a mode")
                    && !human.contains("Start\r\n"),
                "{human}"
            );
            p.send("back\n");
            let paused = p.until("Choice:");
            assert!(
                paused.contains("Human input") && paused.contains(consequence),
                "{paused}"
            );
            p.send("quit\n");
            p.finish(0);
        }
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("forge\n");
        p.until("Task:");
        p.send("back\n");
        let modes = p.until("Choice:");
        assert!(modes.contains("Choose a mode"), "{modes}");
        p.send("back\n");
        let start = p.until("Choice:");
        assert!(
            start.contains("Start") && start.contains("New session"),
            "{start}"
        );
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_enter_at_budget_refusal_never_dispatches_or_raises_the_limit() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        for budget in ["0.01", "0.000001"] {
            let root = tempfile::tempdir().unwrap();
            let mut p = Plain::start(root.path(), &base, false, budget);
            p.until("Choice:");
            p.send("\n");
            p.until("Choice:");
            p.send("survey\n");
            p.until("Task:");
            p.send("Why test software?\n");
            p.until("Participants:");
            p.send("\n");
            let mut refusal = p.until("Choice:");
            if refusal.contains("Approve work") {
                p.send("\n");
                refusal = p.until("Choice:");
            }
            assert!(refusal.contains("Recovery"), "{refusal}");
            assert!(
                refusal.contains("not started") || refusal.contains("Work stopped"),
                "{refusal}"
            );
            p.send("\n");
            let next = p.until("Choice:");
            assert!(!next.contains("Models are working."), "{next}");
            p.send("quit\n");
            p.finish(0);
            assert!(!p.text().contains("Work completed."));
        }
    })
    .await
    .unwrap();
    assert!(
        server.chat_bodies().is_empty(),
        "Refused work reached the provider"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_roster_rejects_failed_rows_even_when_another_model_works() {
    let server = offline::OfflineServer::start("wizard-one-unavailable", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
        p.until("Key:");
        p.send("fixture-key\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        let roster = p.until("Models (default shown):");
        let defaults = roster
            .lines()
            .find_map(|line| line.strip_prefix("Default models: "))
            .expect("A healthy default must exist")
            .trim()
            .trim_end_matches('.')
            .split_whitespace()
            .map(|id| id.parse::<usize>().unwrap())
            .collect::<Vec<_>>();
        let disabled = roster
            .lines()
            .filter(|line| line.contains(". Model nvidia/nemotron-3.5-super-vl:free."))
            .filter_map(|line| {
                line.split_once(". ")
                    .and_then(|(id, _)| id.parse::<usize>().ok())
            })
            .find(|id| !defaults.contains(id))
            .expect("Fixture must contain a failed row");
        p.send(&format!("{disabled}\n"));
        let rejected = p.until_question();
        assert!(
            rejected.contains("Models (default shown):"),
            "Failed row reached Save: {rejected}"
        );
        p.send("quit\n");
        p.finish(0);
        assert!(!root.path().join("setup.env").exists());
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_enter_preserves_each_explicit_paid_price_class() {
    let server = offline::OfflineServer::start("wizard-paid", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
        p.until("Key:");
        p.send("fixture-key\n");
        p.until("Choice:");
        p.send("2\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Models (default shown):");
        for class in ["cheap", "mid", "premium"] {
            p.send(&format!("{class}\n"));
            let roster = p.until("Models (default shown):");
            let default = roster
                .lines()
                .find(|line| line.starts_with("Default models: "))
                .unwrap()
                .to_owned();
            p.send("\n");
            let save = p.until("Choice:");
            assert!(save.contains("Save key and roster"), "{save}");
            p.send("back\n");
            let retained = p.until("Models (default shown):");
            assert!(
                retained.lines().any(|line| line == default),
                "Enter changed {class}: {retained}"
            );
        }
        p.send("quit\n");
        p.finish(0);
        assert!(!root.path().join("setup.env").exists());
    })
    .await
    .unwrap();
}

fn reject_invalid_menu_lines(p: &mut Plain, title: &str) {
    for invalid in [
        "999".to_owned(),
        "not-an-option".to_owned(),
        "X".repeat(600),
    ] {
        p.send(&format!("{invalid}\n"));
        let repeated = p.until("Choice:");
        assert!(
            repeated.contains(title),
            "Invalid input lost {title}: {repeated}"
        );
        assert!(
            repeated.contains("(default) (recommended)") && repeated.contains("Quit"),
            "{repeated}"
        );
        assert!(
            repeated.contains("Choose a listed number or name."),
            "{repeated}"
        );
        if title == "Approve work" {
            assert!(
                repeated.contains("Back; cancel this quote and keep saved work"),
                "{repeated}"
            );
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_invalid_menu_matrix_keeps_choices_defaults_and_exit() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        reject_invalid_menu_lines(&mut p, "Start");
        p.send("\n");
        p.until("Choice:");
        reject_invalid_menu_lines(&mut p, "Choose a mode");
        p.send("survey\n");
        p.until("Task:");
        p.send("Why test software?\n");
        p.until("Participants:");
        p.send("\n");
        p.until("Choice:");
        reject_invalid_menu_lines(&mut p, "Approve work");
        p.send("\n");
        let reader = p.until("Choice:");
        assert!(reader.contains("Read document"), "{reader}");
        reject_invalid_menu_lines(&mut p, "Read document");
        p.send("2\n");
        p.until("Choice:");
        reject_invalid_menu_lines(&mut p, "Choose a section");
        p.send("back\n");
        p.until("Choice:");
        p.send("3\n");
        let result = p.until("Choice:");
        assert!(result.contains("Next step"), "{result}");
        reject_invalid_menu_lines(&mut p, "Next step");
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

fn displayed_roster_models(text: &str) -> Vec<String> {
    let selected = text
        .lines()
        .find_map(|line| line.strip_prefix("Default models: "))
        .unwrap()
        .trim()
        .trim_end_matches('.')
        .split_whitespace()
        .map(|id| id.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    text.lines()
        .filter_map(|line| {
            let (id, rest) = line.split_once(". ")?;
            if !selected.contains(&id.parse::<usize>().ok()?) {
                return None;
            }
            Some(
                rest.split_once(". Model ")?
                    .1
                    .split(". ")
                    .next()
                    .unwrap()
                    .to_owned(),
            )
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_price_choice_and_roster_survive_back_and_rescan() {
    let server = offline::OfflineServer::start("wizard-paid", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
        p.until("Key:");
        p.send("fixture-key\n");
        p.until("Choice:");
        p.send("2\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Models (default shown):");
        p.send("cheap\n");
        let cheap = p.until("Models (default shown):");
        let expected = displayed_roster_models(&cheap);
        assert!(!expected.is_empty(), "{cheap}");
        for command in ["back", "retry"] {
            p.send(&format!("{command}\n"));
            let prices = p.until("Choice:");
            assert!(
                prices.contains("Paid models (default) (recommended)"),
                "{command} changed the price choice: {prices}"
            );
            p.send("\n");
            p.until("Choice:");
            p.send("\n");
            let roster = p.until("Models (default shown):");
            assert_eq!(
                displayed_roster_models(&roster),
                expected,
                "{command}: {roster}"
            );
            assert!(roster.contains("Paid price class: Cheap."), "{roster}");
        }
        p.send("free\n");
        let prices = p.until_question();
        assert!(
            prices.contains("Free models (default) (recommended)"),
            "{prices}"
        );
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        let free = p.until("Models (default shown):");
        assert!(free.contains("Zero dollars per reply"), "{free}");
        p.send("premium\n");
        let prices = p.until_question();
        assert!(
            prices.contains("Paid models (default) (recommended)"),
            "{prices}"
        );
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        let premium = p.until("Models (default shown):");
        assert!(premium.contains("Paid price class: Premium."), "{premium}");
        p.send("quit\n");
        p.finish(0);
        assert!(!root.path().join("setup.env").exists());
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_invalid_key_has_a_safe_named_default_and_enter_leaves() {
    let server = offline::OfflineServer::start("wizard-bad-key", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_setup(root.path(), &base, false, "200", true);
        p.until("Key:");
        p.send("invalid-synthetic-key\n");
        let retry = p.until("Key:");
        assert!(
            retry.contains("1. Leave setup without saving (default) (recommended)"),
            "{retry}"
        );
        assert!(!retry.contains("reuse your previous hidden key"), "{retry}");
        p.send("\n");
        p.finish(0);
        assert!(!root.path().join("setup.env").exists());
        assert!(!p.text().contains("invalid-synthetic-key"));
    })
    .await
    .unwrap();
    assert!(server.chat_bodies().is_empty());
    assert!(server.ping_requests().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r2_session_list_enter_resumes_the_same_room_and_history() {
    let server = Arc::new(offline::OfflineServer::start("happy", 0, 0).await.unwrap());
    let fixture = server.clone();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("data");
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("2\n");
        let empty = p.until("Choice:");
        assert!(
            empty.contains("No saved sessions.") && empty.contains("New session"),
            "{empty}"
        );
        p.send("\n");
        p.until("Choice:");
        p.send("survey\n");
        p.until("Task:");
        p.send("Why test software?\n");
        p.until("Participants:");
        p.send("\n");
        for _ in 0..40 {
            let choice = p.until("Choice:");
            assert!(!choice.contains("Recovery"), "{choice}");
            if p.text().contains("Saved file:") {
                p.send("quit\n");
                break;
            }
            p.send("\n");
        }
        assert!(p.text().contains("Saved file:"), "{}", p.text());
        p.finish(0);
        assert_mode_outcome(root.path(), "survey");
        let before = squad_cli::sessions::list(&data).unwrap();
        assert_eq!(before.len(), 1);
        assert!(before[0].messages > 0 && !before[0].damaged);
        let requests = fixture.chat_bodies().len();
        assert!(requests > 0);
        let mut listed = Plain::start(root.path(), &base, false, "200");
        listed.until("Choice:");
        listed.send("2\n");
        let menu = listed.until("Choice:");
        assert!(
            menu.contains("Sessions")
                && menu.contains("opened")
                && menu.contains("(default) (recommended)"),
            "{menu}"
        );
        listed.send("\n");
        let restored = listed.until("Choice:");
        assert!(restored.contains(&before[0].id), "{restored}");
        assert!(
            restored.contains("Read document")
                || restored.contains("Next step")
                || restored.contains("Choose a mode"),
            "{restored}"
        );
        listed.send("quit\n");
        listed.finish(0);
        let after = squad_cli::sessions::list(&data).unwrap();
        assert_eq!(after.len(), 1, "Enter created another room");
        assert_eq!(after[0].id, before[0].id);
        assert_eq!(after[0].store_path, before[0].store_path);
        assert_eq!(after[0].first_prompt, before[0].first_prompt);
        assert!(after[0].messages >= before[0].messages && !after[0].damaged);
        assert_eq!(
            fixture.chat_bodies().len(),
            requests,
            "Resume dispatched new work"
        );
    })
    .await
    .unwrap();
}

include!("support/plain_review_controls_cases.rs");
include!("support/plain_review_repairs_cases.rs");
include!("support/plain_review_prices_cases.rs");

include!("support/plain_fix_admission_cases.rs");
include!("support/plain_fix_action_cases.rs");
include!("support/plain_fix_prompt_cases.rs");

include!("support/plain_fix_chain_cases.rs");

include!("support/plain_fix_quota_cases.rs");
