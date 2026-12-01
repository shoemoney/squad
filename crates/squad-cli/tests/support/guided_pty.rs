use super::*;
fn environment(url: &str) -> Vec<(&str, &str)> {
    vec![
        ("OPENROUTER_API_KEY", "fixture-key"),
        ("OPENROUTER_BASE_URL", url),
        ("SQUAD_MODEL_MEMBER0", "fixture/member0"),
        ("SQUAD_MODEL_MEMBER1", "fixture/member1"),
        ("SQUAD_MODEL_MEMBER2", "fixture/member2"),
        ("SQUAD_JUDGE_MODEL", "fixture/judge"),
        ("SQUAD_PING", "off"),
        ("SQUAD_ROUNDS", "1"),
        ("SQUAD_DAILY_MAX_USD", "200"),
        ("SQUAD_DEBATE_CONFIRM_USD", "100"),
        ("SQUAD_FX", "off"),
        ("SQUAD_CATALOG", "off"),
    ]
}
fn capture(pty: &Pty, name: &str) {
    if let Ok(path) = std::env::var("SQUAD_M3_CAPTURE_DIR") {
        let path = std::path::PathBuf::from(path);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join(format!("{name}.txt")), pty.contents()).unwrap();
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn guided_pty_each_door_starts_a_real_offline_contest() {
    if pty_deadline::run_test("guided_pty::guided_pty_each_door_starts_a_real_offline_contest") {
        return;
    }
    for (door, mode, input) in [
        (b"p".as_slice(), "tournament", "Propose a service"),
        (
            b"b".as_slice(),
            "blow it up",
            "All requests are accepted without authentication.",
        ),
    ] {
        let server = guided_offline::OfflineServer::start("happy", 0, 0)
            .await
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn_sized(root.path(), None, &environment(&server.base_url), 80, 24);
        pty.wait_for("start menu", |s| s.contains("What are you here to do?"));
        capture(&pty, "start");
        pty.send(door);
        pty.wait_for("door", |s| s.contains(mode));
        capture(&pty, mode);
        pty.send(b"\r");
        pty.wait_for("input step", |s| s.contains("Type below"));
        pty.send(input.as_bytes());
        pty.send(b"\r");
        pty.wait_for("participants", |s| s.contains("Who takes part"));
        pty.send(b"\r");
        pty.wait_for("contest admitted", |_| {
            !work_statuses(root.path()).is_empty() && !server.chat_log().is_empty()
        });
        assert!(!server.chat_log().is_empty());
        pty.send(b"\x03");
        assert_eq!(pty.wait_exit().exit_code(), 0);
        assert_restored(&pty);
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn guided_pty_back_escape_expert_and_saved_offer() {
    if pty_deadline::run_test("guided_pty::guided_pty_back_escape_expert_and_saved_offer") {
        return;
    }
    let server = guided_offline::OfflineServer::start("happy", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn_sized(root.path(), None, &environment(&server.base_url), 80, 24);
    pty.wait_for("start", |s| s.contains("What are you here"));
    pty.send(b"p");
    pty.wait_for("build", |s| s.contains("Compete to choose"));
    pty.send(b"\r");
    pty.wait_for("input", |s| s.contains("Type below"));
    pty.send(b"A plan\r");
    pty.wait_for("participants", |s| s.contains("Who takes part"));
    pty.send(b"\x1b");
    pty.wait_for("back to input", |s| s.contains("Type below"));
    pty.send(b"\x1b");
    pty.wait_for("back to modes", |s| s.contains("Compete to choose"));
    pty.send(b"q");
    pty.wait_for("back to start", |s| s.contains("What are you here"));
    pty.send(b"\x07");
    pty.wait_for("expert", |s| s.contains("[p]lan"));
    capture(&pty, "expert");
    pty.send(b"\x07");
    pty.wait_for("guided", |s| s.contains("What are you here"));
    pty.send(b"\x1b");
    pty.wait_for("plain chat", |s| !s.contains("What are you here"));
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    // Persisted prior successful contest identities are the same data written by the live reducer.
    let preferences = root.path().join("data/menu-preferences.json");
    std::fs::write(&preferences,serde_json::json!({"guided":true,"expertOfferAnswered":false,"completedContests":["one","two","three"]}).to_string()).unwrap();
    let mut pty = Pty::spawn_sized(root.path(), None, &environment(&server.base_url), 80, 24);
    pty.wait_for("one-time offer", |s| s.contains("Switch to expert mode?"));
    capture(&pty, "offer");
    pty.send(b"n");
    pty.wait_for("offer dismissed", |s| !s.contains("Switch to expert mode?"));
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(preferences).unwrap()).unwrap();
    assert_eq!(value["expertOfferAnswered"], true);
}
