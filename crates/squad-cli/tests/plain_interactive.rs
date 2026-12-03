#![cfg(unix)]
#![allow(dead_code, clippy::duplicate_mod)]
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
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
}
impl Plain {
    fn start(root: &Path, base: &str, resume: bool, budget: &str) -> Self {
        Self::start_setup(root, base, resume, budget, false)
    }
    fn start_setup(root: &Path, base: &str, resume: bool, budget: &str, setup: bool) -> Self {
        Self::start_options(root, base, resume, budget, setup, false)
    }
    fn start_options(
        root: &Path,
        base: &str,
        resume: bool,
        budget: &str,
        setup: bool,
        human_review: bool,
    ) -> Self {
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: 4,
                cols: 12,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_squad"));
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
        command.env("SQUAD_PING", "off");
        command.env("SQUAD_ROUNDS", "1");
        command.env("SQUAD_GRILL_ROUNDS", "1");
        if human_review {
            command.env("SQUAD_PRD_HUMAN_REVIEW", "1");
        }
        command.env("SQUAD_DAILY_MAX_USD", budget);
        command.env("SQUAD_JUDGE_MODEL", "fixture/judge");
        for i in 0..6 {
            command.env(
                format!("SQUAD_MODEL_MEMBER{i}"),
                format!("fixture/member{i}"),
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
        std::thread::spawn(move || {
            let mut buf = [0; 8192];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 {
                    break;
                }
                target.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        Self {
            child,
            master: pair.master,
            writer,
            output,
            offset: 0,
        }
    }
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.output.lock().unwrap()).into_owned()
    }
    fn until(&mut self, needle: &str) -> String {
        let deadline = Instant::now() + Duration::from_secs(90);
        loop {
            let text = self.text();
            if let Some(index) = text[self.offset..].find(needle) {
                let end = self.offset + index + needle.len();
                let result = text[self.offset..end].to_owned();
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
            let needles = ["Choice:", "Answer (Enter continues with defaults):"];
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
    }
}
impl Drop for Plain {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn guided_chain_enter_only_and_resume() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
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
        p.finish(0);
        let transcript = p.text();
        if let Some(path) = std::env::var_os("SQUAD_PLAIN_TRANSCRIPT") {
            std::fs::write(path, &transcript).unwrap();
        }
        assert!(transcript.contains("Saved file:"));
        assert!(transcript.contains("Patch"));
        assert!(transcript.contains("Negative Nancy"));
        let files = std::fs::read_dir(root.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|f| f.path().extension().is_some_and(|e| e == "md"))
            .collect::<Vec<_>>();
        assert!(
            files.iter().any(|file| std::fs::read_to_string(file.path())
                .unwrap()
                .contains("PRD")),
            "saved PRD missing: {transcript}"
        );
        let mut resumed = Plain::start(root.path(), &base, true, "200");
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
                p.send("\n");
            }
            assert!(p.text().contains("Saved file:"), "{mode}: {}", p.text());
            p.finish(0);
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
        p.until("Models (default all):");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("forge\n");
        p.until("Task:");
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
        for _ in 0..50 {
            let chunk = p.until("Choice:");
            if chunk.contains("Next step") || chunk.contains("Recovery") {
                assert!(p.text().contains("member0 failed"), "{}", p.text());
                assert!(
                    chunk.contains("again") || chunk.contains("Retry") || chunk.contains("Rematch"),
                    "{chunk}"
                );
                p.send("back\n");
                p.until("Choice:");
                p.send("quit\n");
                p.finish(0);
                return;
            }
            p.send("\n");
        }
        panic!("missing recovery: {}", p.text());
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
            p.send("The resolver returned no address. The operator checks DNS.\n");
            for _ in 0..60 {
                let chunk = p.until("Choice:");
                if p.text().contains("Saved file:") {
                    p.send("quit\n");
                    p.finish(0);
                    break;
                }
                if chunk.contains("Human input") && mode == "debug" {
                    p.send("2\n");
                    p.until("Answer (Enter continues with defaults):");
                    p.send("O1 resolver returned no address\n");
                } else {
                    p.send("\n");
                }
            }
            assert!(p.text().contains("Saved file:"), "{mode}: {}", p.text());
            if mode == "debate" {
                assert!(p.text().contains("Choose answers"));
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
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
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
                p.until("Models (default all):");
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
            for _ in 0..40 {
                let chunk = p.until("Choice:");
                if chunk.contains("Human input") {
                    if target == "answer" {
                        p.send("2\n");
                        p.until("Answer (Enter continues with defaults):");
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
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Task:");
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
        let mut resumed = Plain::start(root.path(), &base, true, "200");
        let menu = resumed.until("Choice:");
        assert!(
            menu.contains("Next step") && menu.contains("Patch the holes"),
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
                let mut p = Plain::start_options(root.path(), &base, false, "200", false, mode == "bass_ackwards_prd");
                p.until("Choice:");
                p.send("\n");
                p.until("Choice:");
                p.send(&format!("{mode}\n"));
                p.until("Task:");
                p.send(if mode == "readback" { "The service retains records. The operator deletes backups. The client retries requests.\n" } else { "The resolver returned no address. The operator checks DNS.\n" });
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
                let prompt = p.until("Answer (Enter continues with defaults):");
                assert!(prompt.contains("Text prompt"), "{prompt}");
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
        p.until("Choice:");
        p.send("\n");
        p.send(&"1\n".repeat(100));
        p.until("Next step");
        p.until("Choice:");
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
        loop {
            let menu = p.until("Choice:");
            if menu.contains("Human input") {
                break;
            }
            p.send("\n");
        }
        p.send("2\n");
        p.until("Answer (Enter continues with defaults):");
        for answer in ["999".to_owned(), "banana".to_owned(), "Z".repeat(600)] {
            p.send(&format!("{answer}\n"));
            p.until("Answer (Enter continues with defaults):");
        }
        p.send("banana\nO1 resolver returned no address\n");
        p.until("Answer (Enter continues with defaults):");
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
        std::fs::write(&path, "Why test software?\nA second line.\n").unwrap();
        p.send(&format!("file:{}\n", path.display()));
        p.until("Choice:");
        p.send("2\n");
        let draft = p.until("Choice:");
        assert!(
            draft.contains("Why test software?\r\nA second line."),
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
        p.until("Choice:");
        p.send("\n");
        let first = p.until("Read document");
        let displayed = first.split("Document sections.").nth(1).unwrap();
        assert!(displayed.len() < 4000, "Page has {} bytes", displayed.len());
        assert!(
            displayed
                .lines()
                .all(|line| line.trim_end_matches('\r').chars().count() <= 120),
            "Unbounded reader line"
        );
        p.until("Choice:");
        p.send("\n");
        let more = p.until("Choice:");
        assert!(more.len() < 2000, "Page has {} bytes", more.len());
        p.send("2\n");
        p.until("Choice:");
        p.send("3\n");
        p.until("Choice:");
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
