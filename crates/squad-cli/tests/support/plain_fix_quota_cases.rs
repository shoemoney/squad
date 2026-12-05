#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_plain_runtime_quota_holds_until_exact_paid_quote_is_typed() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use wiremock::{
        Mock, MockServer, Request, ResponseTemplate,
        matchers::{method, path},
    };

    let root = tempfile::tempdir().unwrap();
    let provider = MockServer::start().await;
    let paid_posts = Arc::new(AtomicUsize::new(0));
    let mut catalog = offline::catalog();
    let mut free_member = catalog["data"][0].clone();
    free_member["id"] = serde_json::json!("fixture/member0:free");
    free_member["pricing"] = serde_json::json!({"prompt":"0","completion":"0"});
    catalog["data"].as_array_mut().unwrap().push(free_member);
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&catalog))
        .mount(&provider)
        .await;

    let sessions = root.path().join("data/sessions");
    let observed = Arc::clone(&paid_posts);
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(move |incoming: &Request| {
            let body: serde_json::Value = serde_json::from_slice(&incoming.body).unwrap();
            if body["model"] == "fixture/member0:free" {
                let database = std::fs::read_dir(&sessions)
                    .unwrap()
                    .filter_map(Result::ok)
                    .map(|entry| entry.path().join("squad.db"))
                    .find(|path| path.is_file())
                    .unwrap();
                let db = rusqlite::Connection::open(database).unwrap();
                db.busy_timeout(Duration::from_secs(1)).unwrap();
                // Advance the episode to its final automatic replacement, as
                // the shared core paid-quota regression does. The real 429
                // below creates and commits the production hold and facts.
                assert_eq!(
                    db.execute(
                        "UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.quotaAutomaticReplacements',2)
                         WHERE target='member0' AND kind='reply' AND status='running'",
                        [],
                    )
                    .unwrap(),
                    1
                );
                let reset = (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp_millis();
                return ResponseTemplate::new(429)
                    .insert_header("x-ratelimit-reset", reset.to_string().as_str())
                    .set_body_json(serde_json::json!({
                        "error":{"code":429,"message":"free-models-per-day"}
                    }));
            }
            let model = body["model"].as_str().unwrap();
            if model == "fixture/member0" {
                observed.fetch_add(1, Ordering::SeqCst);
            }
            let result = serde_json::json!({
                "id":format!("quota-{}", squad_protocol::EventId::new()),
                "model":model,
                "choices":[{"index":0,"delta":{"content":"A safe bridge proposal."},"finish_reason":"stop"}],
                "usage":{"prompt_tokens":12,"completion_tokens":6,"cost":0.000024}
            });
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string(format!("data: {result}\n\ndata: [DONE]\n\n"))
        })
        .mount(&provider)
        .await;

    let base = format!("{}/api/v1/", provider.uri());
    tokio::task::spawn_blocking(move || {
        let mut p = Plain::start_parameters_with_free_member(
            root.path(),
            &base,
            false,
            "1000",
            false,
            (false, false, Some("0.01")),
            true,
        );
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("tournament\n");
        p.until("Task:");
        p.send("Design a safe bridge.\n");
        p.until("Participants:");
        p.send("\n");
        let preview = p.until("Choice:");
        assert!(preview.contains("Approve work"), "{preview}");
        p.send("1\n");

        let quota = p.until("Choice:");
        assert!(quota.contains("Recorded provider reset:"), "{quota}");
        assert!(
            quota.contains("Wait and resume this saved session later (default) (recommended)"),
            "{quota}"
        );
        assert!(
            quota.contains("Stop the whole contest and keep saved results"),
            "{quota}"
        );
        assert!(
            quota.contains("4. Review paid switching") && quota.contains("6. Quit"),
            "{quota}"
        );
        assert_eq!(paid_posts.load(Ordering::SeqCst), 0);

        p.send("4\n");
        let review = p.until("Choice:");
        assert!(
            review.contains("Paid continuation quote")
                && review.contains("full call bound")
                && review.contains("Remaining daily limit")
                && review.contains("2. Stay here and keep this quote (default) (recommended)"),
            "{review}"
        );
        p.send("\n");
        let same_quote = p.until("Choice:");
        assert!(
            same_quote.contains("Paid continuation quote"),
            "{same_quote}"
        );
        assert!(
            !same_quote.contains("Paid continuation approved"),
            "{same_quote}"
        );
        assert_eq!(paid_posts.load(Ordering::SeqCst), 0);

        p.send("1\n");
        p.until("Paid continuation approved.");
        let deadline = Instant::now() + Duration::from_secs(15);
        while paid_posts.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(paid_posts.load(Ordering::SeqCst), 1, "{}", p.text());
        p.send("\x03");
        p.finish(130);
    })
    .await
    .unwrap();
}
