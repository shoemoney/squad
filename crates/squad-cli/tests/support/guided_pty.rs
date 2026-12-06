use super::*;
fn saved_result_screen(screen: &str, _expert: bool) -> bool {
    (screen.contains("Saved to") || screen.contains("PRD saved:"))
        && screen.contains("[q]")
        && screen.contains("More actions")
}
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

#[test]
fn whole_path_review_waits_for_choices_across_split_terminal_draws() {
    // Two real 80x24 trunk frames: native Preflight followed by the guided
    // review. Replay transport splits deterministically on every platform.
    let captured_review_ready = |screen: &str| {
        screen.contains("Whole guided path · before paid work")
            && screen.contains("4/q Cancel · keep the brief")
            && screen.contains("Enter Use selected")
            && !screen.contains("Preflight")
    };
    let bytes = include_bytes!("../fixtures/whole-path-review-draw.ansi");
    for chunk_size in [1, 64, 4096, 8192] {
        let mut parser = vt100::Parser::new(
            std::num::NonZeroU16::new(24).unwrap(),
            std::num::NonZeroU16::new(80).unwrap(),
            0,
        );
        let mut saw_overlap = false;
        for chunk in bytes.chunks(chunk_size) {
            parser.process(chunk);
            let screen = parser.screen().contents();
            if screen.contains("Whole guided path · before paid work")
                && screen.contains("Preflight")
                && screen.contains("2/c Choose cheaper paid models; keep the brief")
                && !screen.contains("3/t Continue to the paid tournament")
            {
                saw_overlap = true;
                if let Ok(dir) = std::env::var("SQUAD_M3_CAPTURE_DIR") {
                    std::fs::create_dir_all(&dir).unwrap();
                    std::fs::write(
                        std::path::Path::new(&dir).join("review-partial.txt"),
                        &screen,
                    )
                    .unwrap();
                }
                assert!(
                    !captured_review_ready(&screen),
                    "a partial draw is not ready: {screen}"
                );
            }
            if captured_review_ready(&screen) {
                assert!(screen.contains("> 3/t Continue to the paid tournament"));
                assert!(screen.contains("Planned full-attempt bounds:"));
            }
        }
        if chunk_size == 1 {
            assert!(
                saw_overlap,
                "the captured diff must reproduce the CI overlap"
            );
        }
        let settled = parser.screen().contents();
        assert!(captured_review_ready(&settled));
        assert!(settled.contains("> 3/t Continue to the paid tournament"));
        assert!(settled.contains("Planned full-attempt bounds:"));
        assert!(!settled.contains("Preflight"));
        if let Ok(dir) = std::env::var("SQUAD_M3_CAPTURE_DIR") {
            std::fs::write(
                std::path::Path::new(&dir).join("review-settled.txt"),
                settled,
            )
            .unwrap();
        }
    }
}

fn free_field_review_ready(screen: &str) -> bool {
    screen.contains("Preflight")
        && screen.contains("Full ceiling $0.000000")
        && screen.contains("Free (provider request limits apply)")
        && screen.contains("Enter/Y: Run (recommended)")
}

fn approve_native_paid_tournament(pty: &Pty, sent: &std::cell::Cell<bool>, screen: &str) -> bool {
    if !screen.contains("Preflight")
        || !screen.contains("This Tournament requires explicit approval.")
        || !screen.contains("[Enter: Back (recommended)] · Y Run")
    {
        return false;
    }
    let ceiling = screen
        .split_once("Full ceiling $")
        .and_then(|(_, rest)| rest.split_whitespace().next())
        .and_then(|amount| amount.parse::<f64>().ok())
        .expect("the exact native Tournament ceiling must be visible before approval");
    assert!(ceiling > 0.0 && ceiling <= 100.0, "{screen}");
    assert!(screen.contains("session remaining $200.00"), "{screen}");
    if !sent.replace(true) {
        pty.send(b"y");
    }
    true
}

fn wait_for_after_whole_path_review(
    pty: &Pty,
    what: &str,
    first_stage: bool,
    ready: impl Fn(&str) -> bool,
) {
    let approved = std::cell::Cell::new(false);
    let left_review = std::cell::Cell::new(false);
    let accepted_free_preview = std::cell::Cell::new(false);
    pty.wait_for(what, |screen| {
        if screen.contains("Whole guided path · before paid work") {
            if !whole_path_review_ready(screen) {
                return false;
            }
            capture(pty, "whole-path-review-ready");
            assert!(
                first_stage,
                "whole-path review repeated at a later stage: {what}"
            );
            assert_paid_whole_path_review(screen);
            assert!(
                !left_review.get(),
                "whole-path review repeated after approval"
            );
            if !approved.replace(true) {
                pty.send(b"t");
            }
            return false;
        }
        if approved.get() {
            left_review.set(true);
        }
        if first_stage && free_field_review_ready(screen) {
            if !accepted_free_preview.replace(true) {
                pty.send(b"\r");
            }
            return false;
        }
        ready(screen)
    });
}

fn normal_idle_room(screen: &str) -> bool {
    !screen.contains("Run this step")
        && !screen.contains("Now what?")
        && (screen.contains("What are you here to do?")
            || (screen.contains("Input · To squad") && screen.contains("@all your question")))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn guided_pty_each_door_starts_a_real_offline_contest() {
    if pty_deadline::run_test("guided_pty::guided_pty_each_door_starts_a_real_offline_contest") {
        return;
    }
    for (door, mode, input) in [
        (b"p".as_slice(), "Tournament", "Propose a service"),
        (
            b"b".as_slice(),
            "Blow it up",
            "All requests are accepted without authentication.",
        ),
    ] {
        let server = guided_offline::OfflineServer::start("happy", 0, 3000)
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
        wait_for_after_whole_path_review(&pty, "contest admitted", true, |_| {
            !work_statuses(root.path()).is_empty() && !server.chat_log().is_empty()
        });
        assert!(!server.chat_log().is_empty());
        pty.send(b"\x03");
        pty.wait_for("cancelled result and recovery menu", |s| {
            s.contains("Stopped")
                && s.contains("Now what?")
                && s.contains("Retry")
                && !s.contains("Saving result")
        });
        assert!(
            pty.child.try_wait().unwrap().is_none(),
            "interrupt keeps room open"
        );
        capture(&pty, &format!("cancelled-{mode}"));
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
    pty.wait_for("unsaved draft confirmation", |s| {
        s.contains("Discard unsaved draft?")
    });
    capture(&pty, "unsaved-draft-confirmation");
    pty.send(b"y");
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn guided_and_expert_pty_chain_from_start_to_result_and_back() {
    if pty_deadline::run_test(
        "guided_pty::guided_and_expert_pty_chain_from_start_to_result_and_back",
    ) {
        return;
    }
    for expert in [false, true] {
        let server = guided_offline::OfflineServer::start("happy", 0, 0)
            .await
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn_sized(root.path(), None, &environment(&server.base_url), 80, 24);
        pty.wait_for("start menu", |s| s.contains("What are you here to do?"));
        if expert {
            pty.send(b"\x07");
            pty.wait_for("expert start line", |s| s.contains("[p]lan"));
            capture(&pty, "integration-expert-start");
        } else {
            capture(&pty, "integration-guided-start");
        }
        pty.send(b"p");
        pty.wait_for("Build door", |s| {
            s.contains("Compete to choose the best plan")
        });
        capture(&pty, "integration-build-door");
        pty.send(b"\r");
        pty.wait_for("plan question", |s| s.contains("Type below"));
        pty.send(b"Design a useful offline marketplace\r");
        pty.wait_for("participants", |s| s.contains("Who takes part"));
        pty.send(b"\r");
        let approved_native = std::cell::Cell::new(false);
        wait_for_after_whole_path_review(&pty, "saved tournament decision", true, |s| {
            if expert && approve_native_paid_tournament(&pty, &approved_native, s) {
                return false;
            }
            if expert {
                s.contains("Congratulations!")
                    && s.contains("[b]")
                    && saved_result_screen(s, expert)
            } else {
                s.contains("Now what?") && s.contains("Saved to") && s.contains("champion")
            }
        });
        capture(
            &pty,
            if expert {
                "integration-expert-result"
            } else {
                "integration-guided-result"
            },
        );
        if expert {
            let contents = pty.contents();
            assert!(contents.contains("More actions") && contents.contains("Tab more"));
            assert_eq!(
                ['b', 'n', 'p', 'g', 'f', 'r', 'a', 'w', 'v', 'q']
                    .iter()
                    .filter(|key| contents.contains(&format!("[{key}]")))
                    .count(),
                4
            );
            pty.send(b"\t");
            pty.wait_for("full expert action list", |s| {
                s.contains("Blow it up")
                    && s.contains("Patch the holes")
                    && s.contains("Write the PRD")
                    && s.contains("Back to the room")
            });
            let contents = pty.contents();
            for key in ['b', 'n', 'p', 'g', 'f', 'r', 'a', 'w', 'v', 'q'] {
                assert!(contents.contains(&format!("[{key}]")), "{contents}");
            }
            pty.send(b"\t");
            pty.wait_for("folded expert actions", |s| {
                s.contains("[b]") && s.contains("[q]") && s.contains("More actions")
            });
        }
        pty.send(b"b");
        pty.wait_for("follow-up estimate", |s| {
            s.contains("Run this step") && s.contains("Likely $")
        });
        pty.send(b"y");
        pty.wait_for("saved attack decision", |s| {
            if expert {
                s.to_lowercase().contains("blow it up")
                    && s.contains("[p]")
                    && saved_result_screen(s, expert)
            } else {
                s.contains("Now what?") && s.contains("-blown-up.md")
            }
        });
        capture(
            &pty,
            if expert {
                "integration-expert-attack"
            } else {
                "integration-guided-attack"
            },
        );
        pty.send(b"n");
        pty.wait_for("Nancy admitted or estimated", |s| {
            (s.contains("Run this step") && s.contains("Likely $"))
                || s.lines().any(|line| {
                    line.to_lowercase()
                        .starts_with("negative nancy revised and tested")
                })
        });
        if pty.contents().contains("Run this step") {
            pty.send(b"y");
        }
        pty.wait_for("saved Nancy decision", |s| {
            if expert {
                s.to_lowercase().contains("negative nancy")
                    && s.contains("[w]")
                    && saved_result_screen(s, expert)
            } else {
                s.contains("Now what?") && s.contains("-nancy.md")
            }
        });
        if expert {
            pty.send(b"\t");
            pty.wait_for("expanded Nancy actions", |s| {
                s.contains("[p]") && s.contains("[w]")
            });
        }
        capture(
            &pty,
            if expert {
                "integration-expert-nancy"
            } else {
                "integration-guided-nancy"
            },
        );
        pty.send(b"p");
        pty.wait_for("patch admitted or estimated", |s| {
            s.contains("Run this step") || s.contains("Champion patched the plan")
        });
        if pty.contents().contains("Run this step") {
            pty.send(b"y");
        }
        pty.wait_for("saved patch recommends PRD", |s| {
            s.contains("Champion patched the plan")
                && s.contains("[w]")
                && saved_result_screen(s, expert)
        });
        capture(
            &pty,
            if expert {
                "integration-expert-patch"
            } else {
                "integration-guided-patch"
            },
        );
        pty.send(b"w");
        pty.wait_for("PRD source and estimate", |s| {
            s.contains("Using:") && s.contains("Run this step") && s.contains("Likely $")
        });
        assert!(pty.contents().contains("patched plan"));
        pty.send(b"y");
        pty.wait_for("saved PRD decision", |s| {
            s.contains("PRD saved:") && s.contains("-prd.md") && s.contains("[v]")
        });
        capture(
            &pty,
            if expert {
                "integration-expert-prd"
            } else {
                "integration-guided-prd"
            },
        );
        pty.send(b"\t");
        pty.wait_for("expanded PRD actions", |s| {
            s.contains("[w]") && s.contains("Revise the PRD")
        });
        if !expert {
            assert!(pty.contents().contains("Revise the PRD"));
        }
        pty.send(b"q");
        if !expert {
            pty.wait_for("expert offer after third successful contest", |s| {
                s.contains("Switch to expert mode?")
            });
            pty.send(b"n");
        }
        pty.wait_for("return destination", |s| {
            if expert {
                ready_screen(s)
                    && !s.contains("Now what?")
                    && !s.contains("What are you here to do?")
            } else {
                s.contains("What are you here to do?")
            }
        });
        pty.send(b"\x03");
        assert_eq!(pty.wait_exit().exit_code(), 0);
        assert_restored(&pty);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn guided_and_expert_pty_short_prd_path_survives_quit_and_resume() {
    if pty_deadline::run_test(
        "guided_pty::guided_and_expert_pty_short_prd_path_survives_quit_and_resume",
    ) {
        return;
    }
    for expert in [false, true] {
        let scenario = if expert { "happy" } else { "tournament-length" };
        let server = guided_offline::OfflineServer::start(scenario, 0, 0)
            .await
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn_sized(root.path(), None, &environment(&server.base_url), 80, 24);
        pty.wait_for("start", |s| s.contains("What are you here to do?"));
        if expert {
            pty.send(b"\x07");
            pty.wait_for("expert start", |s| s.contains("[p]lan"));
        }
        pty.send(b"p");
        pty.wait_for("build", |s| s.contains("Compete to choose the best plan"));
        pty.send(b"\r");
        pty.wait_for("question", |s| s.contains("Type below"));
        pty.send(b"Design a bounded offline marketplace\r");
        pty.wait_for("participants", |s| s.contains("Who takes part"));
        pty.send(b"\r");
        // The first menu frame can precede the asynchronous save. Expert mode
        // omits the acknowledgement, so use the persisted result in both forms.
        let manifest = super::session_dir(root.path()).join("plan-chains.json");
        let approved_native = std::cell::Cell::new(false);
        wait_for_after_whole_path_review(&pty, "saved tournament has PRD option", true, |s| {
            if expert && approve_native_paid_tournament(&pty, &approved_native, s) {
                return false;
            }
            let saved = std::fs::read(&manifest)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
                .is_some_and(|m| {
                    m["result"]["saved"]["path"].as_str().is_some_and(|path| {
                        std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() > 0)
                    })
                });
            s.contains("Congratulations!") && saved && saved_result_screen(s, expert)
        });
        if !expert {
            assert!(
                work_statuses(root.path())
                    .iter()
                    .any(|(target, status)| { target == "member0" && status == "failed" })
            );
        }
        pty.send(b"\t");
        pty.wait_for("expanded tournament PRD action", |s| {
            s.contains("[w]") && s.contains("Write the PRD")
        });
        pty.send(b"w");
        pty.wait_for("PRD confirmation", |s| {
            s.contains("Using:") && s.contains("Run this step") && s.contains("Likely $")
        });
        pty.send(b"y");
        pty.wait_for("short path PRD saved", |s| {
            s.contains("PRD saved:") && s.contains("-prd.md") && s.contains("[v]")
        });
        capture(
            &pty,
            if expert {
                "short-expert-prd"
            } else {
                "short-guided-prd"
            },
        );
        pty.send(b"\x03");
        assert_eq!(pty.wait_exit().exit_code(), 0);
        assert_restored(&pty);
        let mut resumed =
            Pty::spawn_sized(root.path(), None, &environment(&server.base_url), 80, 24);
        resumed.wait_for("resumed PRD chain decision", |s| {
            s.contains("PRD saved:") && s.contains("-prd.md") && s.contains("[v]")
        });
        resumed.send(b"\t");
        resumed.wait_for("expanded resumed PRD actions", |s| {
            s.contains("[w]") && s.contains("Revise the PRD")
        });
        if !expert {
            assert!(resumed.contents().contains("[PRD]"));
            assert!(
                resumed.contents().contains("milestone"),
                "{}",
                resumed.contents()
            );
            assert!(!resumed.contents().contains("0 findings remain"));
            assert!(resumed.contents().contains("Revise the PRD"));
        }
        resumed.send(b"q");
        resumed.wait_for("leave returned", |s| {
            if expert {
                !s.contains("[w]")
            } else {
                s.contains("What are you here to do?")
                    || (s.contains("[p]lan") && s.contains("[b]reak") && s.contains("[c]hat"))
            }
        });
        resumed.send(b"\x03");
        assert_eq!(resumed.wait_exit().exit_code(), 0);
        assert_restored(&resumed);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn enter_only_guided_chain_saves_prd_reads_and_leaves() {
    if pty_deadline::run_test("guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves") {
        return;
    }
    let server = guided_offline::OfflineServer::start("happy", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn_sized(root.path(), None, &environment(&server.base_url), 80, 24);
    pty.wait_for("start", |s| s.contains("What are you here to do?"));
    capture(&pty, "enter-01-start");
    pty.send(b"\r");
    pty.wait_for("build", |s| s.contains("Compete to choose the best plan"));
    pty.send(b"\r");
    pty.wait_for("question", |s| s.contains("Type below"));
    // Material is the only text input; all decisions use Enter alone.
    pty.send(b"Design a bounded offline marketplace\r");
    pty.wait_for("participants", |s| s.contains("Who takes part"));
    pty.send(b"\r");
    for (name, saved) in [
        ("enter-02-tournament", "Congratulations!"),
        ("enter-03-attack", "-blown-up.md"),
        ("enter-04-patch", "Champion patched the plan"),
        ("enter-05-nancy", "-nancy.md"),
        ("enter-06-prd", "PRD saved:"),
    ] {
        wait_for_after_whole_path_review(&pty, name, name == "enter-02-tournament", |s| {
            s.contains(saved)
                && (s.contains("Saved to") || s.contains("PRD saved:"))
                && s.contains("Now what?")
        });
        capture(&pty, name);
        if name == "enter-06-prd" {
            let manifest = super::session_dir(root.path()).join("plan-chains.json");
            let chain: serde_json::Value =
                serde_json::from_slice(&std::fs::read(manifest).unwrap()).unwrap();
            let path = chain["result"]["saved"]["path"].as_str().unwrap();
            assert!(path.ends_with("-prd.md"), "{path}");
            let filename = std::path::Path::new(path)
                .file_name()
                .unwrap()
                .to_str()
                .unwrap();
            assert!(
                !filename.contains("rematch") && !filename.contains("partial"),
                "{filename}"
            );
            let document = std::fs::read_to_string(path).unwrap();
            assert!(
                document.starts_with("# "),
                "saved PRD must be readable Markdown: {document}"
            );
            assert!(document.contains("## Requirements"), "{document}");
        }
        pty.send(b"\r");
        if name != "enter-06-prd" {
            pty.wait_for("quoted next step", |s| s.contains("Run this step"));
            capture(&pty, &format!("{name}-next"));
            pty.send(b"\r");
        }
    }
    pty.wait_for("PRD reader", |s| {
        s.contains("Enter/q: room")
            && s.contains("Home/End")
            && s.contains("F1")
            && !s.contains("Now what?")
    });
    capture(&pty, "enter-07-reader");
    pty.send(b"\r");
    pty.wait_for("room or guidance preference", |s| {
        s.contains("Switch to expert mode?") || s.contains("What are you here to do?")
    });
    if pty.contents().contains("Switch to expert mode?") {
        pty.send(b"\r");
        pty.wait_for("back to start", |s| s.contains("What are you here to do?"));
    }
    capture(&pty, "enter-08-left");
    assert!(
        work_statuses(root.path())
            .iter()
            .all(|(_, s)| s == "completed")
    );
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn enter_only_chaos_chain_is_the_v090_release_bar() {
    if pty_deadline::run_test("guided_pty::enter_only_chaos_chain_is_the_v090_release_bar") {
        return;
    }
    run_enter_only_chaos_chain(false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn enter_only_paid_small_context_chaos_chain_saves_prd() {
    if pty_deadline::run_test("guided_pty::enter_only_paid_small_context_chaos_chain_saves_prd") {
        return;
    }
    run_enter_only_chaos_chain(true).await;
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop() {
    if pty_deadline::run_test(
        "guided_pty::resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop",
    ) {
        return;
    }
    run_resumed_paid_prd_budget_model_repair(b"y").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn resumed_paid_prd_budget_shift_y_approves_once_without_recovery_loop() {
    if pty_deadline::run_test(
        "guided_pty::resumed_paid_prd_budget_shift_y_approves_once_without_recovery_loop",
    ) {
        return;
    }
    run_resumed_paid_prd_budget_model_repair(b"Y").await;
}

async fn run_resumed_paid_prd_budget_model_repair(approval_key: &[u8]) {
    use squad_protocol::*;
    let root = tempfile::tempdir().unwrap();
    let chain = guided_offline::OfflineServer::start("happy", 0, 0)
        .await
        .unwrap();
    let mut chain_env = environment(&chain.base_url);
    chain_env.push(("SQUAD_MODEL_MEMBER3", "fixture/member3"));
    let mut pty = Pty::spawn_sized(root.path(), None, &chain_env, 80, 24);
    pty.wait_for("start", |s| s.contains("What are you here to do?"));
    pty.send(b"\r");
    pty.wait_for("build", |s| s.contains("Compete to choose the best plan"));
    pty.send(b"\r");
    pty.wait_for("question", |s| s.contains("Type below"));
    pty.send(b"Design a synthetic recovery test service\r");
    pty.wait_for("participants", |s| s.contains("Who takes part"));
    pty.send(b"\r");
    for saved in [
        "Congratulations!",
        "-blown-up.md",
        "Champion patched the plan",
        "-nancy.md",
    ] {
        wait_for_after_whole_path_review(
            &pty,
            "ordinary paid chain result",
            saved == "Congratulations!",
            |s| s.contains(saved) && s.contains("Saved to") && s.contains("Now what?"),
        );
        if saved != "-nancy.md" {
            pty.send(b"\r");
            pty.wait_for("next paid chain quote", |s| s.contains("Run this step"));
            pty.send(b"\r");
        }
    }
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
    let session = super::session_dir(root.path());
    let admission = guided_offline::OfflineServer::start_sized("run12-paid-admission", 0, 0, 8)
        .await
        .unwrap();
    let options = config::LoadOptions {
        env_file: None,
        data_dir: Some(session.clone()),
        working_dir: root.path().into(),
        config_dir: None,
        default_data_dir: session.clone(),
    };
    let mut config = SquadConfig::load_with_env(
        &options,
        &std::collections::BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
            ("SQUAD_ROUNDS".into(), "1".into()),
        ]),
    )
    .unwrap();
    config.agents = (0..4)
        .map(|i| config::AgentConfig {
            nick: format!("member{i}").parse().unwrap(),
            model: format!("fixture/member{i}"),
            persona: String::new(),
            reasoning_effort: None,
        })
        .collect();
    config.judge.model = "fixture/judge".into();
    // Capped admission now correctly fits the cheapest three-member summary
    // at the historical $4.12 balance (observed likely $3.60). Use $1 here so
    // the Enter-only regression still exercises genuine model recovery.
    config.budget.daily_max_usd = 1.0;
    config.budget.debate_confirm_usd = 200.;
    let room = squad_core::room::RoomHandle::open_with_client(
        config.clone(),
        "main",
        OpenMode::Interactive,
        squad_agents::openrouter::OpenRouterClient::new(&admission.base_url, "fixture-key")
            .unwrap(),
    )
    .await
    .unwrap();
    // Synthetic source matching Run 12's full-goal byte length. No private plan
    // is embedded. A native setup refusal intentionally has no UserMessage.
    let mut words: Vec<_> = (0..7_441).map(|i| format!("task{i:04}")).collect();
    let base_len = "Synthetic recovery goal.\n".len()
        + words.iter().map(String::len).sum::<usize>()
        + words.len()
        - 1;
    let padding = 78_529 - base_len;
    let count = words.len();
    for (i, word) in words.iter_mut().enumerate() {
        word.push_str(&"x".repeat(padding / count + usize::from(i < padding % count)));
    }
    let goal = format!("Synthetic recovery goal.\n{}", words.join(" "));
    assert_eq!(goal.len(), 78_529);
    assert_eq!(goal.split_whitespace().count(), 7_444);
    // Native saved-material admission intentionally bypasses the 32KiB typed
    // command parser, just as the guided follow-up route does in production.
    room.shutdown().await.unwrap();
    let store = squad_store::Store::open(session.join("squad.db")).unwrap();
    let native_config = config.clone();
    let native_goal = goal.clone();
    let id = EventId::new();
    let submitted = store
        .commit(
            id,
            "run12-native-fixture".into(),
            id.to_string(),
            move |tx, group| {
                let bindings = native_config
                    .agents
                    .iter()
                    .map(|a| {
                        (
                            a.nick.to_string(),
                            ExecutorBinding {
                                model: a.model.parse().unwrap(),
                                effort: ReasoningEffort::Low,
                            },
                        )
                    })
                    .chain(std::iter::once((
                        "judge".into(),
                        ExecutorBinding {
                            model: native_config.judge.model.parse().unwrap(),
                            effort: ReasoningEffort::High,
                        },
                    )))
                    .collect();
                let raw = "@all $bass_ackwards_prd synthetic saved material".to_owned();
                let input = UserMessageInput {
                    message_id: MessageId::from_event(id),
                    text: raw.parse().unwrap(),
                    quote: None,
                    reply_to: None,
                    tournament_entry_tokens: None,
                };
                let parsed = ParsedInput::BassAckwardsPrd {
                    input: parser::ConversationalInput {
                        raw,
                        quote: vec![],
                        variable_updates: vec![],
                    },
                    participants: native_config
                        .agents
                        .iter()
                        .map(|a| a.nick.clone())
                        .collect(),
                    end_result: native_goal,
                    today: None,
                };
                squad_core::router::bass_ackwards_prd::prepare(
                    tx,
                    group,
                    id,
                    &input,
                    &parsed,
                    &squad_core::router::NewModeAdmission {
                        bindings: &bindings,
                        config: Some(&native_config),
                        daily_max: 1_000_000,
                        confirmation_threshold: 200.,
                        preconfirmed: true,
                    },
                )
            },
        )
        .unwrap()
        .result;
    drop(store);
    assert!(
        matches!(
            submitted,
            RequestResult::Rejected {
                error: ErrorPayload {
                    code: ErrorCode::DAILY_MAX_REACHED,
                    ..
                },
                ..
            }
        ),
        "expected a native PRD budget refusal: {submitted:?}"
    );
    let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
    squad_test_support::timeout(Duration::from_secs(15), "native paid PRD budget refusal", async {
        loop {
            if db.query_row("SELECT EXISTS(SELECT 1 FROM contests WHERE kind='bass_ackwards_prd' AND active=0)", [], |r| r.get::<_, bool>(0)).unwrap() { break; }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }).await.unwrap();
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM work WHERE kind LIKE 'bass_ackwards_prd.%'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    let terminal_reason: String = db.query_row(
        "SELECT json_extract(state_json,'$.terminalReason') FROM contests WHERE kind='bass_ackwards_prd' ORDER BY rowid DESC LIMIT 1",
        [], |r| r.get(0),
    ).unwrap();
    assert_eq!(terminal_reason, "daily_max_reached");
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM events WHERE kind='user.message' AND instr(payload, ?)>0",
            [&goal],
            |r| r.get::<_, i64>(0),
        )
        .unwrap(),
        0,
        "refused native setup must not gain a committed user message"
    );
    let setup: String = db.query_row("SELECT payload FROM events WHERE kind='bass_ackwards_prd.setup' ORDER BY seq DESC LIMIT 1", [], |r| r.get(0)).unwrap();
    let setup: serde_json::Value = serde_json::from_str(&setup).unwrap();
    let refused_id = setup["contestId"].as_str().unwrap().to_owned();
    assert_eq!(
        setup["settings"]["endResult"].as_str().unwrap().len(),
        78_529
    );
    drop(db);
    // The recovery endpoint keeps paid models healthy. Its separate traffic
    // log proves the PRD-specific scan filters them instead of relying on failures.
    let refused = guided_offline::OfflineServer::start_sized("run12-paid-refusal", 0, 0, 8)
        .await
        .unwrap();
    let mut refused_env = environment(&refused.base_url);
    refused_env.push(("SQUAD_MODEL_MEMBER3", "fixture/member3"));
    refused_env
        .iter_mut()
        .find(|(k, _)| *k == "SQUAD_DAILY_MAX_USD")
        .unwrap()
        .1 = "1.00";
    let mut repair = Pty::spawn_sized(root.path(), None, &refused_env, 80, 24);
    repair.wait_for("resumed refused PRD result", |s| {
        s.contains("Now what?") && (s.contains("Retry") || s.contains("Write PRD"))
    });
    capture(&repair, "run12-resumed-budget-refusal");
    repair.send(b"\r");
    repair.wait_for("retry quote or budget recovery", |s| {
        s.contains("Run this step")
            || s.contains("Choose different models")
            || s.contains("Scan for a cheaper proven free")
    });
    {
        let first_decision = repair.contents();
        assert!(
            first_decision.contains("Run this step"),
            "the explicit approval test must reach a quote before recovery: {first_decision}"
        );
        let drawn_followup_back = |screen: &str| {
            screen.lines().any(|line| {
                line.contains("> [q]") && line.contains("Back") && line.contains("(recommended)")
            }) && screen
                .lines()
                .any(|line| line.contains("[Y]") && line.contains("Run this step"))
                && screen.contains("Enter Back")
                && screen.contains("Y Run")
                && screen.split_once("at most $").is_some_and(|(_, tail)| {
                    tail.split_once(';').is_some_and(|(amount, _)| {
                        amount
                            .parse::<f64>()
                            .is_ok_and(|value| value.is_finite() && value > 0.0)
                    })
                })
        };
        repair.wait_for("drawn unfunded follow-up with safe Back default", |s| {
            drawn_followup_back(s)
        });
        let quote = repair.contents();
        assert!(
            drawn_followup_back(&quote),
            "the unfunded follow-up must select Back and disclose only explicit Y approval: {quote}"
        );
        let approval_db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
        let receipts_before: i64 = approval_db
            .query_row("SELECT COUNT(*) FROM receipts", [], |row| row.get(0))
            .unwrap();
        let last_receipt_row: i64 = approval_db
            .query_row("SELECT COALESCE(MAX(rowid),0) FROM receipts", [], |row| {
                row.get(0)
            })
            .unwrap();
        let human_receipts_before: i64 = approval_db
            .query_row(
                "SELECT COUNT(*) FROM receipts WHERE producer_identity='me'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        for (label, input) in [
            ("digit 1", b"1".as_slice()),
            ("Ctrl+Y", b"\x19".as_slice()),
            ("Repeat Y", b"\x1b[89;2:2u".as_slice()),
        ] {
            repair.send(input);
            repair.send(b"\x1bOP"); // F1 is an ordered input-processing barrier.
            repair.wait_for("help after ignored approval shortcut", |s| {
                s.contains("Help") && s.contains("Tab index")
            });
            assert_eq!(
                approval_db
                    .query_row("SELECT COUNT(*) FROM receipts", [], |row| row
                        .get::<_, i64>(0))
                    .unwrap(),
                receipts_before,
                "{label} must not submit any request"
            );
            repair.send(b"\x1b");
            repair.wait_for("same unfunded quote after help", drawn_followup_back);
        }
        // Both lowercase y and Shift+Y must submit this exact drawn quote once.
        // Enter remains Back and cannot approve an unfunded reservation.
        assert!(
            drawn_followup_back(&repair.contents()),
            "the numeric ceiling must remain visible before approval"
        );
        repair.send(approval_key);
        repair.wait_for("explicit approval reaches budget recovery", |s| {
            (s.contains("Choose different models") || s.contains("Scan for a cheaper proven free"))
                && s.contains("selected")
        });
        assert_eq!(
            approval_db
                .query_row(
                    "SELECT COUNT(*) FROM receipts WHERE producer_identity='me'",
                    [],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
            human_receipts_before + 1,
            "the explicit key must submit exactly one approval request"
        );
        assert_eq!(
            approval_db
                .query_row("SELECT COUNT(*) FROM receipts", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            receipts_before + 2,
            "one human approval and exactly one budget refresh are the only new receipts"
        );
        let added: Vec<(String, String)> = approval_db
            .prepare("SELECT producer_identity,result_json FROM receipts WHERE rowid>? ORDER BY producer_identity")
            .unwrap()
            .query_map([last_receipt_row], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(
            added
                .iter()
                .map(|(kind, _)| kind.as_str())
                .collect::<Vec<_>>(),
            ["budget-refresh", "me"]
        );
        let refresh: RequestResult = serde_json::from_str(&added[0].1).unwrap();
        let approval: RequestResult = serde_json::from_str(&added[1].1).unwrap();
        assert!(
            matches!(refresh, RequestResult::Accepted { .. }),
            "the extra receipt is an accepted budget refresh: {refresh:?}"
        );
        assert!(
            matches!(
                approval,
                RequestResult::Rejected {
                    error: ErrorPayload {
                        code: ErrorCode::DAILY_MAX_REACHED,
                        ..
                    },
                    ..
                }
            ),
            "exactly one human approval reaches the unchanged budget guard: {approval:?}"
        );
    }
    repair.wait_for("paid budget model repair", |s| {
        (s.contains("Choose different models") || s.contains("Scan for a cheaper proven free"))
            && s.contains("selected")
    });
    capture(&repair, "run12-budget-model-repair");
    let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM work WHERE kind LIKE 'bass_ackwards_prd.%'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .unwrap(),
        0,
        "explicit approval cannot bypass the refused PRD's session budget"
    );
    drop(db);
    let recovery = repair.contents();
    if recovery.contains("Scan for a cheaper proven free") {
        assert!(
            recovery.lines().any(|line| {
                line.contains("[m]") && line.contains("Scan for a cheaper proven free")
            }),
            "{recovery}"
        );
        repair.send(b"m");
    } else {
        repair.send(b"\r");
    }
    repair.wait_for("native model scan or picker", |s| {
        s.contains("Choose models") || s.contains("Optional paid scan (billed)")
    });
    if repair.contents().contains("Optional paid scan (billed)") {
        repair.send(b"\r");
        repair.wait_for("native free model picker", |s| s.contains("Choose models"));
    }
    repair.wait_for("three ready free defaults", |s| {
        s.contains("Choose models") && s.contains("3 ticked.")
    });
    capture(&repair, "run12-model-picker");
    assert!(
        !refused.ping_requests().is_empty(),
        "native scan must make readiness calls"
    );
    assert!(
        refused
            .ping_requests()
            .iter()
            .all(|model| model.ends_with(":free")),
        "a PRD free-roster repair must never ping the healthy paid defaults"
    );
    assert!(
        refused
            .probe_requests()
            .iter()
            .all(|request| { request["model"].as_str().unwrap().ends_with(":free") }),
        "a PRD free-roster repair must never run paid readiness probes"
    );
    repair.send(b"\r");
    repair.wait_for("native saved roster returns to PRD retry or quote", |s| {
        (s.contains("Now what?") && (s.contains("Retry") || s.contains("Write PRD")))
            || s.contains("Run this step")
    });
    let model_save_frame = repair
        .contents()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut saw_summary = model_save_frame.contains("extractive summary");
    let mut saw_staged = model_save_frame.contains("smaller PRD stages");
    let roster: serde_json::Value =
        serde_json::from_slice(&std::fs::read(session.join("session-roster.json")).unwrap())
            .unwrap();
    let members = roster["members"].as_array().unwrap();
    assert_eq!(
        members.len(),
        3,
        "Enter must save exactly the ready free defaults"
    );
    assert!(
        members
            .iter()
            .all(|m| m["model"].as_str().unwrap().ends_with(":free"))
    );
    repair.send(b"\x03");
    assert_eq!(repair.wait_exit().exit_code(), 0);
    assert_restored(&repair);
    // The actual native picker wrote the roster; a fresh process clears the
    // failed PRD's volatile pending request before its default Retry.
    let free = &refused;
    let mut free_env = environment(&free.base_url);
    free_env
        .iter_mut()
        .find(|(k, _)| *k == "SQUAD_DAILY_MAX_USD")
        .unwrap()
        .1 = "1.00";
    let mut resumed = Pty::spawn_sized(root.path(), None, &free_env, 80, 24);
    resumed.wait_for("free roster resumed Retry or checked quote", |s| {
        (s.contains("Now what?") && (s.contains("Retry") || s.contains("Write PRD")))
            || s.contains("Run this step")
    });
    if !resumed.contents().contains("Run this step") {
        resumed.send(b"\r");
    }
    let mut seen_recovery = std::collections::BTreeSet::new();
    for step in 0..6 {
        resumed.wait_for("PRD recovery progress", |s| {
            s.contains("PRD saved:")
                || s.contains("Run this step")
                || s.contains("Use an extractive summary")
                || s.contains("Use a context-sized extractive")
                || s.contains("Choose different models")
                || s.contains("Scan for a cheaper proven free")
        });
        let screen = resumed.contents();
        if screen.contains("PRD saved:") {
            break;
        }
        let flat = screen.split_whitespace().collect::<Vec<_>>().join(" ");
        saw_summary |= flat.contains("extractive summary");
        saw_staged |= flat.contains("smaller PRD stages") || flat.contains("smaller-stage");
        let key = if screen.contains("Run this step") {
            if flat.contains("extractive summary") {
                "summary quote"
            } else {
                "full quote"
            }
        } else if screen.contains("Use an extractive summary")
            || screen.contains("Use a context-sized extractive")
        {
            "summary recovery"
        } else if screen.contains("Choose different models")
            || screen.contains("Scan for a cheaper proven free")
        {
            panic!("model repair repeated after a valid free roster was saved: {screen}");
        } else {
            panic!("unrecognized PRD recovery: {screen}");
        };
        assert!(
            seen_recovery.insert(key),
            "identical recovery state repeated: {key}: {screen}"
        );
        capture(&resumed, &format!("run12-recovery-{step}"));
        resumed.send(b"\r");
        resumed.wait_for("next distinct recovery frame", |s| {
            s != screen
                && (s.contains("PRD saved:")
                    || s.contains("Run this step")
                    || s.contains("Use an extractive summary")
                    || s.contains("Use a context-sized extractive")
                    || s.contains("Choose different models")
                    || s.contains("Scan for a cheaper proven free"))
        });
    }
    assert!(
        saw_summary,
        "the chosen bounded PRD must disclose its context-sized extractive summary"
    );
    resumed.wait_for("saved nonpartial PRD", |s| {
        s.contains("PRD saved:") && s.contains("Now what?")
    });
    capture(&resumed, "run12-saved-prd");
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(session.join("plan-chains.json")).unwrap()).unwrap();
    let saved = manifest["result"]["saved"]["path"].as_str().unwrap();
    assert!(
        saved.ends_with(".md") && !saved.contains("partial-prd"),
        "{saved}"
    );
    let document = std::fs::read_to_string(saved).unwrap();
    for section in [
        "## Overview",
        "## Requirements",
        "## Definition of done",
        "## Dependency order",
        "## Milestones",
    ] {
        assert!(
            document.contains(section),
            "complete PRD is missing {section}"
        );
    }
    assert!(document.contains("partial coverage"));
    assert!(
        saw_staged,
        "the chosen PRD must disclose its smaller stages"
    );
    let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
    let admitted: String = db.query_row(
        "SELECT contest_id FROM contests WHERE kind='bass_ackwards_prd' AND json_extract(state_json,'$.state')='COMPLETE' ORDER BY rowid DESC LIMIT 1",
        [], |r| r.get(0),
    ).unwrap();
    let setup = squad_store::bass_ackwards_prd::setup(&db, admitted.parse().unwrap()).unwrap();
    assert!(
        setup
            .end_result
            .contains("[Context-sized extractive summary:")
    );
    assert!(setup.end_result.contains("[Staged PRD:"));
    assert!(setup.end_result.len() <= 8_192);
    assert_eq!(
        setup.prd_words, 600,
        "staged output policy must be frozen in native setup"
    );
    assert!(setup.plan_words <= 600);
    assert_eq!(setup.participants.len(), 3);
    assert!(
        setup
            .models
            .values()
            .all(|binding| binding.model.as_str().ends_with(":free"))
    );
    let requests = free.chat_bodies();
    assert!(requests.iter().any(|r| {
        r["messages"]
            .to_string()
            .contains("Context-sized extractive summary")
    }));
    assert!(
        !requests
            .iter()
            .any(|r| r["messages"].to_string().contains(&goal))
    );
    let refused_id = refused_id.as_str();
    let retired: (bool, bool, bool) = db.query_row(
        "SELECT active=0,pending_request_json IS NULL,expires_at IS NULL FROM contests WHERE contest_id=? AND json_extract(state_json,'$.state')='FAILED'",
        [refused_id], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
    ).unwrap();
    assert_eq!(
        retired,
        (true, true, true),
        "refused native preflight must retire after bounded completion"
    );
    let request_count = free.chat_log().len();
    {
        let name = "run13-live";
        let pty = &mut resumed;
        pty.send(b"\r");
        pty.wait_for("saved PRD reader", |s| {
            (s.contains("back to room (selected)") || s.contains("Enter/q: room"))
                && !s.contains("Now what?")
        });
        capture(pty, &format!("{name}-reader"));
        pty.send(b"\x1b");
        pty.wait_for("finished menu after reader Escape", |s| {
            s.contains("PRD saved:") && s.contains("Now what?")
        });
        assert!(!pty.contents().contains("Run this step"));
        capture(pty, &format!("{name}-finished"));
        pty.send(b"\r");
        pty.wait_for("reopened saved PRD reader", |s| {
            (s.contains("back to room (selected)") || s.contains("Enter/q: room"))
                && !s.contains("Now what?")
        });
        pty.send(b"\r");
        pty.wait_for("normal room after reader Enter", |s| {
            normal_idle_room(s) || s.contains("Switch to expert mode?")
        });
        if pty.contents().contains("Switch to expert mode?") {
            pty.send(b"\r");
            pty.wait_for("normal start after guidance preference", normal_idle_room);
        }
        pty.send(b"\x03");
        assert_eq!(pty.wait_exit().exit_code(), 0);
        assert_restored(pty);
    }
    let mut historical = Pty::spawn_sized(root.path(), None, &free_env, 80, 24);
    historical.wait_for("historical saved PRD replay", |s| {
        s.contains("PRD saved:") && s.contains("Now what?")
    });
    assert!(!historical.contents().contains("Run this step"));
    historical.send(b"\r");
    historical.wait_for("historical PRD reader", |s| {
        (s.contains("back to room (selected)") || s.contains("Enter/q: room"))
            && !s.contains("Now what?")
    });
    historical.send(b"\x1b");
    historical.wait_for("historical finished menu", |s| {
        s.contains("PRD saved:") && s.contains("Now what?")
    });
    capture(&historical, "run13-historical-finished");
    historical.send(b"\x03");
    assert_eq!(historical.wait_exit().exit_code(), 0);
    assert_restored(&historical);
    assert_eq!(
        free.chat_log().len(),
        request_count,
        "reader, finished-menu and historical resume must never resubmit a refused PRD"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn patch_cutoff_models_default_preserves_findings_then_nancy_resume_saves_prd() {
    if pty_deadline::run_test(
        "guided_pty::patch_cutoff_models_default_preserves_findings_then_nancy_resume_saves_prd",
    ) {
        return;
    }
    let server = guided_offline::OfflineServer::start_sized("run13-patch-cycle", 0, 0, 8)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut env = environment(&server.base_url);
    env.retain(|(key, _)| !key.starts_with("SQUAD_MODEL_"));
    // Tournament needs three distinct entrants. Two aliases share Anthropic's
    // physical model, so only the two failing physical authors are eligible
    // for Patch. Recovery must exclude both aliases of the exhausted binding.
    // The healthy catalog offers fresh paid and free model choices.
    env.extend([
        ("SQUAD_MODEL_DEEPSEEK", "fixture/member0"),
        ("SQUAD_MODEL_ANTHROPIC", "fixture/member1"),
        ("SQUAD_MODEL_ANTHROPIC_PEER", "fixture/member1"),
    ]);
    let mut pty = Pty::spawn_sized(root.path(), None, &env, 80, 24);
    pty.wait_for("start", |s| s.contains("What are you here to do?"));
    pty.send(b"\r");
    pty.wait_for("build", |s| s.contains("Compete to choose the best plan"));
    pty.send(b"\r");
    pty.wait_for("question", |s| s.contains("Type below"));
    pty.send(b"Design a synthetic resilient queue\r");
    pty.wait_for("participants", |s| s.contains("Who takes part"));
    pty.send(b"\r");
    for saved in ["Congratulations!", "-blown-up.md"] {
        wait_for_after_whole_path_review(
            &pty,
            "saved chain stage",
            saved == "Congratulations!",
            |s| s.contains(saved) && s.contains("Saved to") && s.contains("Now what?"),
        );
        pty.send(b"\r");
        pty.wait_for("next stage quote", |s| s.contains("Run this step"));
        pty.send(b"\r");
    }
    let session = super::session_dir(root.path());
    let mut decisions = std::collections::BTreeSet::new();
    let mut repaired = false;
    for step in 0..6 {
        pty.wait_for("Patch cutoff decision", |s| {
            s.contains("Now what?")
                && (s.contains("Retry")
                    || s.contains("Change models")
                    || s.contains("Champion patched the plan"))
        });
        let frame = pty.contents();
        if frame.contains("Champion patched the plan") {
            break;
        }
        let flat = frame.split_whitespace().collect::<Vec<_>>().join(" ");
        let models_selected = frame.lines().any(|line| {
            line.contains("Change models") && (line.contains("selected") || line.contains("> "))
        }) || flat.contains("Currently selected: Change models");
        let key = if models_selected {
            "model repair".to_owned()
        } else {
            frame
                .lines()
                .find(|line| {
                    line.contains("Retry")
                        && (line.contains("selected")
                            || line.contains("Currently")
                            || line.contains("> "))
                })
                .map(str::to_owned)
                .unwrap_or_else(|| flat.clone())
        };
        assert!(
            decisions.insert(key.clone()),
            "identical Patch recovery repeated: {key}: {frame}"
        );
        assert!(
            !repaired,
            "Patch must progress after Enter saves working models: {frame}"
        );
        capture(&pty, &format!("run13-patch-failed-{step}"));
        pty.send(b"\r");
        if models_selected {
            pty.wait_for("model scan or picker", |s| {
                s.contains("Choose models")
                    || super::paid_scan_approval_screen(s)
                    || s.contains("Optional paid scan (billed)")
                    || s.lines().any(|line| {
                        line.contains("Include paid models for this saved room")
                            && line.contains("(billed)")
                    })
            });
            let scan = pty.contents();
            let saved_paid_row = scan.lines().find(|line| {
                line.contains("Include paid models for this saved room")
                    && line.contains("(billed)")
            });
            if let Some(row) = saved_paid_row {
                assert!(
                    row.contains("(recommended)"),
                    "the saved paid-room consent row must carry its recommendation: {scan}"
                );
                assert!(
                    row.contains("> Enter/a"),
                    "Enter must keep the saved paid choice on this consent screen: {scan}"
                );
            }
            if super::paid_scan_approval_screen(&scan) {
                assert!(scan.contains("> [Enter/Esc/q] Back (recommended)"));
                pty.send(b"a");
            } else if scan.contains("Optional paid scan (billed)") || saved_paid_row.is_some() {
                pty.send(b"\r");
            }
            pty.wait_for("working model picker", |s| {
                s.contains("Choose models") && s.contains("Save and open")
            });
            capture(&pty, "run13-patch-model-picker");
            let repair_picker = pty.contents();
            pty.send(b"\r");
            repaired = true;
            pty.wait_for("Patch retry rebound after model save", |s| {
                s.contains("Run this step") || (s.contains("Now what?") && s.contains("Retry"))
            });
            assert!(
                !pty.contents()
                    .contains("Every current Patch author has failed"),
                "fresh selection must rebind the saved Patch; picker: {repair_picker}; roster: {}; screen: {}",
                std::fs::read_to_string(session.join("session-roster.json")).unwrap(),
                pty.contents(),
            );
            if !pty.contents().contains("Run this step") {
                pty.send(b"\r");
            }
        }
        pty.wait_for("rebound Patch quote", |s| {
            s.contains("Run this step") || s.contains("Every current Patch author has failed")
        });
        let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
        let bindings = db
            .prepare("SELECT nick, resolved_slug FROM models ORDER BY nick")
            .unwrap()
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert!(
            pty.contents().contains("Run this step"),
            "fresh selection must reach a checked Patch quote; roster: {}; bindings: {bindings:?}; screen: {}",
            std::fs::read_to_string(session.join("session-roster.json")).unwrap(),
            pty.contents(),
        );
        pty.send(b"\r");
    }
    assert!(
        repaired,
        "after one failed automatic alternate Enter must select model repair"
    );
    pty.wait_for("saved rebound Patch", |s| {
        s.contains("Champion patched the plan") && s.contains("Saved to") && s.contains("Now what?")
    });
    let patch_requests = server
        .chat_bodies()
        .into_iter()
        .filter(|r| {
            r["messages"]
                .to_string()
                .contains("Rewrite the current best plan against every unresolved finding.")
        })
        .collect::<Vec<_>>();
    let paid_failed = patch_requests
        .iter()
        .filter_map(|r| r["model"].as_str())
        .filter(|model| matches!(*model, "fixture/member0" | "fixture/member1"))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        paid_failed.len(),
        2,
        "both original Deepseek and Anthropic bindings must really fail"
    );
    for request in &patch_requests {
        let task = request["messages"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|m| m["content"].as_str())
            .find(|s| {
                s.starts_with("Rewrite the current best plan against every unresolved finding.")
            })
            .unwrap();
        assert!(
            task.contains("RUN13_PREFERRED_PLAN"),
            "model repair must retain the exact saved plan"
        );
        assert_eq!(
            task.matches("\nSaved evidence ").count(),
            17,
            "every paid attempt and rebound Patch must retain all 17 findings"
        );
    }
    let fresh_patch = patch_requests.iter().any(|request| {
        request["model"]
            .as_str()
            .is_some_and(|model| !matches!(model, "fixture/member0" | "fixture/member1"))
    });
    assert!(
        fresh_patch,
        "model repair must complete Patch on a fresh physical binding of either price class"
    );
    let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
    let failed_works: i64 = db.query_row("SELECT COUNT(*) FROM work WHERE kind='reply' AND status='failed' AND context_id LIKE 'followup:%'", [], |r| r.get(0)).unwrap();
    assert_eq!(
        failed_works, 2,
        "original author and one automatic alternate must fail once each; never recycle either binding"
    );
    pty.send(b"\r");
    pty.wait_for("Nancy quote", |s| s.contains("Run this step"));
    pty.send(b"\r");
    pty.wait_for("saved Nancy before normal quit", |s| {
        s.contains("-nancy.md") && s.contains("Saved to") && s.contains("Now what?")
    });
    capture(&pty, "run13-patch-nancy-before-quit");
    let checkpoint: Vec<(i64, String)> = db
        .prepare("SELECT seq,payload FROM events ORDER BY seq")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
    let mut resumed = Pty::spawn_sized(root.path(), None, &env, 80, 24);
    resumed.wait_for("same saved Nancy on resume", |s| {
        s.contains("-nancy.md") && s.contains("Now what?")
    });
    let retained: Vec<(i64, String)> = db
        .prepare("SELECT seq,payload FROM events WHERE seq<=? ORDER BY seq")
        .unwrap()
        .query_map([checkpoint.last().unwrap().0], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        retained, checkpoint,
        "Nancy checkpoint events must survive resume byte-for-byte"
    );
    resumed.send(b"\r");
    let mut prd_decisions = std::collections::BTreeSet::new();
    for step in 0..4 {
        resumed.wait_for("resumed PRD admission progress", |s| {
            s.contains("Run this step")
                || s.contains("Use a context-sized extractive")
                || s.contains("PRD saved:")
        });
        let frame = resumed.contents();
        if frame.contains("PRD saved:") {
            break;
        }
        let key = if frame.contains("Run this step") {
            "quote"
        } else {
            "summary"
        };
        assert!(
            prd_decisions.insert(key),
            "identical resumed PRD recovery repeated: {frame}"
        );
        capture(&resumed, &format!("run13-patch-resume-prd-{step}"));
        resumed.send(b"\r");
        resumed.wait_for("distinct resumed PRD state", |s| {
            s != frame
                && (s.contains("Run this step")
                    || s.contains("Use a context-sized extractive")
                    || s.contains("PRD saved:"))
        });
    }
    resumed.wait_for("nonpartial saved PRD after Nancy resume", |s| {
        s.contains("PRD saved:") && s.contains("Now what?")
    });
    let completed: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM contests WHERE kind='bass_ackwards_prd' AND active=0 AND json_extract(state_json,'$.state')='COMPLETE' AND pending_request_json IS NULL AND expires_at IS NULL)",
        [], |row| row.get(0),
    ).unwrap();
    assert!(
        completed,
        "resumed Patch/Nancy chain must end in a native COMPLETE PRD without pending admission"
    );
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(session.join("plan-chains.json")).unwrap()).unwrap();
    let saved = manifest["result"]["saved"]["path"].as_str().unwrap();
    assert!(saved.ends_with(".md") && !saved.contains("partial-prd"));
    assert!(
        std::fs::read_to_string(saved)
            .unwrap()
            .contains("## Requirements")
    );
    resumed.send(b"\r");
    resumed.wait_for("resumed PRD reader", |s| {
        (s.contains("back to room (selected)") || s.contains("Enter/q: room"))
            && !s.contains("Now what?")
    });
    resumed.send(b"\r");
    resumed.wait_for("normal room after resumed PRD", |s| {
        normal_idle_room(s) || s.contains("Switch to expert mode?")
    });
    if resumed.contents().contains("Switch to expert mode?") {
        resumed.send(b"\r");
        resumed.wait_for("normal start", normal_idle_room);
    }
    resumed.send(b"\x03");
    assert_eq!(resumed.wait_exit().exit_code(), 0);
    assert_restored(&resumed);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn five_member_patch_failover_exhausts_four_bindings_then_saves_prd_enter_only() {
    if pty_deadline::run_test(
        "guided_pty::five_member_patch_failover_exhausts_four_bindings_then_saves_prd_enter_only",
    ) {
        return;
    }
    let server = guided_offline::OfflineServer::start_sized("patch-five-failover", 0, 0, 5)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut env = environment(&server.base_url);
    env.iter_mut()
        .find(|(key, _)| *key == "SQUAD_DAILY_MAX_USD")
        .unwrap()
        .1 = "0";
    env.push(("SQUAD_MODEL_MEMBER3", "fixture/member3"));
    env.push(("SQUAD_MODEL_MEMBER4", "fixture/member4"));
    let mut pty = Pty::spawn_sized(root.path(), None, &env, 80, 24);
    pty.wait_for("five-member start", |s| {
        s.contains("What are you here to do?")
    });
    pty.send(b"\r");
    pty.wait_for("five-member build", |s| {
        s.contains("Compete to choose the best plan")
    });
    pty.send(b"\r");
    pty.wait_for("five-member question", |s| s.contains("Type below"));
    pty.send(b"Design a queue with measurable automatic recovery\r");
    pty.wait_for("five-member participants", |s| s.contains("Who takes part"));
    pty.send(b"\r");
    pty.wait_for("free tournament field review", free_field_review_ready);
    pty.send(b"\r");
    let mut decisions = std::collections::BTreeSet::new();
    for (stage, saved) in [
        ("tournament", "Congratulations!"),
        ("attack", "-blown-up.md"),
        ("patch", "Champion patched the plan"),
        ("nancy", "-nancy.md"),
        ("prd", "PRD saved:"),
    ] {
        pty.wait_for("automatic failover chain result", |screen| {
            if stage == "patch" && screen.contains("Now what?") && screen.contains("Retry with") {
                let pending = work_statuses(root.path()).iter().any(|(_, status)| {
                    matches!(status.as_str(), "queued" | "running")
                });
                if !pending {
                    let db = rusqlite::Connection::open(super::session_dir(root.path()).join("squad.db")).unwrap();
                    let diagnostic: Vec<(String, String, Option<String>, String)> = db.prepare(
                        "SELECT status,json_extract(scheduling_meta,'$.binding.model'),json_extract(error_json,'$.code'),json_object('attemptReservationMicros',json_extract(scheduling_meta,'$.attemptReservationMicros'),'fallbackBudgetMicros',json_extract(scheduling_meta,'$.fallbackBudgetMicros'),'failedModels',json_extract(scheduling_meta,'$.failedModels'),'replacedBy',json_extract(scheduling_meta,'$.replacedBy')) FROM work WHERE kind='reply' AND context_id LIKE 'followup:%' ORDER BY rowid"
                    ).unwrap().query_map([], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)))
                        .unwrap().collect::<Result<Vec<_>, _>>().unwrap();
                    panic!("an eligible fifth free Patch author must be tried automatically before a terminal Retry; safe native binding/budget diagnostics: {diagnostic:?}; screen: {screen}");
                }
            }
            screen.contains(saved)
                && screen.contains("Now what?")
                && (screen.contains("Saved to") || screen.contains("PRD saved:"))
        });
        let frame = pty.contents();
        if stage == "patch" {
            let path = std::fs::read_dir(root.path())
                .unwrap()
                .flatten()
                .map(|entry| entry.path())
                .find(|path| {
                    path.file_name()
                        .unwrap()
                        .to_string_lossy()
                        .ends_with("-patched.md")
                })
                .expect("the failover Patch must have an actual saved document");
            let saved = std::fs::read_to_string(path).unwrap();
            let (body, details) = saved
                .split_once("## Run details")
                .expect("Patch contributor provenance must be saved");
            for section in [body, details] {
                assert!(section.contains("During Patch:"), "{section}");
                for member in 0..5 {
                    assert!(
                        section.contains(&format!("member{member}")),
                        "missing actual Patch contributor member{member}: {section}"
                    );
                }
                for failed in 0..4 {
                    let pair = format!(
                        "member{failed} could not answer. member{} is patching instead.",
                        failed + 1
                    );
                    assert!(
                        section.contains(&pair),
                        "missing exact takeover {pair}: {section}"
                    );
                }
                assert!(section.contains("is patching instead"), "{section}");
                assert!(!section.contains("MODEL_FAILOVER"), "{section}");
            }
        }

        assert!(
            decisions.insert((
                stage,
                frame.split_whitespace().collect::<Vec<_>>().join(" ")
            )),
            "identical chain decision repeated at {stage}"
        );
        capture(&pty, &format!("patch-five-{stage}"));
        if stage != "prd" {
            pty.send(b"\r");
            pty.wait_for("automatic failover next-stage quote", |s| {
                s.contains("Run this step")
            });
            pty.send(b"\r");
        }
    }
    let session = super::session_dir(root.path());
    let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
    let free_models: i64 = db.query_row(
        "SELECT COUNT(*) FROM catalog WHERE slug LIKE 'fixture/%' AND CAST(json_extract(pricing_json,'$.prompt') AS REAL)=0 AND CAST(json_extract(pricing_json,'$.completion') AS REAL)=0",
        [], |row| row.get(0),
    ).unwrap();
    assert_eq!(
        free_models, 6,
        "all five physical authors and the judge must actually be free"
    );
    let spend: (i64,i64) = db.query_row("SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0) FROM spend_daily", [], |row| Ok((row.get(0)?,row.get(1)?))).unwrap();
    assert_eq!(
        spend,
        (0, 0),
        "wire usage, catalog and settled native accounting must all remain free"
    );
    let patch_work: Vec<(String,String,String,Option<String>)> = db.prepare(
        "SELECT status,json_extract(scheduling_meta,'$.binding.model'),trigger_event_id,json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE kind='reply' AND context_id LIKE 'followup:%' ORDER BY rowid"
    ).unwrap().query_map([], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)))
        .unwrap().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(
        patch_work.len(),
        5,
        "all five eligible physical Patch bindings must be tried once"
    );
    for (i, (status, model, trigger, replacement)) in patch_work.iter().enumerate() {
        assert_eq!(
            model,
            &format!("fixture/member{i}"),
            "retain the existing ranked failover order"
        );
        assert_eq!(
            trigger, &patch_work[0].2,
            "automatic alternates must keep the same stage/request"
        );
        assert_eq!(status, if i < 4 { "failed" } else { "completed" });
        assert_eq!(
            replacement.is_some(),
            i < 4,
            "every failed binding must point to its automatic replacement"
        );
    }
    let patch_requests: Vec<_> = server
        .chat_bodies()
        .into_iter()
        .filter(|r| {
            r["messages"]
                .to_string()
                .contains("Rewrite the current best plan against every unresolved finding.")
        })
        .collect();
    let mut tried = Vec::new();
    for request in &patch_requests {
        let model = request["model"].as_str().unwrap();
        if tried.last().is_none_or(|previous| previous != model) {
            tried.push(model.to_owned());
        }
        let task = request["messages"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|m| m["content"].as_str())
            .find(|s| {
                s.starts_with("Rewrite the current best plan against every unresolved finding.")
            })
            .unwrap();
        assert!(
            task.contains("PATCH_ORDER_0"),
            "every replacement must retain the canonical champion plan"
        );
        assert_eq!(
            task.matches("\nSaved evidence ").count(),
            17,
            "all seventeen findings must survive every automatic replacement"
        );
    }
    assert_eq!(
        tried,
        (0..5)
            .map(|i| format!("fixture/member{i}"))
            .collect::<Vec<_>>(),
        "format repairs may repeat an active binding, but a failed binding must never be offered again"
    );
    for kind in ["negative_nancy", "bass_ackwards_prd"] {
        let completed: i64 = db.query_row(
            "SELECT COUNT(*) FROM contests WHERE kind=? AND active=0 AND json_extract(state_json,'$.state')='COMPLETE'",
            [kind], |row| row.get(0),
        ).unwrap();
        assert_eq!(
            completed, 1,
            "the Enter-only chain must complete {kind} on its first request"
        );
    }
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(session.join("plan-chains.json")).unwrap()).unwrap();
    let saved = manifest["result"]["saved"]["path"].as_str().unwrap();
    assert!(
        saved.ends_with(".md") && !saved.contains("partial-prd"),
        "{saved}"
    );
    assert!(
        std::fs::read_to_string(saved)
            .unwrap()
            .contains("## Requirements")
    );
    pty.send(b"\r");
    pty.wait_for("five-member PRD reader", |s| {
        s.contains("Enter/q: room") && !s.contains("Now what?")
    });
    pty.send(b"\r");
    pty.wait_for("five-member chain finished", |s| {
        s.contains("What are you here to do?") || s.contains("Switch to expert mode?")
    });
    if pty.contents().contains("Switch to expert mode?") {
        pty.send(b"\r");
        pty.wait_for("five-member normal start", |s| {
            s.contains("What are you here to do?")
        });
    }
    pty.send(b"\x03");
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn keyboard_contract_root_exits_restore_terminal() {
    if pty_deadline::run_test("guided_pty::keyboard_contract_root_exits_restore_terminal") {
        return;
    }
    let server = guided_offline::OfflineServer::start("happy", 0, 0)
        .await
        .unwrap();
    for route in [
        "root-q",
        "idle-interrupt",
        "help-interrupt",
        "discard-draft",
        "sigterm",
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn_sized(root.path(), None, &environment(&server.base_url), 80, 24);
        pty.wait_for("root", |s| s.contains("What are you here"));
        match route {
            "root-q" => pty.send(b"q"),
            "help-interrupt" => {
                pty.send(b"?");
                pty.wait_for("menu question mark help", |s| {
                    s.contains("Help") && s.contains("Tab index")
                });
                capture(&pty, "root-question-mark-help");
                pty.send(b"\x03");
            }
            "discard-draft" => {
                pty.send(b"c");
                pty.wait_for("chat", |s| !s.contains("What are you here"));
                pty.send(b"keep this draft");
                pty.wait_for("draft", |s| s.contains("keep this draft"));
                pty.send(b"\x03");
                pty.wait_for("discard choice", |s| s.contains("Discard unsaved draft?"));
                capture(&pty, "discard-draft");
                pty.send(b"\r");
                pty.wait_for("default keeps editing", |s| {
                    !s.contains("Discard unsaved draft?") && s.contains("keep this draft")
                });
                pty.send(b"\x03");
                pty.wait_for("discard choice again", |s| {
                    s.contains("Discard unsaved draft?")
                });
                pty.send(b"y");
            }
            "sigterm" => pty.signal("TERM"),
            _ => pty.send(b"\x03"),
        }
        assert_eq!(
            pty.wait_exit().exit_code(),
            if route == "sigterm" { 143 } else { 0 },
            "{route}"
        );
        assert_restored(&pty);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn enter_only_8192_paid_roster_repairs_from_first_tournament_and_saves_prd() {
    if pty_deadline::run_test(
        "guided_pty::enter_only_8192_paid_roster_repairs_from_first_tournament_and_saves_prd",
    ) {
        return;
    }
    let server = guided_offline::OfflineServer::start("chain-paid-8192", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut env = environment(&server.base_url);
    env.push(("SQUAD_MODEL_MEMBER3", "fixture/member3"));
    let mut pty = Pty::spawn_sized(root.path(), None, &env, 80, 24);
    pty.wait_for("start", |s| s.contains("What are you here to do?"));
    pty.send(b"\r");
    pty.wait_for("build", |s| s.contains("Compete to choose the best plan"));
    pty.send(b"\r");
    pty.wait_for("brief", |s| s.contains("Type below"));
    pty.send(b"Design an authenticated bounded offline marketplace\r");
    pty.wait_for("participants", |s| s.contains("Who takes part"));
    pty.send(b"\r");
    pty.wait_for("first-stage context refusal", |s| {
        s.contains("Request cannot start") && s.contains("Currently selected:")
    });
    let session = super::session_dir(root.path());
    {
        let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
        let small: i64 = db.query_row("SELECT COUNT(*) FROM catalog WHERE slug LIKE 'fixture/%' AND context_length=8192 AND CAST(json_extract(pricing_json,'$.prompt') AS REAL)>0", [], |r| r.get(0)).unwrap();
        assert!(
            small >= 4,
            "the very first admission must use the priced 8192-token roster"
        );
    }
    let progress_db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
    // Lease renewals write SQLite without advancing the workflow.
    // Only a durable event may renew this inactivity guard.
    let mut version: i64 = progress_db
        .query_row("SELECT COALESCE(MAX(seq),0) FROM events", [], |row| {
            row.get(0)
        })
        .unwrap();
    let budget = Duration::from_secs(45);
    let deadline = std::time::Instant::now() + budget;
    let mut capture_index = 0;
    let mut previous = String::new();
    let mut last_dispatched = String::new();
    let mut disclosed_price_change = false;
    let mut price_change_frames = Vec::new();
    let mut whole_path_approved = false;
    let mut left_whole_path_review = false;
    let mut selected_model_repair = false;
    let mut selected_free_scan = false;
    loop {
        let screen = pty.contents();
        if screen != previous {
            capture(&pty, &format!("8192-step-{capture_index:03}"));
            capture_index += 1;
            previous = screen.clone();
        }
        capture(&pty, "8192-current");
        if screen.contains("Choose models") && price_change_frames.last() != Some(&screen) {
            price_change_frames.push(screen.clone());
            if price_change_frames.len() > 4 {
                price_change_frames.remove(0);
            }
        }
        let visible_words = screen
            .lines()
            .map(|line| line.replace('│', " "))
            .collect::<Vec<_>>()
            .join(" ");
        let visible_words = visible_words
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        disclosed_price_change |=
            visible_words.contains("replacing the paid roster") && screen.contains("$0");
        if screen.contains("PRD saved:") && screen.contains("Now what?") {
            break;
        }
        let observed = progress_db
            .query_row("SELECT COALESCE(MAX(seq),0) FROM events", [], |row| {
                row.get(0)
            })
            .unwrap();
        if observed != version {
            version = observed;
            squad_test_support::pty_progress();
        }
        if std::time::Instant::now() >= deadline {
            let rows = progress_db.prepare("SELECT kind,target,status,attempt,error_json,json_extract(scheduling_meta,'$.binding.model'),json_extract(scheduling_meta,'$.replacedBy'),json_extract(scheduling_meta,'$.failedModels') FROM work ORDER BY rowid").unwrap().query_map([], |row| Ok((row.get::<_,String>(0)?,row.get::<_,String>(1)?,row.get::<_,String>(2)?,row.get::<_,i64>(3)?,row.get::<_,Option<String>>(4)?,row.get::<_,Option<String>>(5)?,row.get::<_,Option<String>>(6)?,row.get::<_,Option<String>>(7)?))).unwrap().collect::<Result<Vec<_>,_>>().unwrap();
            let retained = root.keep();
            panic!(
                "{}; retained fixture {}; work={rows:?}; provider calls={:?}; screen:\n{screen}",
                "8192-token chain exceeded its original 45-second total deadline",
                retained.display(),
                server.chat_log()
            );
        }
        assert!(
            std::time::Instant::now() < deadline,
            "Enter-only 8192-token chain did not finish:\n{screen}"
        );
        if whole_path_review_ready(&screen) {
            assert_paid_whole_path_review(&screen);
            assert!(
                !left_whole_path_review,
                "whole-path review repeated after approval: {screen}"
            );
            if !whole_path_approved {
                pty.send(b"t");
                whole_path_approved = true;
            }
        } else if whole_path_approved && !screen.contains("Whole guided path · before paid work") {
            left_whole_path_review = true;
        }
        let cancel_selected = screen.contains("Currently selected: Cancel; keep the draft");
        if !selected_model_repair
            && cancel_selected
            && screen.contains("[1] Choose different models")
        {
            pty.send(b"1");
            selected_model_repair = true;
        }
        if selected_model_repair
            && !selected_free_scan
            && screen.contains("[f] Free scan: $0.00")
            && screen.contains("[Enter/Esc/q] Back (recommended)")
        {
            pty.send(b"f");
            selected_free_scan = true;
        }
        let forward = !screen.contains("Whole guided path · before paid work")
            && ((screen.contains("Currently selected:") && !cancel_selected)
                || screen.contains("Scan models before choosing")
                || (screen.contains("Choose models") && screen.contains("Save and open"))
                || screen.contains("Type below")
                || screen.contains("Who takes part")
                || (screen.contains("Now what?") && screen.contains("Saved to"))
                || screen.contains("Run this step")
                || free_field_review_ready(&screen));
        if forward && screen != last_dispatched && !screen.contains("Waiting for acknowledgement") {
            pty.send(b"\r");
            last_dispatched = screen;
            squad_test_support::pty_progress();
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(
        disclosed_price_change,
        "the switch from paid to free must be stated before saving; observed picker frames:\n{}",
        price_change_frames.join("\n\n")
    );
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(session.join("plan-chains.json")).unwrap()).unwrap();
    let path = manifest["result"]["saved"]["path"].as_str().unwrap();
    assert!(
        path.ends_with("-prd.md") && !path.contains("partial-prd"),
        "{path}"
    );
    assert!(
        std::fs::read_to_string(path)
            .unwrap()
            .contains("## Requirements")
    );
    let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
    for kind in [
        "judge.tournament",
        "reply",
        "negative_nancy.revision",
        "bass_ackwards_prd.tree",
    ] {
        let replaced: i64 = db.query_row("SELECT COUNT(*) FROM work WHERE kind=? AND status='failed' AND json_extract(scheduling_meta,'$.replacedBy') IS NOT NULL", [kind], |r| r.get(0)).unwrap();
        assert!(
            replaced > 0,
            "8192-token recovery must retain chaos replacement coverage for {kind}"
        );
    }
    let failed_attack: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM work WHERE kind='blow_it_up.attack' AND status='failed'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(
        failed_attack > 0,
        "the repaired roster must still exhaust the malformed attack member"
    );
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert!(pty.cooked());
}

async fn run_captured_demo_attack_chain(scenario: &str) {
    let exhausted = scenario.contains("-exhausted-");
    let a_case = scenario.starts_with("demo-captured-a");
    let members = if scenario.ends_with("-zero") {
        3
    } else if scenario.ends_with("-two") {
        5
    } else {
        6
    };
    let server = guided_offline::OfflineServer::start_sized(scenario, 0, 0, members)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut env = environment(&server.base_url);
    // Credential-free discovery must use the same loopback inventory as the provider.
    // Without these explicit local URLs, catalog=off only has bundled public IDs.
    let models_url = format!("{}/models", server.base_url.trim_end_matches('/'));
    let hints_url = server
        .base_url
        .trim_end_matches('/')
        .trim_end_matches("/api/v1")
        .to_owned()
        + "/fixture/catalog-hints";
    env.iter_mut()
        .find(|(key, _)| *key == "SQUAD_CATALOG")
        .unwrap()
        .1 = "on";
    env.push(("SQUAD_TEST_CATALOG_MODELS_URL", models_url.as_str()));
    env.push(("SQUAD_TEST_CATALOG_HINTS_URL", hints_url.as_str()));

    env.iter_mut()
        .find(|(key, _)| *key == "SQUAD_DAILY_MAX_USD")
        .unwrap()
        .1 = "0";
    let mut pty = Pty::spawn_sized(root.path(), None, &env, 100, 36);
    pty.wait_for("captured-demo start", |s| {
        s.contains("What are you here to do?")
    });
    pty.send(b"\r");
    pty.wait_for("captured-demo build", |s| {
        s.contains("Compete to choose the best plan")
    });
    pty.send(b"\r");
    pty.wait_for("captured-demo question", |s| s.contains("Type below"));
    pty.send(b"Design a public status page for a model-routing API: what it shows, how incidents are declared and how customers are notified.\r");
    pty.wait_for("captured-demo participants", |s| {
        s.contains("Who takes part")
    });
    pty.send(b"\r");
    wait_for_after_whole_path_review(&pty, "captured-demo saved tournament", true, |s| {
        s.contains("Congratulations!") && s.contains("Now what?") && s.contains("Saved to")
    });
    {
        let db =
            rusqlite::Connection::open(super::session_dir(root.path()).join("squad.db")).unwrap();
        let initial: Vec<String> = db
            .prepare("SELECT resolved_slug FROM models WHERE role='member' ORDER BY roster_order")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(
            initial,
            (0..3)
                .map(|i| format!("fixture/member{i}"))
                .collect::<Vec<_>>(),
            "discovery may offer fresh members for recovery but cannot alter the captured initial three"
        );
    }
    pty.send(b"\r");
    pty.wait_for("captured-demo attack quote", |s| {
        s.contains("Run this step")
    });
    pty.send(b"\r");
    if a_case {
        pty.wait_for("captured A1 actual failure", |s| {
            s.contains("Now what?")
                && !s.contains("Saving result")
                && s.contains("Retry a shorter attack")
        });
        capture(&pty, "captured-a-initial-failed");
        let first = pty.contents();
        assert!(
            first
                .lines()
                .any(|line| line.contains("> ") && line.contains("Retry a shorter attack")),
            "first failure must preselect a changed shorter request: {first}"
        );
        pty.send(b"\r");
        pty.wait_for("captured A2 shorter quote", |s| s.contains("Run this step"));
        pty.send(b"\r");
        pty.wait_for("captured A2 stops repeating", |s| {
            s.contains("Now what?")
                && !s.contains("Saving result")
                && (s.contains("shorter attack failed too") || s.contains("same request failed"))
        });
        let second = pty.contents();
        assert!(
            second
                .lines()
                .any(|line| line.contains("> ") && line.contains("Change models")),
            "the exact A2 replies lack evidence in the real outline; Models must replace another identical retry: {second}"
        );
        capture(&pty, "captured-a-summary-failed");
        pty.send(b"\r");
        pty.wait_for("captured A native model recovery", |s| {
            s.contains("Choose models")
                || s.contains("No fresh attack roster is ready")
                || s.contains("Optional paid scan (billed)")
                || s.contains("Include paid models for this saved room (billed)")
        });
        if pty.contents().contains("Optional paid scan (billed)")
            || pty
                .contents()
                .contains("Include paid models for this saved room (billed)")
        {
            pty.send(b"\r");
        }
        if exhausted {
            pty.wait_for("genuinely exhausted attack roster", |s| {
                s.contains("No fresh attack roster is ready")
                    && s.contains("Return to saved recovery")
            });
            let choices = pty.contents();
            assert!(
                choices
                    .lines()
                    .any(|line| line.contains("> ") && line.contains("Return to saved recovery")),
                "zero or two untried ready models cannot start a three-member attack; Enter must return: {choices}"
            );
            pty.send(b"\r");
            pty.wait_for("exhausted roster chooses next saved fallback", |s| {
                s.contains("Now what?")
                    && !s.contains("Saving result")
                    && s.contains("Write the PRD")
            });
            let fallback = pty.contents();
            assert!(
                fallback
                    .lines()
                    .any(|line| line.contains("> ") && line.contains("Write the PRD")),
                "returning from exhausted Models must advance to a different recovery: {fallback}"
            );
            pty.send(b"\r");
            pty.wait_for("exhausted attack kept-plan PRD quote", |s| {
                s.contains("Run this step")
            });
            pty.send(b"\r");
        } else {
            pty.wait_for("captured A save models", |s| {
                s.contains("Choose models") && s.contains("Save and open")
            });
            pty.send(b"\r");
            pty.wait_for("captured A changed-roster recovery", |s| {
                s.contains("Run this step") || (s.contains("Now what?") && s.contains("Retry"))
            });
            if !pty.contents().contains("Run this step") {
                let fallback = pty.contents();
                assert!(
                    fallback
                        .lines()
                        .any(|line| line.contains("> ") && line.contains("Retry")),
                    "genuinely fresh physical bindings must enable a changed retry: {fallback}"
                );
                pty.send(b"\r");
            }
            pty.wait_for("captured A fresh physical attack quote", |s| {
                s.contains("Run this step")
            });
            pty.send(b"\r");
        }
    }
    if !exhausted {
        pty.wait_for("captured usable attack findings", |s| {
            s.contains("Now what?") && s.contains("Saved to") && s.contains("-blown-up.md")
        });
        if scenario == "demo-captured-partial" {
            let partial = pty.contents();
            assert!(
                partial.lines().any(|line| line.contains("> ")
                    && line.contains("Continue with the partial findings")),
                "one usable captured attacker must default to keeping its real findings: {partial}"
            );
        }
        for saved in ["Champion patched the plan", "-nancy.md"] {
            pty.send(b"\r");
            pty.wait_for("captured next stage quote", |s| s.contains("Run this step"));
            pty.send(b"\r");
            pty.wait_for("captured next saved stage", |s| {
                s.contains("Now what?") && s.contains("Saved to") && s.contains(saved)
            });
        }
        pty.send(b"\r");
        pty.wait_for("captured final PRD quote", |s| s.contains("Run this step"));
        pty.send(b"\r");
    }
    pty.wait_for("captured nonpartial saved PRD", |s| {
        s.contains("PRD saved:") && s.contains("Now what?")
    });
    capture(&pty, &format!("{scenario}-saved-prd"));
    let session = super::session_dir(root.path());
    let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
    let attacks:Vec<(String,String)>=db.prepare("SELECT contest_id,json_extract(state_json,'$.state') FROM contests WHERE kind='blow_it_up' ORDER BY rowid").unwrap().query_map([],|row|Ok((row.get(0)?,row.get(1)?))).unwrap().collect::<Result<_,_>>().unwrap();
    if a_case {
        assert_eq!(
            attacks.len(),
            if exhausted { 2 } else { 3 },
            "exhaustion returns to a different fallback; otherwise fresh physical bindings get one changed attack"
        );
        assert!(
            attacks[..2].iter().all(|(_, state)| state == "FAILED")
                && (exhausted || attacks[2].1 == "COMPLETE"),
            "uncited A2 evidence must stay rejected until genuinely fresh physical bindings recover the step"
        );
        let requests: Vec<serde_json::Value> = server
            .chat_bodies()
            .into_iter()
            .filter_map(|body| {
                let prompt = body["messages"].as_array()?.get(1)?["content"].as_str()?;
                if !prompt.starts_with("Attack the supplied target") {
                    return None;
                }
                serde_json::Deserializer::from_str(prompt.split_once("Authorized input: ")?.1)
                    .into_iter::<serde_json::Value>()
                    .next()?
                    .ok()
            })
            .collect();
        assert!(requests.iter().any(|data| {
            data["target"]
                .as_str()
                .unwrap()
                .contains("[Context-sized extractive summary:")
        }));
        assert!(requests.iter().any(|data| {
            !data["target"]
                .as_str()
                .unwrap()
                .contains("[Context-sized extractive summary:")
        }));
        for (contest, _) in &attacks[..2] {
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM blow_it_up_ballots WHERE stage='attack' AND contest_id=?",
                    [contest],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
                0,
                "no invented captured evidence may be accepted just to advance the chain"
            );
        }
        if !exhausted {
            let fresh:i64=db.query_row("SELECT COUNT(*) FROM work WHERE kind='blow_it_up.attack' AND contest_id=? AND status='completed' AND json_extract(scheduling_meta,'$.binding.model') NOT IN ('fixture/member0','fixture/member1','fixture/member2')",[&attacks[2].0],|row|row.get(0)).unwrap();
            assert!(
                fresh >= 2,
                "recovery must really use at least two fresh physical attackers"
            );
        }
    } else {
        assert_eq!(attacks.len(), 1);
        assert_eq!(
            attacks[0].1,
            if scenario == "demo-captured-partial" {
                "FAILED"
            } else {
                "COMPLETE"
            }
        );
        let accepted: i64 = db
            .query_row(
                "SELECT COUNT(*) FROM blow_it_up_ballots WHERE stage='attack'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(
            accepted,
            if scenario == "demo-captured-partial" {
                1
            } else {
                2
            }
        );
        let patch_prompts = server
            .chat_bodies()
            .into_iter()
            .filter_map(|body| {
                body["messages"].as_array().and_then(|messages| {
                    messages
                        .iter()
                        .filter_map(|message| message["content"].as_str())
                        .find(|text| {
                            text.starts_with(
                                "Rewrite the current best plan against every unresolved finding.",
                            )
                        })
                        .map(str::to_owned)
                })
            })
            .collect::<Vec<_>>();
        assert!(!patch_prompts.is_empty());
        assert!(
            patch_prompts
                .iter()
                .all(|prompt| prompt.contains("Saved evidence ")),
            "the real accepted captured findings must reach Patch"
        );
    }
    assert_eq!(db.query_row("SELECT COUNT(*) FROM contests WHERE kind='bass_ackwards_prd' AND json_extract(state_json,'$.state')='COMPLETE'",[],|row|row.get::<_,i64>(0)).unwrap(),1);
    assert_eq!(db.query_row("SELECT COALESCE(SUM(spent_micros),0)+COALESCE(SUM(reserved_micros),0) FROM spend_daily",[],|row|row.get::<_,i64>(0)).unwrap(),0);
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(session.join("plan-chains.json")).unwrap()).unwrap();
    let saved = manifest["result"]["saved"]["path"].as_str().unwrap();
    assert!(!saved.contains("partial-prd"));
    assert!(
        std::fs::read_to_string(saved)
            .unwrap()
            .contains("## Requirements")
    );
    pty.send(b"\r");
    pty.wait_for("captured PRD reader", |s| {
        s.contains("Enter/q: room") && !s.contains("Now what?")
    });
    pty.send(b"\r");
    pty.wait_for("captured normal next step", |s| {
        s.contains("What are you here to do?") || s.contains("Switch to expert mode?")
    });
    if pty.contents().contains("Switch to expert mode?") {
        pty.send(b"\r");
        pty.wait_for("captured guided room restored", |s| {
            s.contains("What are you here to do?")
        });
    }
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit().exit_code(), 0);
    assert_restored(&pty);
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn captured_a_failed_attack_and_shorter_retry_choose_distinct_fallback_then_save_prd_enter_only()
 {
    if pty_deadline::run_test(
        "guided_pty::captured_a_failed_attack_and_shorter_retry_choose_distinct_fallback_then_save_prd_enter_only",
    ) {
        return;
    }
    run_captured_demo_attack_chain("demo-captured-a").await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn captured_b_markdown_evidence_completes_saved_prd_enter_only() {
    if pty_deadline::run_test(
        "guided_pty::captured_b_markdown_evidence_completes_saved_prd_enter_only",
    ) {
        return;
    }
    run_captured_demo_attack_chain("demo-captured-b").await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn captured_partial_findings_continue_through_patch_to_saved_prd_enter_only() {
    if pty_deadline::run_test(
        "guided_pty::captured_partial_findings_continue_through_patch_to_saved_prd_enter_only",
    ) {
        return;
    }
    run_captured_demo_attack_chain("demo-captured-partial").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn exhausted_attack_zero_fresh_models_returns_to_saved_fallback_and_finishes_prd_enter_only()
{
    if pty_deadline::run_test(
        "guided_pty::exhausted_attack_zero_fresh_models_returns_to_saved_fallback_and_finishes_prd_enter_only",
    ) {
        return;
    }
    run_captured_demo_attack_chain("demo-captured-a-exhausted-zero").await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn exhausted_attack_two_fresh_models_returns_to_saved_fallback_and_finishes_prd_enter_only() {
    if pty_deadline::run_test(
        "guided_pty::exhausted_attack_two_fresh_models_returns_to_saved_fallback_and_finishes_prd_enter_only",
    ) {
        return;
    }
    run_captured_demo_attack_chain("demo-captured-a-exhausted-two").await;
}
