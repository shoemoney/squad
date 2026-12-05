// Regression journeys from fix-check-plain-mode.md. Approval policy belongs to core.
async fn fix_initial_enter_policy(mode: &'static str, ping: bool) {
    let server = offline::OfflineServer::start("plain-followup-expensive", 0, 0)
        .await
        .unwrap();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_parameters(
            root.path(),
            &server.base_url,
            false,
            "20000",
            false,
            (false, ping, Some("0.01")),
        );
        p.until("Choice:");
        p.send("\n");
        if !ping {
            p.until("Choice:");
            p.send(&format!("{mode}\n"));
            if mode == "Just chat" {
                p.until("Room message:");
                p.send("Review the service.\n");
            } else {
                p.until("Task:");
                p.send("Build an HTTP service.\n");
                p.until("Participants:");
                p.send("\n");
            }
        }
        let quote = p.until("Choice:");
        assert!(
            quote.contains("dollars") && quote.contains("Remaining daily limit"),
            "{quote}"
        );
        assert_eq!(review_generation_count(&server), 0, "work before review");
        assert!(server.ping_requests().is_empty());
        p.send("\n");
        let after = p.until("Choice:");
        assert_eq!(
            review_generation_count(&server),
            0,
            "Enter approved {mode} above threshold: {after}"
        );
        assert!(
            server.ping_requests().is_empty(),
            "Enter approved startup checks"
        );
        assert!(
            quote
                .lines()
                .any(|l| l.contains("Back") && l.contains("(recommended)")),
            "Above-threshold default must be Back: {quote}"
        );
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_initial_forge_enter_cannot_approve_above_ceiling_threshold() {
    fix_initial_enter_policy("forge", false).await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_initial_tournament_enter_cannot_approve_above_ceiling_threshold() {
    fix_initial_enter_policy("tournament", false).await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_chat_enter_cannot_approve_above_ceiling_threshold() {
    fix_initial_enter_policy("Just chat", false).await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_debate_collection_enter_cannot_approve_above_ceiling_threshold() {
    fix_initial_enter_policy("debate", false).await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_grill_collection_enter_cannot_approve_above_ceiling_threshold() {
    fix_initial_enter_policy("grill", false).await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_startup_enter_cannot_approve_above_ceiling_threshold() {
    fix_initial_enter_policy("Startup checks", true).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_paid_setup_enter_cannot_approve_above_ceiling_threshold() {
    let server = offline::OfflineServer::start("wizard-paid", 0, 0)
        .await
        .unwrap();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_parameters(
            root.path(),
            &server.base_url,
            false,
            "200",
            true,
            (false, false, Some("0")),
        );
        p.until("Key:");
        p.send("fixture-key\n");
        p.until("Choice:");
        p.send("2\n");
        let quote = p.until("Choice:");
        assert!(quote.contains("Model checks"), "{quote}");
        assert_eq!(review_generation_count(&server), 0);
        assert!(server.ping_requests().is_empty());
        assert!(server.probe_requests().is_empty());
        p.send("\n");
        let after = p.until("Choice:");
        assert_eq!(
            review_generation_count(&server),
            0,
            "Enter approved paid scan: {after}"
        );
        assert!(
            server.ping_requests().is_empty(),
            "Enter approved paid scan: {after}"
        );
        assert!(
            server.probe_requests().is_empty(),
            "Enter approved paid readiness probes: {after}"
        );
        assert!(
            quote
                .lines()
                .any(|l| l.contains("Back") && l.contains("(recommended)")),
            "{quote}"
        );
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_price_review_eof_says_cancelled_and_dispatches_nothing() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &server.base_url, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("forge\n");
        p.until("Task:");
        p.send("Build an HTTP service.\n");
        p.until("Participants:");
        p.send("\n");
        let quote = p.until("Choice:");
        assert!(quote.contains("Approve work"), "{quote}");
        p.send("unfinished approval\x04");
        p.finish(0);
        assert_eq!(review_generation_count(&server), 0);
        assert!(
            p.text().contains(
                "Price review cancelled. No work was approved and no new charge was made."
            ),
            "{}",
            p.text()
        );
        let mut resumed = Plain::start(root.path(), &server.base_url, true, "200");
        let question = resumed.until("Choice:");
        assert!(
            !question.contains("Approve work"),
            "EOF left pending approval: {question}"
        );
        assert_eq!(review_generation_count(&server), 0);
        resumed.send("quit\n");
        resumed.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_followup_uses_ceiling_when_likely_price_is_below_threshold() {
    let server = offline::OfflineServer::start("plain-followup-expensive", 0, 0)
        .await
        .unwrap();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_parameters(
            root.path(),
            &server.base_url,
            false,
            "20000",
            false,
            (false, false, Some("50")),
        );
        for _ in 0..4 {
            p.until("Choice:");
            p.send("\n");
        }
        for _ in 0..100 {
            let q = p.until("Choice:");
            if q.contains("Next step") {
                break;
            }
            p.send(if q.contains("Read document") {
                "3\n"
            } else {
                "1\n"
            });
        }
        p.send("103\n");
        let quote = p.until("Choice:");
        let amount = |pattern: &str| {
            regex::Regex::new(pattern)
                .unwrap()
                .captures(&quote)
                .unwrap()[1]
                .parse::<f64>()
                .unwrap()
        };
        assert!(amount(r"Likely ([0-9]+\.[0-9]+) dollars") < 50.0, "{quote}");
        assert!(
            amount(r"at most ([0-9]+\.[0-9]+) dollars") > 50.0,
            "{quote}"
        );
        let before = review_generation_count(&server);
        p.send("\n");
        let after = p.until("Choice:");
        assert_eq!(
            review_generation_count(&server),
            before,
            "Enter approved high ceiling despite low likely price: {after}"
        );
        assert!(
            quote
                .lines()
                .any(|l| l.contains("Back") && l.contains("(recommended)")),
            "{quote}"
        );
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_price_review_actual_terminal_hangup_never_dispatches() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &server.base_url, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("forge\n");
        p.until("Task:");
        p.send("Build a service.\n");
        p.until("Participants:");
        p.send("\n");
        let quote = p.until("Choice:");
        assert!(quote.contains("Approve work"), "{quote}");
        p.hangup();
        let deadline = Instant::now() + Duration::from_secs(20);
        while p.child.try_wait().unwrap().is_none() {
            assert!(
                Instant::now() < deadline,
                "Terminal hangup failed to end price review"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(
            review_generation_count(&server),
            0,
            "Hangup admitted paid work"
        );
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tournament_reservation_below_four_does_not_make_nine_dollar_ceiling_implicit() {
    let fixture = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    tokio::task::spawn_blocking(move || {
        for typed in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut plain = Plain::start_parameters(
                root.path(), &fixture.base_url, false, "150", false, (false, false, Some("4")),
            );
            for title in ["Start", "Choose a mode", "Task choices", "Participants choices"] {
                let prompt = plain.until("Choice:");
                assert!(prompt.contains(title), "{prompt}");
                plain.send("\n");
            }
            let quote = plain.until("Choice:");
            let dollars = |field: &str| {
                quote.lines()
                    .find_map(|line| line.strip_prefix(field))
                    .and_then(|value| value.split_whitespace().next())
                    .unwrap_or_else(|| panic!("{field} missing: {quote}"))
                    .parse::<f64>()
                    .unwrap()
            };
            let reservation = dollars("Reserved cost ");
            let ceiling = dollars("Worst-case approval ceiling ");
            assert!(reservation < 4.0 && (9.0..10.0).contains(&ceiling), "{quote}");
            eprintln!("At a $4 threshold, the displayed reservation is {reservation:.2} and the ceiling is {ceiling:.2}");
            assert!(quote.lines().any(|row| row.contains("Back") && row.contains("(recommended)")), "{quote}");
            assert!(fixture.chat_bodies().is_empty(), "quote itself sent provider work");
            let sessions = squad_cli::sessions::list(&root.path().join("data")).unwrap();
            let db = rusqlite::Connection::open(&sessions[0].store_path).unwrap();
            let pending: String = db.query_row(
                "SELECT payload FROM events WHERE kind='tournament.preflight' ORDER BY seq DESC LIMIT 1",
                [], |row| row.get(0),
            ).unwrap();
            let pending: squad_protocol::TournamentPreflight = serde_json::from_str(&pending).unwrap();
            assert!(pending.base.confirmation_required);
            plain.send(if typed { "1\n" } else { "\n" });
            if typed {
                plain.until("Models are working.");
                let deadline = Instant::now() + Duration::from_secs(20);
                while fixture.chat_bodies().is_empty() {
                    assert!(Instant::now() < deadline, "Typed approval never reached the provider: {}", plain.text());
                    std::thread::sleep(Duration::from_millis(10));
                }
                plain.send("\x03");
                plain.finish(130);
            } else {
                let prompt = plain.until("Choice:");
                assert!(!prompt.contains("Models are working."), "{prompt}");
                assert!(fixture.chat_bodies().is_empty(), "Enter approved the Tournament ceiling");
                plain.send("quit\n");
                plain.finish(0);
                assert!(fixture.chat_bodies().is_empty(), "cancellation sent provider work");
            }
            let resolution: String = db.query_row(
                "SELECT payload FROM events WHERE kind='contest.preflight.result' AND json_extract(payload,'$.planId')=? ORDER BY seq DESC LIMIT 1",
                [pending.base.plan_id.to_string()], |row| row.get(0),
            ).unwrap();
            let resolution: squad_protocol::ContestPreflightResult = serde_json::from_str(&resolution).unwrap();
            assert_eq!(resolution.contest_id, pending.base.contest_id);
            assert_eq!(resolution.status, if typed { squad_protocol::PreflightStatus::Confirmed } else { squad_protocol::PreflightStatus::Cancelled });
            if typed {
                assert_eq!(resolution.confirmation, Some(squad_protocol::Confirmation::Explicit));
            }
        }
    })
    .await
    .unwrap();
}
