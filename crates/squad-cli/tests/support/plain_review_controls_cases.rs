// Included by plain_interactive.rs so these real-binary journeys share its PTY driver.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_native_room_commands_are_local_before_unaddressed_chat() {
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
        p.send("/models\n");
        let models = p.until("Choice:");
        assert!(
            models.contains("Current models")
                && models.contains("fixture/member0")
                && models.contains("fixture/judge"),
            "Native model information missing: {models}"
        );
        assert!(
            !models.contains("Send message"),
            "Local command became a paid chat: {models}"
        );
        assert!(
            fixture.chat_bodies().is_empty(),
            "Local model inspection dispatched a reply"
        );
        p.send("\n");
        p.until("Room message:");
        p.send("hello without a recipient\n");
        let approval = p.until("Choice:");
        assert!(approval.contains("Send message"), "{approval}");
        assert!(fixture.chat_bodies().is_empty());
        p.send("\n");
        let replies = p.until("Room message:");
        assert!(
            replies.contains("Reply from member0.") && replies.contains("Reply from member5."),
            "{replies}"
        );
        assert!(
            fixture
                .chat_bodies()
                .iter()
                .all(|body| !body.to_string().contains("/models")),
            "A native local command was sent as chat"
        );
        assert_eq!(
            fixture.chat_bodies().len(),
            6,
            "Unaddressed chat should broadcast once per member"
        );
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_ctrl_d_cancels_empty_and_partial_questions_without_approval() {
    let fixture = Arc::new(offline::OfflineServer::start("happy", 0, 0).await.unwrap());
    let base = fixture.base_url.clone();
    tokio::task::spawn_blocking(move || {
        for question in ["Key:", "Task:", "Approve work"] {
            for partial in ["", "unfinished input"] {
                let root = tempfile::tempdir().unwrap();
                let mut p =
                    Plain::start_setup(root.path(), &base, false, "200", question == "Key:");
                if question == "Key:" {
                    p.until("Key:");
                } else {
                    p.until("Choice:");
                    p.send("\n");
                    p.until("Choice:");
                    p.send("forge\n");
                    p.until("Task:");
                    if question == "Approve work" {
                        p.send("Build a reliable service\n");
                        p.until("Participants:");
                        p.send("\n");
                        let quote = p.until("Choice:");
                        assert!(quote.contains("Approve work"), "{quote}");
                    }
                }
                let before = fixture.chat_bodies().len();
                p.send(&format!("{partial}\x04"));
                p.finish(0);
                assert!(
                    p.text().contains("Input ended. Saved work is kept."),
                    "{}",
                    p.text()
                );
                assert_eq!(
                    fixture.chat_bodies().len(),
                    before,
                    "Ctrl+D approved work at {question} with partial {partial:?}"
                );
                let terminal = p
                    .master
                    .get_termios()
                    .expect("PTY termios remains readable");
                let flags = terminal.local_flags.bits() as u64;
                assert_ne!(
                    flags & rustix::termios::LocalModes::ICANON.bits() as u64,
                    0,
                    "Canonical terminal input was not restored"
                );
                assert_ne!(
                    flags & rustix::termios::LocalModes::ECHO.bits() as u64,
                    0,
                    "Terminal echo was not restored"
                );
            }
        }
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_text_decisions_have_numbered_defaults_and_literal_entry() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut setup = Plain::start_setup(root.path(), &base, false, "200", true);
        let key = setup.until("Choice:");
        assert!(key.contains("Key choices"), "{key}");
        assert!(
            key.contains("1. Leave setup without saving (default) (recommended)"),
            "{key}"
        );
        assert!(
            key.contains("2. Enter a hidden key")
                && key.contains("3. Back")
                && key.contains("4. Quit"),
            "{key}"
        );
        setup.send("\n");
        setup.finish(0);

        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("trace\n");
        for label in ["Task", "Participants", "Material"] {
            let choice = p.until("Choice:");
            assert!(choice.contains(&format!("{label} choices")), "{choice}");
            assert!(
                choice.contains("1. Use the displayed default text (default) (recommended)")
                    && choice.contains("2. Enter custom text")
                    && choice.contains("3. Back")
                    && choice.contains("4. Quit"),
                "{choice}"
            );
            if label == "Task" {
                p.send("2\n");
                p.until("Task:");
                p.send("1\n");
            } else {
                p.send("\n");
            }
        }
        let quote = p.until("Choice:");
        assert!(quote.contains("Approve work"), "{quote}");
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_empty_human_room_message_names_and_keeps_the_pause() {
    let fixture = Arc::new(
        offline::OfflineServer::start("human-steps", 0, 0)
            .await
            .unwrap(),
    );
    let base = fixture.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("debug\n");
        p.until("Task:");
        p.send("The resolver returned no address. The operator checks DNS.\n");
        p.until("Participants:");
        p.send("\n");
        for _ in 0..30 {
            let choice = p.until("Choice:");
            if choice.contains("Human input") {
                p.send("4\n");
                let message = p.until("Choice:");
                assert!(
                    message.contains("Room message choices")
                        && message.contains(
                            "1. Return to paused work without sending (default) (recommended)"
                        ),
                    "{message}"
                );
                let before = fixture.chat_bodies().len();
                p.send("\n");
                let paused = p.until("Choice:");
                assert!(
                    paused.contains("Human input") && paused.contains("unknown test result"),
                    "{paused}"
                );
                assert_eq!(
                    fixture.chat_bodies().len(),
                    before,
                    "Empty room input resumed paid work"
                );
                p.send("quit\n");
                p.finish(0);
                return;
            }
            p.send("\n");
        }
        panic!("Debug did not pause: {}", p.text());
    })
    .await
    .unwrap();
}
