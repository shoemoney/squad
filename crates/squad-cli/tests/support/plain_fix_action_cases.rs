// Included by plain_interactive.rs; every journey runs the real Squad binary in a PTY.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_local_actions_offer_specific_routes_without_provider_calls() {
    let fixture = Arc::new(offline::OfflineServer::start("happy", 0, 0).await.unwrap());
    let base = fixture.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("Just chat\n");
        p.until("Room message:");
        p.send("@member0 hello\n");
        let send = p.until("Choice:");
        assert!(send.contains("Send message"), "{send}");
        p.send("1\n");
        let reply = p.until("Room message:");
        assert!(reply.contains("Reply from member0."), "{reply}");
        let before = fixture.chat_bodies().len();
        assert_eq!(before, 1, "Fixture should have exactly one committed reply");
        for (command, expected) in [
            ("/export room", "squad export room"),
            ("/save", "squad export room"),
            ("/sessions", "squad sessions rename"),
            ("/theme", "squad theme list"),
        ] {
            p.send(&format!("{command}\n"));
            let response = p.until("Choice:");
            assert!(response.contains(expected), "{command}: {response}");
            assert!(
                response.contains("--data-dir") || command == "/theme",
                "Route lacks the active store: {response}"
            );
            assert!(!response.contains("COMMAND_NOT_IMPLEMENTED"), "{response}");
            assert!(
                !response.contains("Send message"),
                "Local command entered paid approval: {response}"
            );
            assert_eq!(
                fixture.chat_bodies().len(),
                before,
                "{command} dispatched provider work"
            );
            assert!(
                response.contains("Room message choices"),
                "Local action did not return to chat: {response}"
            );
            p.send("2\n");
            p.until("Room message:");
        }
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_named_sessions_and_lifecycle_replacements_are_visible() {
    let fixture = Arc::new(offline::OfflineServer::start("happy", 0, 0).await.unwrap());
    let base = fixture.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let store = root.path().join("data");
        let saved = squad_cli::sessions::select(&store, None, true).unwrap();
        squad_cli::sessions::rename(&store, &saved.id, "Named launch notes").unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("2\n");
        let sessions = p.until("Choice:");
        assert!(
            sessions.contains("Named launch notes"),
            "Saved name missing: {sessions}"
        );
        assert!(
            sessions.contains("squad sessions rename")
                && sessions.contains("squad sessions delete"),
            "Missing lifecycle routes: {sessions}"
        );
        assert!(
            sessions.contains("--data-dir") && sessions.contains(&saved.id),
            "Lifecycle instructions lack root/id: {sessions}"
        );
        assert!(sessions.contains("quit"), "Missing exit route: {sessions}");
        assert!(
            fixture.chat_bodies().is_empty(),
            "Listing sessions called providers"
        );
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_full_screen_action_limits_name_concrete_alternatives() {
    let fixture = Arc::new(offline::OfflineServer::start("happy", 0, 0).await.unwrap());
    let base = fixture.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        let startup = p.until("Choice:");
        for action in [
            "Help topic search",
            "command palette",
            "history search",
            "copy",
            "quoted reply",
            "focused reply",
            "grid",
            "trace overlay",
            "diagnostic overlay",
        ] {
            assert!(startup.contains(action), "Undisclosed {action}: {startup}");
        }
        assert!(
            startup.contains("squad export room") && startup.contains("squad doctor"),
            "Missing reading/diagnostic alternatives: {startup}"
        );
        assert!(
            startup.contains("squad without --plain") && startup.contains("quit"),
            "Missing full-screen route: {startup}"
        );
        assert!(fixture.chat_bodies().is_empty());
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_roster_discloses_ready_shortcut_and_expert_detail_limits() {
    let fixture = Arc::new(
        offline::OfflineServer::start("wizard-free", 0, 0)
            .await
            .unwrap(),
    );
    let base = fixture.base_url.clone();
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
        assert!(
            roster.contains("ready-model shortcut") && roster.contains("model numbers"),
            "Missing ready alternative: {roster}"
        );
        assert!(
            roster.contains("Expert detail columns") && roster.contains("squad without --plain"),
            "Missing expert-detail alternative: {roster}"
        );
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_session_resume_route_retains_the_active_settings_file() {
    let fixture = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let store = root.path().join("data");
        let saved = squad_cli::sessions::select(&store, None, true).unwrap();
        let mut p = Plain::start(root.path(), &fixture.base_url, false, "200");
        p.until("Choice:");
        p.send("2\n");
        let listing = p.until("Choice:");
        let resume = listing
            .lines()
            .find(|line| line.starts_with("Resume:"))
            .unwrap();
        assert!(
            resume.contains(&saved.id) && resume.contains("--env-file '/dev/null'"),
            "Resume lost the active settings file: {resume}"
        );
        assert_eq!(review_generation_count(&fixture), 0);
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}
