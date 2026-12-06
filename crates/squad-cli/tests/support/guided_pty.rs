use super::*;
pub(super) fn environment(url: &str) -> Vec<(&str, &str)> {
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
pub(super) fn capture(pty: &Pty, name: &str) {
    if let Ok(path) = std::env::var("SQUAD_M3_CAPTURE_DIR") {
        let path = std::path::PathBuf::from(path);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join(format!("{name}.txt")), pty.contents()).unwrap();
        std::fs::write(path.join(format!("{name}.ansi")), pty.raw()).unwrap();
    }
}
// Accept only the explicit, affordable whole-path review. Keep all ordinary
// wait predicates intact: a native confirmation or a failure is never approved
// merely because the driver is waiting for a result.
pub(super) fn assert_paid_whole_path_review(screen: &str) {
    assert!(whole_path_review_ready(screen), "{screen}");
    assert!(screen.contains("3/t/T Run the paid tournament"), "{screen}");
    assert!(
        screen.contains("> 4/q Cancel · keep the brief (recommended)"),
        "{screen}"
    );
}

pub(super) fn whole_path_review_ready(screen: &str) -> bool {
    screen.contains("Whole guided path · before paid work")
        && screen.contains("4/q Cancel · keep the brief")
        && screen.contains("Enter Back")
        // The 80x24 compact layout words the same bounds as "Upper limits".
        && (screen.contains("Planned full-attempt bounds:")
            || screen.contains("Upper limits, not charges"))
        && !screen.contains("Preflight")
}

fn free_field_review_ready(screen: &str) -> bool {
    screen.contains("Preflight")
        && screen.contains("Full ceiling $0.000000")
        && screen.contains("Free (provider request limits apply)")
        && screen.contains("Enter/Y: Run (recommended)")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn enter_only_chaos_chain_is_the_v090_release_bar() {
    if pty_deadline::run_test("guided_pty::enter_only_chaos_chain_is_the_v090_release_bar") {
        return;
    }
    run_enter_only_chaos_chain(false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn native_paid_preflight_control_enter_never_starts_work() {
    if pty_deadline::run_test("guided_pty::native_paid_preflight_control_enter_never_starts_work") {
        return;
    }
    let server = guided_offline::OfflineServer::start("happy", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut env = environment(&server.base_url);
    env.iter_mut()
        .find(|(key, _)| *key == "SQUAD_DEBATE_CONFIRM_USD")
        .unwrap()
        .1 = "0.000001";
    let mut pty = Pty::spawn_sized(root.path(), None, &env, 80, 24);
    pty.wait_for("start", |s| s.contains("What are you here to do?"));
    pty.send(b"\x07");
    pty.wait_for("expert start", |s| s.contains("[p]lan"));
    pty.send(b"$tournament @all Design an offline guard test\r");
    let native_review =
        |s: &str| s.contains("Preflight") && s.contains("Enter: Back") && s.contains("Y Run");
    pty.wait_for("complete native paid preflight", native_review);
    let db = rusqlite::Connection::open(super::session_dir(root.path()).join("squad.db")).unwrap();
    assert!(
        db.query_row(
            "SELECT EXISTS(SELECT 1 FROM events WHERE kind='tournament.preflight')",
            [],
            |row| row.get::<_, bool>(0)
        )
        .unwrap(),
        "the test must reach a genuine native tournament preflight"
    );
    let receipts: i64 = db
        .query_row("SELECT COUNT(*) FROM receipts", [], |row| row.get(0))
        .unwrap();
    let attempts: i64 = db
        .query_row("SELECT COUNT(*) FROM attempts", [], |row| row.get(0))
        .unwrap();
    pty.send(b"\x1b[13;5u"); // CSI-u Ctrl+Enter, not plain carriage return.
    pty.send(b"\x1bOP");
    pty.wait_for("help after Ctrl+Enter", |s| {
        s.contains("Help") && s.contains("Tab index")
    });
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM receipts", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        receipts
    );
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM attempts", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        attempts
    );
    assert_eq!(
        attempts, 0,
        "an unapproved native preflight must not start provider work"
    );
    pty.send(b"\x1b");
    pty.wait_for("same native preflight after help", native_review);
    pty.send(b"n");
    pty.wait_for("native preview cancelled", |s| !s.contains("Preflight"));
    pty.send(b"\x03");
    pty.wait_for("restored draft discard confirmation", |s| {
        s.contains("Discard unsaved draft?") && s.contains("Discard and quit")
    });
    pty.send(b"y");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}

async fn run_enter_only_chaos_chain(paid_small_context: bool) {
    let scenario = if paid_small_context {
        "chaos-chain-paid"
    } else {
        "chaos-chain"
    };
    let server = guided_offline::OfflineServer::start(scenario, 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut env = environment(&server.base_url);
    // The deterministic chaos contract rotates across four concrete members.
    env.push(("SQUAD_MODEL_MEMBER3", "fixture/member3"));
    env.iter_mut()
        .find(|(key, _)| *key == "SQUAD_DAILY_MAX_USD")
        .unwrap()
        .1 = if paid_small_context { "200" } else { "0" };
    let mut pty = Pty::spawn_sized(root.path(), None, &env, 80, 24);
    pty.wait_for("start", |s| s.contains("What are you here to do?"));
    pty.send(b"\r");
    pty.wait_for("build", |s| s.contains("Compete to choose the best plan"));
    pty.send(b"\r");
    pty.wait_for("question", |s| s.contains("Type below"));
    pty.send(b"NO_CONSENSUS Design a bounded offline marketplace\r");
    pty.wait_for("participants", |s| s.contains("Who takes part"));
    pty.send(b"\r");
    if paid_small_context {
        pty.wait_for("computed tournament context recovery", |s| {
            s.contains("Shorter plans for all 4 entrants")
                && s.contains("Currently selected:")
                && s.contains("forecast $")
        });
        capture(&pty, "chaos-paid-tournament-context-recovery");
        pty.send(b"\r");
        pty.wait_for(
            "whole paid chain forecast before tournament spend",
            whole_path_review_ready,
        );
        assert_paid_whole_path_review(&pty.contents());
        capture(&pty, "chaos-paid-whole-chain-forecast");
        pty.send(b"t");
    } else {
        pty.wait_for("free tournament field review", free_field_review_ready);
        pty.send(b"\r");
    }
    for (stage, saved) in [
        ("tournament", "Congratulations!"),
        ("attack", "-blown-up.md"),
        ("patch", "Champion patched the plan"),
        ("nancy", "-nancy.md"),
        ("prd", "PRD saved:"),
    ] {
        pty.wait_for(stage, |s| {
            s.contains(saved)
                && (s.contains("Saved to") || s.contains("PRD saved:"))
                && s.contains("Now what?")
        });
        capture(&pty, &format!("{scenario}-{stage}"));
        if stage != "prd" {
            pty.send(b"\r");
            pty.wait_for("quoted next step or computed context recovery", |s| {
                s.contains("Run this step")
                    || (paid_small_context
                        && stage == "nancy"
                        && s.contains("Use an extractive summary")
                        && s.contains("selected"))
            });
            if pty.contents().contains("Run this step") {
                pty.send(b"\r");
            }
            if paid_small_context && stage == "nancy" {
                pty.wait_for("computed PRD context recovery", |s| {
                    s.contains("Use an extractive summary") && s.contains("selected")
                });
                capture(&pty, "chaos-paid-context-recovery");
                pty.send(b"\r");
                // The selected recovery already carries an authoritative quote
                // and submits directly; no second estimate screen is required.
                pty.wait_for("summary PRD admission", |s| {
                    s.contains("Build spec")
                        || s.contains("PRD saved:")
                        || s.contains("BASS_ACKWARDS_PRD")
                });
                if pty.contents().contains("Build spec · Failed") {
                    let db = rusqlite::Connection::open(
                        super::session_dir(root.path()).join("squad.db"),
                    )
                    .unwrap();
                    let mut q = db.prepare("SELECT kind,target,status,error_json FROM work WHERE kind LIKE 'bass_ackwards_prd.%'").unwrap();
                    let rows = q
                        .query_map([], |r| {
                            Ok((
                                r.get::<_, String>(0)?,
                                r.get::<_, String>(1)?,
                                r.get::<_, String>(2)?,
                                r.get::<_, Option<String>>(3)?,
                            ))
                        })
                        .unwrap()
                        .collect::<Result<Vec<_>, _>>()
                        .unwrap();
                    panic!("paid PRD must recover its failed members: {rows:?}");
                }
            }
        }
    }
    let session = super::session_dir(root.path());
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(session.join("plan-chains.json")).unwrap()).unwrap();
    let path = manifest["result"]["saved"]["path"].as_str().unwrap();
    assert!(
        path.ends_with("-prd.md") && !path.contains("partial-prd"),
        "{path}"
    );
    let prd = std::fs::read_to_string(path).unwrap();
    assert!(prd.contains("## Requirements"));
    assert!(prd.contains("not agreed by the squad"));
    let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
    for kind in [
        "judge.tournament",
        "reply",
        "negative_nancy.revision",
        "bass_ackwards_prd.tree",
    ] {
        let replaced:i64=db.query_row("SELECT COUNT(*) FROM work WHERE kind=? AND status='failed' AND json_extract(scheduling_meta,'$.replacedBy') IS NOT NULL",[kind],|r|r.get(0)).unwrap();
        assert!(replaced > 0, "chaos must actually replace {kind}");
    }
    let attack_failures:i64=db.query_row("SELECT COUNT(*) FROM work WHERE kind='blow_it_up.attack' AND target='member2' AND status='failed'",[],|r|r.get(0)).unwrap();
    assert_eq!(
        attack_failures, 1,
        "the attack must actually exhaust the injected bad-format member"
    );
    if paid_small_context {
        let contexts: i64 = db.query_row(
            "SELECT COUNT(*) FROM catalog WHERE slug LIKE 'fixture/%' AND context_length=128000",
            [], |r| r.get(0),
        ).unwrap();
        assert!(
            contexts >= 4,
            "paid run must retain its small-context catalog"
        );
        let paid_models: i64 = db.query_row(
            "SELECT COUNT(*) FROM catalog WHERE slug LIKE 'fixture/%' AND CAST(json_extract(pricing_json,'$.prompt') AS REAL)>0",
            [], |r| r.get(0),
        ).unwrap();
        assert!(paid_models >= 4, "fixture must actually use priced models");
        let spent: i64 = db
            .query_row("SELECT SUM(spent_micros) FROM spend_daily", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert!(spent > 0, "paid accounting must record fixture spend");
        let requests = server.chat_bodies();
        assert!(
            requests.iter().any(|request| {
                let text = request["messages"].to_string();
                text.contains("isolated backward PRD")
                    && text.contains("extractive summary")
                    && text.contains("Finding ledger")
            }),
            "PRD requests must carry the explicitly selected summary"
        );
        assert!(
            prd.contains("partial coverage"),
            "summary coverage must remain visible"
        );
    }
    let contests: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM contests WHERE kind='bass_ackwards_prd'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        contests, 1,
        "first PRD attempt must recover before its barrier gives up"
    );
    assert!(server.chat_log().iter().any(|(_, status)| *status == 429));
    assert!(server.chat_log().iter().any(|(_, status)| *status == 400));
    pty.send(b"\r");
    pty.wait_for("PRD reader", |s| {
        s.contains("Enter/q: room")
            && s.contains("Home/End")
            && s.contains("F1")
            && !s.contains("Now what?")
    });
    capture(&pty, &format!("{scenario}-reader"));
    pty.send(b"\r");
    pty.wait_for("room or guidance preference", |s| {
        s.contains("Switch to expert mode?") || s.contains("What are you here to do?")
    });
    if pty.contents().contains("Switch to expert mode?") {
        pty.send(b"\r");
        pty.wait_for("back to start", |s| s.contains("What are you here to do?"));
    }
    capture(&pty, &format!("{scenario}-left"));
    assert!(
        work_statuses(root.path())
            .iter()
            .all(|(_, status)| { matches!(status.as_str(), "completed" | "failed" | "cancelled") }),
        "every injected failure and replacement must settle"
    );
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}
