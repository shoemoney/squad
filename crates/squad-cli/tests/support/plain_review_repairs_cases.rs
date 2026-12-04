// Real-binary regression journeys for native edit and judge-repair handoffs.
fn repair_choose(p: &mut Plain, menu: &str, label: &str) {
    let number = menu
        .lines()
        .find(|line| line.contains(label))
        .and_then(|line| line.trim().split_once('.'))
        .map(|(number, _)| number.parse::<usize>().unwrap())
        .unwrap_or_else(|| panic!("Missing {label:?}: {menu}"));
    p.send(&format!("{number}\n"));
}

fn repair_model_roster(store: &Path) -> Vec<(String, String, String)> {
    let db =
        rusqlite::Connection::open_with_flags(store, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    let mut query = db
        .prepare("SELECT nick,role,resolved_slug FROM models ORDER BY role,roster_order,nick")
        .unwrap();
    query
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
}

fn repair_result_menu(p: &mut Plain) -> String {
    for _ in 0..80 {
        let menu = p.until("Choice:");
        if menu.contains("Next step") || menu.contains("Recovery") {
            return menu;
        }
        if menu.contains("Read document") {
            repair_choose(p, &menu, "Done");
        } else {
            p.send("\n");
        }
    }
    panic!("No result decision: {}", p.text());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_failed_result_edit_retains_the_complete_request_and_retries() {
    let server = offline::OfflineServer::start("plain-edit-retry", 0, 0)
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
        p.send("ORIGINAL_REPAIR_REQUEST Write a complete service announcement.\n");
        p.until("Participants:");
        p.send("\n");
        let failed = repair_result_menu(&mut p);
        assert!(failed.contains("Edit the plan or question"), "{failed}");
        let saved_before = saved_documents(root.path());
        repair_choose(&mut p, &failed, "Edit the plan or question");
        let draft = p.until("Choice:");
        assert!(
            draft.contains("Draft request") && draft.contains("ORIGINAL_REPAIR_REQUEST"),
            "The retained editor was not shown: {draft}"
        );
        repair_choose(&mut p, &draft, "Edit request");
        let request = p.until("Request:");
        assert!(
            request.contains("@all") && request.contains("ORIGINAL_REPAIR_REQUEST"),
            "Incomplete original request: {request}"
        );
        p.send("@all $forge EDITED_REPAIR_REQUEST Write a complete service announcement.\n");
        let completed = repair_result_menu(&mut p);
        assert!(p.text().contains("Work completed."), "{completed}");
        assert!(
            saved_documents(root.path()).contains(&saved_before),
            "Editing removed the earlier saved result"
        );
        assert_mode_outcome(root.path(), "forge");
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
    assert!(server.chat_bodies().iter().any(|body| {
        body["messages"]
            .to_string()
            .contains("EDITED_REPAIR_REQUEST")
    }));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_prestart_edit_retains_the_rejected_request_and_can_retry() {
    let server = Arc::new(
        offline::OfflineServer::start("plain-prestart-edit", 0, 0)
            .await
            .unwrap(),
    );
    let fixture = server.clone();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "0.000001");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("tournament\n");
        p.until("Task:");
        p.send("RETAINED_PRESTART_REQUEST Why test software?\n");
        p.until("Participants:");
        p.send("\n");
        let refused = repair_result_menu(&mut p);
        assert!(refused.contains("Recovery"), "{refused}");
        assert!(
            fixture.chat_bodies().is_empty(),
            "Paid work dispatched before the budget refusal"
        );
        repair_choose(&mut p, &refused, "Edit");
        let draft = p.until("Choice:");
        assert!(
            draft.contains("Draft request")
                && draft.contains("RETAINED_PRESTART_REQUEST")
                && draft.contains("@all")
                && draft.contains("$tournament"),
            "The rejected request was lost: {draft}"
        );
        repair_choose(&mut p, &draft, "Edit request");
        p.until("Request:");
        p.send("@member0 $survey RETAINED_PRESTART_REQUEST Why test software?\n");
        let completed = repair_result_menu(&mut p);
        assert!(!completed.contains("Recovery"), "{completed}");
        assert_mode_outcome(root.path(), "survey");
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
    let traffic = server.chat_log();
    assert!(!traffic.is_empty(), "The edited free request did not run");
    assert!(
        traffic.iter().all(|(model, status)| matches!(
            model.as_str(),
            "fixture/member0" | "fixture/judge"
        ) && *status == 200),
        "The refused paid roster reached the provider: {traffic:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_judge_repair_names_its_limitation_and_a_real_resume_route() {
    let server = Arc::new(
        offline::OfflineServer::start("plain-prd-failed", 0, 0)
            .await
            .unwrap(),
    );
    let fixture = server.clone();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("bass_ackwards_prd\n");
        p.until("Task:");
        p.send("Build a small reliable service.\n");
        p.until("Participants:");
        p.send("\n");
        let failed = repair_result_menu(&mut p);
        assert!(failed.contains("Change the judge"), "{failed}");
        let before = squad_cli::sessions::list(&root.path().join("data")).unwrap();
        let members_before = repair_model_roster(&before[0].store_path);
        assert_eq!(
            members_before
                .iter()
                .filter(|(_, role, _)| role == "member")
                .count(),
            6
        );
        let requests = fixture.chat_bodies().len();
        repair_choose(&mut p, &failed, "Change the judge");
        let route = p.until("Choice:");
        assert!(
            route.contains("Plain mode cannot change only the judge")
                && route.contains("squad -r")
                && route.contains(&before[0].id),
            "No concrete judge-repair route: {route}"
        );
        assert!(
            route.contains("keep the room members") && route.contains("recommended"),
            "{route}"
        );
        p.send("\n");
        let returned = p.until("Choice:");
        assert!(
            returned.contains("Next step") && returned.contains("Change the judge"),
            "{returned}"
        );
        assert_eq!(
            fixture.chat_bodies().len(),
            requests,
            "Judge handoff started provider work"
        );
        p.send("quit\n");
        p.finish(0);
        let after = squad_cli::sessions::list(&root.path().join("data")).unwrap();
        assert_eq!(after[0].id, before[0].id);
        assert_eq!(after[0].store_path, before[0].store_path);
        assert_eq!(
            repair_model_roster(&after[0].store_path),
            members_before,
            "The unsupported judge action changed the active roster or judge"
        );
    })
    .await
    .unwrap();
}

// A judge-only failure is deliberately not a failed PRD: the healthy member
// trees and checks are still useful, saved, and explicitly disclosed as unjudged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_failed_prd_judge_keeps_healthy_trees_without_a_false_repair_offer() {
    let server = offline::OfflineServer::start("plain-prd-judge-failed", 0, 0)
        .await
        .unwrap();
    let base = server.base_url.clone();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        let mut p = Plain::start(root.path(), &base, false, "200");
        p.until("Choice:");
        p.send("\n");
        p.until("Choice:");
        p.send("bass_ackwards_prd\n");
        p.until("Task:");
        p.send("Build a small reliable service.\n");
        p.until("Participants:");
        p.send("\n");
        let result = repair_result_menu(&mut p);
        assert!(
            result.contains("PRD saved:"),
            "Healthy PRD trees were discarded: {result}"
        );
        assert!(
            result.contains("judge could not complete a reply")
                && result.contains("that reply did not contribute to the result"),
            "The missing judge was not disclosed: {result}"
        );
        assert!(
            !result.contains("Change the judge"),
            "An unjudged, useful PRD was misreported as a terminal failure: {result}"
        );
        let document = saved_documents(root.path());
        for expected in [
            "Status page",
            "Deploy the public status page",
            "HTTP",
            "restart",
        ] {
            assert!(
                document.to_lowercase().contains(&expected.to_lowercase()),
                "Healthy PRD lacks {expected:?}: {document}"
            );
        }
        p.send("quit\n");
        p.finish(0);
    })
    .await
    .unwrap();
    let log = server.chat_log();
    assert!(
        log.iter()
            .any(|(model, status)| model == "fixture/judge" && *status == 400)
    );
    for index in 0..6 {
        assert!(log.iter().any(|(model, status)| model == &format!("fixture/member{index}") && *status == 200), "Member {index}'s healthy tree did not run: {log:?}");
    }
}
