// Included by plain_interactive.rs; all cases launch the real CLI in its PTY.

fn fix_assert_literal_choices(prompt: &str) {
    assert!(
        prompt.contains("1. ") && prompt.contains("[Enter]"),
        "{prompt}"
    );
    assert!(
        prompt.contains("2. Enter custom text") && prompt.contains("[type text]"),
        "{prompt}"
    );
    assert!(
        prompt.contains("3. Back [back]") && prompt.contains("4. Quit [quit]"),
        "{prompt}"
    );
    assert_eq!(prompt.matches("(recommended)").count(), 1, "{prompt}");
    assert!(prompt.contains("Numbers are literal answers"), "{prompt}");
}

async fn fix_custom_literal_case(retry: &'static str) {
    let fixture = Arc::new(offline::OfflineServer::start("happy", 0, 0).await.unwrap());
    let base = fixture.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("forge\n");
        p.until("Choice:");
        p.send("2\n");
        let initial = p.until("Task:");
        let prompt = match retry {
            "file" => {
                p.send(&format!(
                    "file:{}/missing-input.txt\n",
                    root.path().display()
                ));
                let prompt = p.until("Task:");
                assert!(prompt.contains("Cannot read that UTF-8 file"), "{prompt}");
                prompt
            }
            "overflow" => {
                p.send(&format!("{}\n", "x".repeat(65537)));
                let prompt = p.until("Task:");
                assert!(prompt.contains("Input exceeded 65536 bytes"), "{prompt}");
                prompt
            }
            "help" => {
                p.send("help\n");
                let prompt = p.until("Task:");
                assert!(prompt.contains("Help for Task"), "{prompt}");
                prompt
            }
            _ => initial,
        };
        fix_assert_literal_choices(&prompt);
        assert!(fixture.chat_bodies().is_empty());
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_custom_literal_initial_repeats_labelled_choices() {
    fix_custom_literal_case("initial").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_custom_literal_file_repeats_labelled_choices() {
    fix_custom_literal_case("file").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_custom_literal_overflow_repeats_labelled_choices() {
    fix_custom_literal_case("overflow").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_custom_literal_help_repeats_labelled_choices() {
    fix_custom_literal_case("help").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_work_controls_label_continue_stop_and_quit() {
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
        p.send("1\n");
        let working = p.until("Stage:");
        assert!(
            working.contains("1. Continue working [Enter] (default) (recommended)"),
            "{working}"
        );
        assert!(
            working.contains("2. Stop work [stop]") && working.contains("3. Quit [quit]"),
            "{working}"
        );
        assert_eq!(working.matches("(recommended)").count(), 1, "{working}");
        p.send("stop\n");
        let stopped = p.until("Choice:");
        assert!(stopped.contains("Stopping work."), "{stopped}");
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_census_replacement_default_names_the_saved_plan() {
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
        p.send("census\n");
        p.until("Task:");
        p.send("The resolver returned no address. The operator checks DNS.\n");
        p.until("Participants:");
        p.send("\n");
        for _ in 0..60 {
            let menu = p.until("Choice:");
            if menu.contains("Census pause") {
                p.send("2\n");
                let plan = p.until("Choice:");
                assert!(
                    plan.contains("1. Continue with saved plan (default) (recommended)"),
                    "{plan}"
                );
                assert_eq!(plan.matches("(recommended)").count(), 1, "{plan}");
                assert!(
                    plan.contains("3. Back") && plan.contains("4. Quit"),
                    "{plan}"
                );
                let before = fixture.chat_bodies().len();
                p.send("quit\n");
                p.finish(0);
                assert_eq!(fixture.chat_bodies().len(), before);
                return;
            }
            p.send("1\n");
        }
        panic!("Census never paused: {}", p.text());
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_fatal_plain_configuration_failure_lists_next_options() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "invalid-budget");
        p.finish(3);
        let output = p.text();
        assert!(output.contains("Next options:"), "{output}");
        assert!(
            output.contains("1. Fix configuration and retry (recommended)"),
            "{output}"
        );
        assert!(
            output.contains("2. Read configuration help") && output.contains("squad --help"),
            "{output}"
        );
        assert!(
            output.contains("3. Leave") && output.contains("already exited"),
            "{output}"
        );
        assert_eq!(output.matches("(recommended)").count(), 1, "{output}");
    })
    .await
    .unwrap();
}
