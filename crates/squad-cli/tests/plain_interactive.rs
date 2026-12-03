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
        command.env("OPENROUTER_API_KEY", "fixture-key");
        command.env("OPENROUTER_BASE_URL", base);
        command.env("SQUAD_CATALOG", "off");
        command.env("SQUAD_PING", "off");
        command.env("SQUAD_ROUNDS", "1");
        command.env("SQUAD_GRILL_ROUNDS", "1");
        command.env("SQUAD_DAILY_MAX_USD", budget);
        command.env("SQUAD_JUDGE_MODEL", "fixture/judge");
        for i in 0..6 {
            command.env(
                format!("SQUAD_MODEL_MEMBER{i}"),
                format!("fixture/member{i}"),
            );
        }
        command.cwd(root);
        command.args(["--plain", "--env-file", "/dev/null", "--data-dir"]);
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
            assert!(Instant::now() < deadline, "waiting for {needle}: {text}");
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
            if chunk.contains("Saved file:") && chunk.contains("PRD") {
                prd = true;
            }
            if p.text().contains("bass-ackwards-prd")
                || p.text().contains("Write the PRD") && p.text().contains("PRD report")
            {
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
        assert!(transcript.contains("Saved file:"));
        assert!(transcript.contains("Patch"));
        assert!(transcript.contains("Negative Nancy"));
        let mut resumed = Plain::start(root.path(), &base, true, "200");
        resumed.until("Choice:");
        resumed.send("quit\n");
        resumed.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn six_modes_have_saved_results_without_escape_sequences() {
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
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut p = Plain::start(root.path(), &base, false, "200");
            p.until("Choice:");
            p.send("\n");
            p.until("Choice:");
            p.send(&format!("{mode}\n"));
            p.until("Task:");
            p.send("Build a reliable task service -- Keep it simple\n");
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
        assert!(p.text().contains("Resume with squad --plain -r"));
    })
    .await
    .unwrap();
}
