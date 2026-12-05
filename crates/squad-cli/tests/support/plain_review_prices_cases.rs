fn review_generation_count(server: &offline::OfflineServer) -> usize {
    (0..6)
        .map(|i| server.chat_requests(&format!("fixture/member{i}")))
        .sum::<usize>()
        + server.chat_requests("fixture/judge")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_f2_explicit_run_can_approve_above_two_dollars_but_enter_cannot() {
    let server = offline::OfflineServer::start("plain-followup-expensive", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_parameters(
            root.path(),
            &base,
            false,
            "20000",
            false,
            (false, false, Some("2")),
        );
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("\n");
        p.until("Task:");
        p.send("\n");
        p.until("Participants:");
        p.send("\n");
        for _ in 0..100 {
            let chunk = p.until("Choice:");
            if chunk.contains("Next step") {
                break;
            }
            p.send(if chunk.contains("Read document") {
                "3\n"
            } else {
                "1\n"
            });
        }
        p.send("103\n");
        let quote = p.until("Choice:");
        assert!(quote.contains("Next step"), "{quote}");
        let amount = regex::Regex::new(r"Likely ([0-9]+\.[0-9]+) dollars")
            .unwrap()
            .captures_iter(&quote)
            .map(|c| c[1].parse::<f64>().unwrap())
            .fold(0.0, f64::max);
        assert!(amount > 2.0, "fixture did not exercise high price: {quote}");
        let before = review_generation_count(&server);
        p.send("\n");
        let back = p.until("Choice:");
        assert!(back.contains("Next step"), "{back}");
        assert_eq!(
            review_generation_count(&server),
            before,
            "Enter approved high-price work"
        );
        p.send("103\n");
        let quote = p.until("Choice:");
        let run = quote
            .lines()
            .find(|l| l.contains("Run this step") || l.trim_start().starts_with("103."))
            .unwrap()
            .trim()
            .split('.')
            .next()
            .unwrap()
            .to_owned();
        p.send(&format!("{run}\n"));
        for _ in 0..100 {
            let chunk = p.until("Choice:");
            assert!(
                !chunk.contains("Next step") || p.text().matches("Saved file:").count() >= 2,
                "Explicit Run returned without running the approved follow-up: {chunk}"
            );
            if p.text().matches("Saved file:").count() >= 2 && chunk.contains("Next step") {
                break;
            }
            p.send(if chunk.contains("Read document") {
                "3\n"
            } else {
                "1\n"
            });
        }
        assert!(
            p.text().matches("Saved file:").count() >= 2,
            "Explicit Run did not save the follow-up: {}",
            p.text()
        );
        assert_mode_outcome(root.path(), "blow_it_up");
        assert!(review_generation_count(&server) > before);
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_f1_startup_checks_require_price_bearing_approval() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_options(
            root.path(),
            &server.base_url,
            false,
            "200",
            false,
            false,
            true,
        );
        p.until("Choice:");
        p.send("\n");
        let approval = p.until("Choice:");
        assert!(
            approval.contains("Startup checks")
                && approval.contains("dollars")
                && approval.contains("Remaining daily limit"),
            "{approval}"
        );
        assert!(
            approval.contains("saved session only")
                && approval.contains("local calendar day")
                && approval.contains("Other sessions have separate ledgers"),
            "{approval}"
        );
        assert_eq!(
            review_generation_count(&server),
            0,
            "startup spent before approval"
        );
        assert!(server.ping_requests().is_empty());
        p.send("quit\n");
        p.finish(0);
        assert_eq!(review_generation_count(&server), 0);
        let mut approved = Plain::start_options(
            root.path(),
            &server.base_url,
            false,
            "200",
            false,
            false,
            true,
        );
        approved.until("Choice:");
        approved.send("\n");
        let quote = approved.until("Choice:");
        assert!(
            quote.contains("Startup checks") && quote.contains("200.00 dollars"),
            "{quote}"
        );
        assert!(server.ping_requests().is_empty());
        approved.send("1\n");
        let opened = approved.until("Choice:");
        assert!(opened.contains("Choose a mode"), "{opened}");
        assert!(
            !server.ping_requests().is_empty(),
            "Approved startup did not check models"
        );
        approved.send("quit\n");
        approved.finish(0);
    })
    .await
    .unwrap();
}

async fn review_price_before_dispatch(mode: &'static str) {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &server.base_url, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send(&format!("{mode}\n"));
        if mode == "Just chat" {
            p.until("Room message:");
            p.send("ordinary unaddressed sentence\n");
        } else {
            p.until("Task:");
            p.send("Review the HTTP service deployment.\n");
            p.until("Participants:");
            p.send("\n");
        }
        let approval = p.until("Choice:");
        assert!(
            approval.contains("Cost bound")
                && approval.contains("Remaining daily limit")
                && approval.contains("dollars"),
            "{mode}: {approval}"
        );
        assert!(
            approval.contains("1.") && approval.contains("recommended"),
            "{approval}"
        );
        assert!(
            approval.contains("saved session only")
                && approval.contains("local calendar day")
                && approval.contains("Other sessions have separate ledgers"),
            "{approval}"
        );
        assert_eq!(
            review_generation_count(&server),
            0,
            "{mode} spent before approval"
        );
        p.send("1\n");
        let deadline = Instant::now() + Duration::from_secs(20);
        while review_generation_count(&server) == 0 {
            assert!(
                Instant::now() < deadline,
                "approved {mode} did not dispatch: {}",
                p.text()
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        p.send("\x03");
        p.finish(130);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_f1_chat_requires_price_bearing_approval() {
    review_price_before_dispatch("Just chat").await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_f1_debate_collection_requires_price_bearing_approval() {
    review_price_before_dispatch("debate").await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_f1_grill_collection_requires_price_bearing_approval() {
    review_price_before_dispatch("grill").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_f1_paused_room_chat_has_a_fresh_bound_before_dispatch() {
    let server = offline::OfflineServer::start("human-steps", 0, 0)
        .await
        .unwrap();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &server.base_url, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("debug\n");
        p.until("Task:");
        p.send("DNS fails intermittently.\n");
        p.until("Participants:");
        p.send("\n");
        for _ in 0..60 {
            let question = p.until("Choice:");
            if question.contains("Human input") {
                break;
            }
            p.send("\n");
        }
        let before = review_generation_count(&server);
        p.send("4\n");
        p.until("Room message:");
        p.send("@member0 help me inspect this service\n");
        let quote = p.until("Choice:");
        assert!(
            quote.contains("Send message")
                && quote.contains("Cost bound up to")
                && quote.contains("Remaining daily limit"),
            "{quote}"
        );
        assert_eq!(
            review_generation_count(&server),
            before,
            "Paused chat dispatched without fresh approval"
        );
        p.send("quit\n");
        p.finish(0);
        assert_eq!(review_generation_count(&server), before);
    })
    .await
    .unwrap();
}

async fn review_configured_followup_policy(
    scenario: &'static str,
    budget: &'static str,
    threshold: &'static str,
    enter_runs: bool,
) {
    let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start_parameters(
            root.path(),
            &server.base_url,
            false,
            budget,
            false,
            (false, false, Some(threshold)),
        );
        for title in [
            "Start",
            "Choose a mode",
            "Task choices",
            "Participants choices",
        ] {
            let question = p.until("Choice:");
            assert!(question.contains(title), "{question}");
            p.send("\n");
        }
        for _ in 0..100 {
            let question = p.until("Choice:");
            if question.contains("Next step") {
                break;
            }
            p.send(if question.contains("Read document") {
                "3\n"
            } else {
                "1\n"
            });
        }
        p.send("103\n");
        let quote = p.until("Choice:");
        let expected = regex::Regex::new(r"Likely ([0-9]+\.[0-9]+) dollars")
            .unwrap()
            .captures(&quote)
            .unwrap()[1]
            .parse::<f64>()
            .unwrap();
        let policy = threshold.parse::<f64>().unwrap();
        if enter_runs {
            assert!(expected > 2.0 && expected < policy, "{quote}");
            let maximum = regex::Regex::new(r"at most ([0-9]+\.[0-9]+) dollars")
                .unwrap()
                .captures(&quote)
                .unwrap()[1]
                .parse::<f64>()
                .unwrap();
            assert!(
                maximum < policy,
                "The default must fit the configured threshold even at the quoted maximum: {quote}"
            );
        } else {
            assert!(expected > policy && expected < 2.0, "{quote}");
        }
        let before = review_generation_count(&server);
        p.send("\n");
        if !enter_runs {
            let back = p.until("Choice:");
            assert!(
                back.contains("Next step") && p.text().matches("Saved file:").count() == 1,
                "Enter ignored the configured {threshold} dollar threshold: {back}"
            );
            assert_eq!(
                review_generation_count(&server),
                before,
                "Enter approved above configured threshold"
            );
        } else {
            for _ in 0..100 {
                let question = p.until("Choice:");
                assert!(
                    !question.contains("Next step") || p.text().matches("Saved file:").count() >= 2,
                    "Enter incorrectly retained the default two-dollar threshold: {question}"
                );
                if question.contains("Next step") {
                    break;
                }
                p.send(if question.contains("Read document") {
                    "3\n"
                } else {
                    "1\n"
                });
            }
            assert_mode_outcome(root.path(), "blow_it_up");
            assert!(review_generation_count(&server) > before);
        }
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_f2_lower_configured_threshold_keeps_enter_safe() {
    review_configured_followup_policy("happy", "200", "0.01", false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_f2_higher_configured_threshold_allows_enter_within_policy() {
    review_configured_followup_policy("plain-followup-expensive", "20000", "500", true).await;
}
