#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fix_paid_tournament_discloses_the_whole_guided_path_before_review() {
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
            (false, false, Some("0.01")),
        );
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("tournament\n");
        p.until("Task:");
        p.send("Build an HTTP service.\n");
        p.until("Participants:");
        p.send("\n");
        let review = p.until("Choice:");
        let (path, stage_review) = review.split_once("Cost preview.").unwrap();
        for label in [
            "Whole guided path before paid work.",
            "Planned full-attempt bound:",
            "Remaining daily limit:",
            "tournament: first-pass bound",
            "attack: first-pass bound",
            "patch: first-pass bound",
            "nancy: first-pass bound",
            "prd: first-pass bound",
            "Each later stage requires its own review",
            "free models",
            "cheaper paid models",
            "full terminal interface",
        ] {
            assert!(path.contains(label), "missing {label}: {path}");
        }
        assert!(stage_review.contains("Approve work"), "{stage_review}");
        assert!(stage_review.contains("Cancel work"), "{stage_review}");
        assert!(stage_review.contains("Search fees:"), "{stage_review}");
        assert!(stage_review.contains("answer calls"), "{stage_review}");
        assert_eq!(review_generation_count(&server), 0);
        p.send("quit\n");
        p.finish(0);
        assert_eq!(review_generation_count(&server), 0);
    })
    .await
    .unwrap();
}
