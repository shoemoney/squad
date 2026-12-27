//! Offline acceptance for Phase 8: production MCP gates with a synthetic child.
use super::*;
use crate::{
    cli_seats::{self, CliKind, Pin, fakecli, workspace},
    config,
    engine::cli_test_support::{OfflineServer, Reply, full_prd, price_entry},
    money::Ledger,
};
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

async fn fixture(mode: &str, allow: bool) -> (tempfile::TempDir, OfflineServer, Backend) {
    let t = workspace::test_dir();
    let server = OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    // Cheap format repair makes the all-CLI remainder strictly below the baseline.
    server.set_listing(json!({"data":[price_entry("vendor/own","0.000001","0.000004"),price_entry("vendor/repair","0.00000001","0.00000004")]}));
    let bin = fakecli::write(&t.path().join("fixture"), &format!("muse-{mode}"));
    let interp = fakecli::interpreter();
    let mut env = fakecli::env(t.path());
    let muse_home = std::path::PathBuf::from(&env["HOME"]).join(".config/muse");
    std::fs::create_dir_all(&muse_home).unwrap();
    std::fs::write(
        muse_home.join("auth.json"),
        r#"{"providers":{"meta":{"mechanism":"oauth","access_token":"synthetic"}}}"#,
    )
    .unwrap();
    env.insert("OPENROUTER_API_KEY".into(), "synthetic-key".into());
    let mut cfg = config::from_entries(&[], &env, None).unwrap();
    cfg.base_url = server.base_url.clone();
    cfg.members = ["a", "b"]
        .into_iter()
        .map(|nick| config::Member {
            nick: nick.into(),
            model: "vendor/own".into(),
        })
        .collect();
    cfg.leader = "vendor/own".into();
    cfg.format_model = "vendor/repair".into();
    cfg.fallback_models.clear();
    cfg.cli.fake = true;
    cfg.cli.fake_env = env;
    cfg.cli.token_limits.insert(CliKind::Muse, 1_000_000);
    cfg.cli.pins.insert(
        CliKind::Muse,
        Pin {
            bin: bin.clone(),
            sha256: cli_seats::detect::hash(&bin).unwrap(),
            version: "synthetic-1".into(),
            runtime_sha256: cli_seats::detect::runtime_hash(CliKind::Muse, &bin),
            interp: Some(interp.clone()),
            interp_sha256: cli_seats::detect::hash(&interp),
        },
    );
    for seat in [
        "member:a",
        "member:b",
        "leader",
        "debate_a",
        "debate_b",
        "debate_judge",
    ] {
        cfg.seats.insert(seat.into(), CliKind::Muse);
    }
    std::fs::write(t.path().join("fixture/answer"), full_prd("Synthetic", 2600)).unwrap();
    let backend = Backend::new(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(Ledger::in_memory())),
        Options {
            allow_cli: allow,
            allow_self_confirm: true,
            tuning: crate::engine::Tuning {
                retry_wait: Duration::ZERO,
            },
            ..Options::default()
        },
    )
    .unwrap();
    (t, server, backend)
}
fn args() -> Value {
    json!({"idea":"A scheduling app","blow_it_up":false,"use_cli_seats":true,"max_usd":100})
}
async fn quote(b: &Backend, args: Value) -> Value {
    tokio::time::timeout(
        Duration::from_secs(20),
        b.quote(crate::mcp::types::QuoteArgs {
            tool: Tool::PlanIdea.name().into(),
            args,
        }),
    )
    .await
    .unwrap()
    .unwrap()
}
async fn terminal(run: &Arc<crate::mcp::runs::RunHandle>) {
    tokio::time::timeout(Duration::from_secs(30), async {
        let mut tick = run.subscribe();
        while !run.is_terminal() {
            tick.changed().await.unwrap();
        }
    })
    .await
    .unwrap();
}
#[tokio::test]
async fn missing_required_gate_routes_openrouter_and_all_three_run_fake_cli() {
    for missing in ["server", "call", "ceiling", "none"] {
        let (t, server, b) = fixture("ok", missing != "server").await;
        let mut a = args();
        if missing == "call" {
            a["use_cli_seats"] = json!(false);
        }
        if missing == "ceiling" {
            a.as_object_mut().unwrap().remove("max_usd");
        }
        let q = quote(&b, a.clone()).await;
        assert_eq!(
            q["cliSeats"].as_array().map_or(0, Vec::len),
            if matches!(missing, "none" | "ceiling") {
                3
            } else {
                0
            }
        );
        assert!(
            !t.path().join("fixture/spawns").exists(),
            "quote cannot spend plan quota"
        );
        server.behave("vendor/own", Reply::Text(full_prd("Paid", 2600)), 0, None);
        if missing != "none" {
            let (view, run) = b.start(Tool::PlanIdea, a.clone()).await.unwrap();
            if missing == "ceiling" {
                assert!(run.is_none());
                assert_eq!(view["started"], false);
            } else {
                let run = run.unwrap();
                terminal(&run).await;
                assert_eq!(run.status().word(), "completed");
                assert!(server.chat_requests("vendor/own") > 0);
            }
            assert!(!t.path().join("fixture/spawns").exists());
        }
        if missing == "none" {
            let notes = q["notes"].to_string();
            assert_eq!(
                notes.matches(crate::cli_seats::prove::MUSE_CONSENT).count(),
                1
            );
            assert_eq!(notes.matches("on your plans").count(), 1);
            assert!(notes.contains("3 seats on your plans"), "{notes}");
            assert!(q["counterfactualUsd"].as_f64().unwrap() > 0.0);
            let (_, run) = b.start(Tool::PlanIdea, a).await.unwrap();
            let run = run.unwrap();
            terminal(&run).await;
            assert_eq!(
                run.status().word(),
                "completed",
                "{:?}",
                run.status_json(false)
            );
            assert!(t.path().join("fixture/spawns").exists());
            assert_eq!(server.chat_requests("vendor/own"), 0);
        }
        b.shutdown().await;
    }
}
#[tokio::test]
async fn max_usd_below_remainder_refuses_above_remainder_below_baseline_starts() {
    let (_t, server, mut b) = fixture("ok", true).await;
    // One cheap writer without a seat is what is left to pay for.
    b.cfg.seats.remove("member:b");
    b.cfg.members[1].model = "vendor/repair".into();
    server.behave(
        "vendor/repair",
        Reply::Text(full_prd("Paid", 2600)),
        0,
        None,
    );
    let q = quote(&b, args()).await;
    let remainder = q["worstCaseUsd"].as_f64().unwrap();
    let baseline = q["counterfactualUsd"].as_f64().unwrap();
    assert!(remainder > 0.0 && remainder < baseline, "{q}");
    let mut a = args();
    a["max_usd"] = json!(remainder / 2.0);
    assert_eq!(
        b.start(Tool::PlanIdea, a.clone()).await.err().unwrap().code,
        "OVER_MAX_USD"
    );
    a["max_usd"] = json!((remainder + baseline) / 2.0);
    let (_, run) = b.start(Tool::PlanIdea, a).await.unwrap();
    assert!(run.is_some());
    let run = run.unwrap();
    terminal(&run).await;
    assert_eq!(
        run.status().word(),
        "completed",
        "{:?}",
        run.status_json(false)
    );
}
#[tokio::test]
async fn changed_seat_map_or_pin_invalidates_receipt() {
    for pin in [false, true] {
        let (t, _server, mut b) = fixture("ok", true).await;
        let mut a = args();
        let q = quote(&b, a.clone()).await;
        a["receipt_id"] = q["receiptId"].clone();
        if pin {
            std::fs::write(t.path().join("fixture/fake-cli.py"), "replaced binary").unwrap();
        } else {
            b.cfg.seats.remove("member:a");
            // Hold the approved price above either plan, so only the map can invalidate it.
            lock(&b.receipts)
                .get_mut(q["receiptId"].as_str().unwrap())
                .unwrap()
                .worst = u64::MAX;
        }
        let e = b.start(Tool::PlanIdea, a).await.err().unwrap();
        assert_eq!(e.code, "RECEIPT_INVALID");
        assert!(e.message.contains("different arguments"), "{}", e.message);
        assert!(!e.message.contains("price rose"));
    }
}
#[tokio::test]
async fn unconfirmed_binary_returns_cli_unhealthy_with_next() {
    let (t, _server, mut b) = fixture("ok", true).await;
    b.cfg.cli.pins.clear();
    let seats = config::seats_file(&b.cfg.cli.fake_env).unwrap();
    std::fs::create_dir_all(seats.parent().unwrap()).unwrap();
    std::fs::write(&seats, "# operator settings\nSQUAD_SEAT_A=muse\n").unwrap();
    let before = std::fs::read(&seats).unwrap();
    let e = b
        .quote(crate::mcp::types::QuoteArgs {
            tool: Tool::PlanIdea.name().into(),
            args: args(),
        })
        .await
        .err()
        .unwrap();
    assert_eq!(e.code, "CLI_UNHEALTHY");
    assert!(e.message.contains("Next:"));
    assert_eq!(std::fs::read(&seats).unwrap(), before);
    assert!(!t.path().join("fixture/spawns").exists());
}
#[tokio::test]
async fn quota_without_fallback_consent_fails_and_saves_files() {
    let (_t, server, b) = fixture("quota", true).await;
    let (_, run) = b.start(Tool::PlanIdea, args()).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    assert_eq!(run.status().word(), "failed");
    let status = run.status_json(false);
    assert!(
        status["error"].as_str().unwrap().contains("CLI_QUOTA"),
        "{status}"
    );
    let folder = status["folder"].as_str().expect("failed run folder");
    assert!(std::path::Path::new(folder).join("run.json").is_file());
    assert_eq!(server.chat_requests("vendor/own"), 0);
}
#[test]
fn cli_errors_have_next_lines() {
    for code in ["CLI_NOT_ALLOWED", "CLI_CONSENT_REQUIRED"] {
        assert!(McpError::new(code, "test").message.contains("Next:"));
    }
}

#[tokio::test]
async fn explicit_fallback_is_priced_and_does_not_grant_the_next_call_consent() {
    let (t, server, mut b) = fixture("quota", true).await;
    b.cfg.cli.daily_max_calls = 3;
    server.behave(
        "vendor/own",
        Reply::Text(full_prd("Paid recovery", 2600)),
        0,
        None,
    );
    let mut a = args();
    a["allow_openrouter_fallback"] = json!(true);
    let paid = quote(&b, a.clone()).await;
    let fail = quote(&b, args()).await;
    assert!(paid["worstCaseUsd"].as_f64().unwrap() > fail["worstCaseUsd"].as_f64().unwrap());
    let (_, run) = b.start(Tool::PlanIdea, a).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    assert_eq!(
        run.status().word(),
        "completed",
        "{:?}",
        run.status_json(false)
    );
    assert!(server.chat_requests("vendor/own") > 0);
    let paid_calls = server.chat_requests("vendor/own");
    let spawns = std::fs::read_to_string(t.path().join("fixture/spawns")).unwrap();
    let (_, run) = b.start(Tool::PlanIdea, args()).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    assert_eq!(run.status().word(), "failed");
    assert!(
        run.status_json(false)["error"]
            .as_str()
            .unwrap()
            .contains("CLI_QUOTA")
    );
    assert_eq!(server.chat_requests("vendor/own"), paid_calls);
    assert_eq!(
        std::fs::read_to_string(t.path().join("fixture/spawns")).unwrap(),
        spawns
    );
}

#[tokio::test]
async fn unconfirmed_leader_only_is_cli_unhealthy() {
    let (_t, _server, mut b) = fixture("ok", true).await;
    b.cfg.seats.retain(|seat, _| seat == "leader");
    b.cfg.cli.pins.clear();
    let e = b
        .quote(crate::mcp::types::QuoteArgs {
            tool: Tool::PlanIdea.name().into(),
            args: args(),
        })
        .await
        .err()
        .unwrap();
    assert_eq!(e.code, "CLI_UNHEALTHY");
    assert!(e.message.contains("Next:"));
}

#[tokio::test]
async fn consented_mcp_debate_runs_turns_judge_and_summary_without_paid_calls() {
    let (_t, server, b) = fixture("ok", true).await;
    let a = json!({"question":"Tabs or spaces?","model_a":"vendor/own","model_b":"vendor/repair","judge":"vendor/own","rounds":1,"summarize":true,"use_cli_seats":true,"max_usd":1});
    let q = b
        .quote(crate::mcp::types::QuoteArgs {
            tool: Tool::Debate.name().into(),
            args: a.clone(),
        })
        .await
        .unwrap();
    assert_eq!(q["cliSeats"].as_array().map_or(0, Vec::len), 4);
    let (_, run) = b.start(Tool::Debate, a).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    assert_eq!(
        run.status().word(),
        "completed",
        "{:?}",
        run.status_json(false)
    );
    assert!(run.status_json(false)["folder"].as_str().is_some());
    assert_eq!(server.chat_requests("vendor/own"), 0);
    assert_eq!(server.chat_requests("vendor/repair"), 0);
}

#[tokio::test]
async fn roster_hides_operator_seats_unless_stdio_cli_is_enabled() {
    for allow in [false, true] {
        let (_t, _server, b) = fixture("ok", allow).await;
        let roster = b.roster().await.unwrap();
        if !allow {
            assert!(roster.get("cliAllowed").is_none());
            assert!(roster.get("cliSeats").is_none());
            continue;
        }
        assert_eq!(roster["cliAllowed"], json!(allow));
        assert_eq!(
            roster["cliSeats"].as_array().unwrap().len(),
            if allow { 6 } else { 0 }
        );
    }
}

#[tokio::test]
async fn operator_off_returns_cli_not_allowed() {
    let (_t, _server, mut b) = fixture("ok", true).await;
    b.cfg.cli.off = true;
    let e = b.start(Tool::PlanIdea, args()).await.err().unwrap();
    assert_eq!(e.code, "CLI_NOT_ALLOWED");
    assert!(e.message.contains("Next:"));
    assert!(!e.message.contains("restart"));
}
#[tokio::test]
async fn leader_integrity_passes_but_size_refusal_keeps_cli_code() {
    let (t, server, mut b) = fixture("ok", true).await;
    b.cfg.seats.retain(|s, _| s == "leader");
    b.cfg.cli.token_limits.insert(CliKind::Muse, 1);
    let e = b.start(Tool::PlanIdea, args()).await.err().unwrap();
    assert_eq!(e.code, "CLI_PROMPT_TOO_BIG");
    assert!(e.message.contains("Next:"));
    assert_eq!(server.chat_requests("vendor/own"), 0);
    assert!(!t.path().join("fixture/spawns").exists());
}

/// A repository too big for a seat of 60,000 tokens, with a small part that fits.
fn big_repo(root: &std::path::Path) {
    let line = "fn one_more_line_of_source_code() {}\n";
    for (path, kb) in [
        ("big/one.rs", 160),
        ("big/two.rs", 150),
        ("small/ok.rs", 30),
    ] {
        let file = root.join("repo").join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, line.repeat(kb * 1024 / line.len())).unwrap();
    }
}
async fn refused(b: &Backend, tool: Tool, args: Value) -> McpError {
    let quote = b.quote(crate::mcp::types::QuoteArgs {
        tool: tool.name().into(),
        args,
    });
    tokio::time::timeout(Duration::from_secs(20), quote)
        .await
        .unwrap()
        .expect_err("the job is too big")
}
fn code_args(tool: Tool) -> Value {
    let mut a = json!({"repo_path":"repo","blow_it_up":false,"use_cli_seats":true,"max_usd":100});
    if tool == Tool::PlanFeature {
        a["feature"] = json!("Weekly email digests");
    }
    a
}

#[tokio::test]
async fn code_too_big_for_the_plans_says_the_sizes_and_a_focus_that_fits() {
    let (t, server, mut b) = fixture("ok", true).await;
    big_repo(t.path());
    b.cfg.cli.token_limits.insert(CliKind::Muse, 60_000);
    for tool in [Tool::CodeReview, Tool::PlanFeature] {
        let e = refused(&b, tool, code_args(tool)).await;
        assert_eq!(e.code, "CLI_PROMPT_TOO_BIG", "{}", e.message);
        let data = e.data.clone().unwrap();
        assert_eq!(data["size"]["kb"], 340, "{data}");
        let room = data["room"]["kb"].as_u64().unwrap();
        assert!((100..200).contains(&room), "{data}");
        assert!(data["room"]["tokens"].as_u64().unwrap() < 60_000);
        assert_eq!(data["seat"]["kind"], CliKind::Muse.bin_name());
        assert_eq!(data["largest"][0], json!({"path":"big/","kb":310}));
        assert_eq!(data["suggestedFocus"], json!(["small/"]), "{data}");
        for words in [
            "The code is about 340 KB (",
            &format!("takes about {room} KB ("),
            "the smallest seat, a (muse),",
            &format!("pass focus with files or folders up to about {room} KB in all"),
        ] {
            assert!(e.message.contains(words), "{words}: {}", e.message);
        }
        assert!(!e.message.contains("bytes"), "{}", e.message);
        assert!(!e.message.contains("idea"), "{}", e.message);
        assert!(e.message.len() + data.to_string().len() < 3000);

        let mut focused = code_args(tool);
        focused["focus"] = data["suggestedFocus"].clone();
        let q = b
            .quote(crate::mcp::types::QuoteArgs {
                tool: tool.name().into(),
                args: focused,
            })
            .await;
        assert!(q.is_ok(), "{}", q.unwrap_err().message);
    }
    assert_eq!(server.chat_requests("vendor/own"), 0);
}

#[tokio::test]
async fn an_idea_or_question_too_big_for_the_plans_asks_for_a_shorter_one() {
    let (_t, _server, mut b) = fixture("ok", true).await;
    b.cfg.cli.token_limits.insert(CliKind::Muse, 8_000);
    let long = "a scheduling app for a very busy clinic ".repeat(500);
    for (tool, a, noun) in [
        (
            Tool::PlanIdea,
            json!({"idea":long,"blow_it_up":false,"use_cli_seats":true,"max_usd":100}),
            "idea",
        ),
        (
            Tool::Debate,
            json!({"question":long,"rounds":1,"use_cli_seats":true,"max_usd":100}),
            "question",
        ),
    ] {
        let e = refused(&b, tool, a).await;
        assert_eq!(e.code, "CLI_PROMPT_TOO_BIG", "{}", e.message);
        assert!(
            e.message.contains(&format!("send a shorter {noun}")),
            "{}",
            e.message
        );
        assert!(
            e.message.contains(&format!("The {noun} is about 20 KB (")),
            "{}",
            e.message
        );
        assert!(!e.message.contains("focus"), "{}", e.message);
        assert!(e.data.unwrap()["room"]["tokens"].is_u64());
    }
}

#[tokio::test]
async fn one_seat_too_small_and_another_unusable_are_both_named() {
    let (t, _server, mut b) = fixture("ok", true).await;
    big_repo(t.path());
    b.cfg.cli.token_limits.insert(CliKind::Muse, 60_000);
    // No confirmed binary for this one.
    b.cfg.seats.insert("member:b".into(), CliKind::Claude);
    let e = refused(&b, Tool::CodeReview, code_args(Tool::CodeReview)).await;
    assert_eq!(e.code, "CLI_UNHEALTHY", "{}", e.message);
    assert!(e.message.contains("(claude): "), "{}", e.message);
    assert!(
        e.message.contains("prompt exceeds CLI limits"),
        "{}",
        e.message
    );
    assert!(e.message.contains("takes about"), "{}", e.message);
    assert_eq!(e.message.matches("Next:").count(), 1, "{}", e.message);
    assert_eq!(e.data.unwrap()["size"]["kb"], 340);
}
#[tokio::test]
async fn muse_notices_in_quote_and_start_for_debate_summary_and_leader() {
    for role in ["debate", "summary", "leader"] {
        let (t, server, mut b) = fixture("ok", true).await;
        if role != "debate" {
            b.cfg.seats.retain(|s, _| s == "leader");
        }
        let (tool, a) = if role == "leader" {
            (Tool::PlanIdea, args())
        } else {
            (
                Tool::Debate,
                json!({"question":"Tabs or spaces?","model_a":"vendor/own","model_b":"vendor/repair","judge":"vendor/own","rounds":1,"summarize":true,"use_cli_seats":true,"max_usd":1}),
            )
        };
        let q = b
            .quote(crate::mcp::types::QuoteArgs {
                tool: tool.name().into(),
                args: a.clone(),
            })
            .await
            .unwrap();
        assert!(
            q.to_string()
                .contains(crate::cli_seats::prove::MUSE_CONSENT),
            "{q}"
        );
        assert!(!t.path().join("fixture/spawns").exists());
        assert_eq!(server.chat_requests("vendor/own"), 0);
        assert_eq!(
            q["notes"]
                .to_string()
                .matches(crate::cli_seats::prove::MUSE_CONSENT)
                .count(),
            1
        );
        assert_eq!(q["notes"].to_string().matches("on your plans").count(), 1);
        server.behave(
            "vendor/own",
            Reply::Text(full_prd("Paid writer", 2600)),
            0,
            None,
        );
        let (view, run) = b.start(tool, a).await.unwrap();
        assert!(
            view.to_string()
                .contains(crate::cli_seats::prove::MUSE_CONSENT),
            "{view}"
        );
        let run = run.unwrap();
        terminal(&run).await;
        assert!(
            t.path().join("fixture/spawns").exists(),
            "run must reach dispatch"
        );
        assert_eq!(
            run.status().word(),
            "completed",
            "{:?}",
            run.status_json(false)
        );
        if role == "debate" {
            let result = run.result_value().unwrap();
            assert_eq!(result["judge"], "cli:muse");
            assert_eq!(result["costUsd"], 0.0);
            assert_eq!(server.chat_requests("vendor/own"), 0);
            let log = result["logText"].as_str().unwrap();
            let parsed = crate::debate::rules::parse_log(log).unwrap();
            assert_eq!(parsed.transcript.len(), 2);
            assert!(
                parsed
                    .transcript
                    .iter()
                    .all(|turn| turn.backend.as_deref() == Some("cli:muse")),
                "{log}"
            );
            assert!(
                log.lines()
                    .any(|line| line.starts_with("- Judge:") && line.contains("`cli:muse`")),
                "{log}"
            );
        }
        if role == "debate" || role == "leader" {
            // Writers use OpenRouter for leader-only, while a full CLI debate uses none.
            assert_eq!(server.chat_requests("vendor/repair"), 0);
        }
        b.shutdown().await;
    }
}
#[tokio::test]
async fn cancelling_live_mcp_cli_reaps_process() {
    let (t, _server, b) = fixture("hang", true).await;
    let (_, run) = b.start(Tool::PlanIdea, args()).await.unwrap();
    let run = run.unwrap();
    let path = t.path().join("fixture/assert.json");
    tokio::time::timeout(Duration::from_secs(10), async {
        while !path.exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    let record: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let pid = record["pid"].as_i64().unwrap() as i32;
    run.request_cancel();
    terminal(&run).await;
    b.shutdown().await;
    assert!(
        !std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .status()
            .unwrap()
            .success()
    );
}
#[tokio::test]
async fn writer_only_stage_refusal_has_mcp_recovery() {
    let kind = CliKind::Gemini;
    let (_t, _server, mut b) = fixture("ok", true).await;
    b.cfg.seats.clear();
    b.cfg.seats.insert("member:a".into(), kind);
    let bin = fakecli::write(&_t.path().join("writer"), "gemini-ok");
    let mut pin = b.cfg.cli.pins[&CliKind::Muse].clone();
    pin.bin = bin.clone();
    pin.sha256 = cli_seats::detect::hash(&bin).unwrap();
    pin.runtime_sha256 = cli_seats::detect::runtime_hash(kind, &bin);
    b.cfg.cli.pins.insert(kind, pin);
    b.cfg.cli.token_limits.insert(kind, 1_000_000);
    let mut a = args();
    a["blow_it_up"] = json!(true);
    let e = b.start(Tool::PlanIdea, a).await.err().unwrap();
    assert_eq!(e.code, "CLI_UNHEALTHY");
    assert!(e.message.contains("blow_it_up: false"), "{}", e.message);
    assert_eq!(e.message.matches("Next:").count(), 1);
    for unwanted in ["Back", "recommended", "doctor", "1."] {
        assert!(!e.message.contains(unwanted), "{}", e.message);
    }
}

#[tokio::test]
async fn default_wire_matches_normalized_no_seat_baseline() {
    let (_t, _server, b) = fixture("ok", false).await;
    let (_t2, _server2, mut baseline) = fixture("ok", false).await;
    baseline.cfg.seats.clear();
    baseline.cfg.cli.pins.clear();
    fn normalize(mut v: Value) -> Value {
        for key in ["receiptId", "allowedPaths", "runId"] {
            v.as_object_mut().unwrap().remove(key);
        }
        v
    }
    let a = json!({"idea":"A scheduling app","blow_it_up":false});
    let q = quote(&b, a.clone()).await;
    assert!(q.get("cliSeats").is_none());
    assert!(q.get("counterfactualUsd").is_none());
    assert_eq!(normalize(q), normalize(quote(&baseline, a.clone()).await));
    let roster = b.roster().await.unwrap();
    assert!(roster.get("cliSeats").is_none());
    assert!(roster.get("cliAllowed").is_none());
    assert_eq!(
        normalize(roster),
        normalize(baseline.roster().await.unwrap())
    );
    let (view, run) = b.start(Tool::PlanIdea, a.clone()).await.unwrap();
    let (old, old_run) = baseline.start(Tool::PlanIdea, a).await.unwrap();
    assert!(run.is_none() && old_run.is_none());
    assert!(view.get("cliSeats").is_none());
    assert!(view.get("counterfactualUsd").is_none());
    assert_eq!(normalize(view), normalize(old));
    for server in [&_server, &_server2] {
        server.behave(
            "vendor/own",
            Reply::Text(full_prd("Paid baseline", 2600)),
            0,
            None,
        );
    }
    let a = json!({"idea":"A scheduling app","blow_it_up":false,"max_usd":100});
    let (view, run) = b.start(Tool::PlanIdea, a.clone()).await.unwrap();
    let (old, old_run) = baseline.start(Tool::PlanIdea, a).await.unwrap();
    assert_eq!(normalize(view), normalize(old));
    for run in [run.unwrap(), old_run.unwrap()] {
        terminal(&run).await;
        assert_eq!(run.status().word(), "completed");
    }
}
#[test]
fn quota_guidance_distinguishes_own_cap_from_plan_quota() {
    use crate::cli_seats::health::CliOutcome;
    for (outcome, wanted, absent) in [
        (
            CliOutcome::CallCap,
            "Squad daily CLI call cap",
            "wait for plan quota",
        ),
        (CliOutcome::Quota, "Vendor plan quota", "raise the daily"),
    ] {
        let e = Backend::seat_error(&[engine::SeatProblem {
            who: "a".into(),
            seat: "member:a".into(),
            kind: CliKind::Muse,
            openrouter_model: "vendor/own".into(),
            leader_capacity_writers: None,
            during_run: false,
            out_of_credits: false,
            proof: false,
            candidate: None,
            outcome,
            detail: "test".into(),
        }]);
        assert_eq!(e.code, "CLI_QUOTA");
        assert!(e.message.contains(wanted), "{}", e.message);
        assert!(!e.message.contains(absent));
    }
}

#[tokio::test]
async fn debate_missing_gates_start_paid_or_quote_only_without_cli() {
    for missing in ["server", "call", "ceiling", "default"] {
        let (t, server, b) = fixture("ok", missing != "server").await;
        for model in ["vendor/own", "vendor/repair"] {
            server.behave(model, Reply::Text("A reasoned answer.".into()), 0, None);
        }
        let mut a = json!({"question":"Tabs or spaces?","model_a":"vendor/own","model_b":"vendor/repair","judge":"vendor/own","rounds":1,"summarize":false,"use_cli_seats":true,"max_usd":1});
        if missing == "call" {
            a["use_cli_seats"] = json!(false);
        }
        if missing == "ceiling" {
            a.as_object_mut().unwrap().remove("max_usd");
        }
        if missing == "default" {
            a.as_object_mut().unwrap().remove("use_cli_seats");
            a.as_object_mut()
                .unwrap()
                .remove("allow_openrouter_fallback");
        }
        let (view, run) = b.start(Tool::Debate, a).await.unwrap();
        if missing == "ceiling" {
            assert!(run.is_none());
            assert_eq!(view["started"], false);
        } else {
            let run = run.unwrap();
            terminal(&run).await;
            assert_eq!(
                run.status().word(),
                "completed",
                "{:?}",
                run.status_json(false)
            );
            assert!(server.chat_requests("vendor/own") > 0);
        }
        assert!(!t.path().join("fixture/spawns").exists());
        b.shutdown().await;
    }
}

#[tokio::test]
async fn design_consent_ignores_unpinned_or_pinned_muse_leader() {
    use std::os::unix::fs::PermissionsExt;
    let (t, server, mut b) = fixture("ok", true).await;
    let chrome = t.path().join("chrome");
    std::fs::write(
        &chrome,
        r#"#!/bin/bash
for a in "$@"; do case "$a" in --screenshot=*) f="${a#--screenshot=}";; esac; done
printf '\x89PNG\r\n\x1a\n' > "$f"
head -c 400 /dev/zero >> "$f"
"#,
    )
    .unwrap();
    std::fs::set_permissions(&chrome, std::fs::Permissions::from_mode(0o755)).unwrap();
    b.cfg.chrome = Some(chrome.display().to_string());
    let mut listing = json!({"data":[price_entry("vendor/own","0.000001","0.000004"),price_entry("vendor/repair","0.00000001","0.00000004")]});
    for entry in listing["data"].as_array_mut().unwrap() {
        entry["architecture"] = json!({"input_modalities":["text","image"]});
    }
    server.set_listing(listing);
    b.cfg.seats.retain(|s, _| s == "leader");
    let pin = b.cfg.cli.pins[&CliKind::Muse].clone();
    let mut baseline: Option<Value> = None;
    for pinned in [false, true] {
        if pinned {
            b.cfg.cli.pins.insert(CliKind::Muse, pin.clone());
        } else {
            b.cfg.cli.pins.clear();
        }
        for consent in [false, true] {
            let q = b.quote(crate::mcp::types::QuoteArgs { tool: Tool::DesignReview.name().into(), args: json!({"url":"localhost:3000","blow_it_up":false,"max_usd":100,"use_cli_seats":consent}) }).await.unwrap();
            assert_eq!(q["cliSeats"], json!([]), "{q}");
            assert!(
                !q.to_string()
                    .contains(crate::cli_seats::prove::MUSE_CONSENT)
            );
            assert_eq!(q["counterfactualUsd"], Value::Null);
            assert_eq!(
                q["notes"]
                    .to_string()
                    .contains("Design Review uses OpenRouter"),
                consent
            );
            if let Some(cost) = &baseline {
                assert_eq!(&q["worstCaseUsd"], cost);
            } else {
                baseline = Some(q["worstCaseUsd"].clone());
            }
        }
    }
    assert!(!t.path().join("fixture/spawns").exists());
    assert_eq!(server.chat_requests("vendor/own"), 0);
}

#[tokio::test]
async fn a_quote_without_max_usd_prices_the_plan_seats_and_a_start_still_needs_it() {
    let (t, server, b) = fixture("ok", true).await;
    let mut a = args();
    a.as_object_mut().unwrap().remove("max_usd");
    let q = quote(&b, a.clone()).await;
    assert_eq!(q["cliSeats"].as_array().unwrap().len(), 3, "{q}");
    assert_eq!(q["wouldStart"], false, "{q}");
    assert_eq!(q["startWith"]["max_usd"], 0.0, "{q}");
    assert_eq!(q["startWith"]["onlyMissingCeiling"], true, "{q}");
    assert_eq!(q["blockers"][0]["code"], "MAX_USD_REQUIRED", "{q}");
    let notes = q["notes"].to_string();
    assert!(!notes.contains("not priced"), "{notes}");

    // Without a ceiling a start still leaves the seats out and only quotes.
    let (view, run) = b.start(Tool::PlanIdea, a.clone()).await.unwrap();
    assert!(run.is_none(), "{view}");
    assert!(
        view["notes"]
            .to_string()
            .contains("not priced because max_usd is missing"),
        "{view}"
    );
    assert!(!t.path().join("fixture/spawns").exists());

    // The first quote's receipt covers the plan it priced.
    a["max_usd"] = q["startWith"]["max_usd"].clone();
    a["receipt_id"] = q["receiptId"].clone();
    let (_, run) = b.start(Tool::PlanIdea, a).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    assert_eq!(run.status().word(), "completed");
    assert_eq!(server.chat_requests("vendor/own"), 0);
}

#[tokio::test]
async fn receipt_binds_each_consent_toggle_in_both_directions() {
    for toggle in ["use_cli_seats", "allow_openrouter_fallback"] {
        for initial in [false, true] {
            let (t, server, b) = fixture("ok", true).await;
            let mut a = args();
            a[toggle] = json!(initial);
            let q = quote(&b, a.clone()).await;
            a["receipt_id"] = q["receiptId"].clone();
            a[toggle] = json!(!initial);
            assert_eq!(
                b.start(Tool::PlanIdea, a).await.err().unwrap().code,
                "RECEIPT_INVALID"
            );
            assert!(!t.path().join("fixture/spawns").exists());
            assert_eq!(server.chat_requests("vendor/own"), 0);
        }
    }
}

#[tokio::test]
async fn tool_schemas_expose_cli_args_only_with_server_consent() {
    for allow in [false, true] {
        let (_t, _server, b) = fixture("ok", allow).await;
        let mcp = crate::mcp::SquadMcp::new(Arc::new(b));
        for route in mcp.tool_router.map.values() {
            let name = route.attr.name.as_ref();
            if [
                "squad_plan_idea",
                "squad_plan_feature",
                "squad_code_review",
                "squad_design_review",
                "squad_debate",
            ]
            .contains(&name)
            {
                for arg in ["use_cli_seats", "allow_openrouter_fallback"] {
                    assert_eq!(
                        route.attr.input_schema["properties"].get(arg).is_some(),
                        allow,
                        "{name} {arg}"
                    );
                }
            }
        }
    }
}

#[test]
fn cli_failures_do_not_leak_interactive_recovery_lists() {
    for outcome in cli_seats::health::all_test_outcomes() {
        let e = Backend::seat_error(&[engine::SeatProblem {
            who: "a".into(),
            seat: "member:a".into(),
            kind: CliKind::Muse,
            openrouter_model: "vendor/own".into(),
            leader_capacity_writers: None,
            during_run: true,
            out_of_credits: false,
            proof: false,
            candidate: None,
            outcome,
            detail:
                "Refused. Next: 1. Keep OpenRouter (recommended); 2. Retry (recommended); 3. Back."
                    .into(),
        }]);
        assert_eq!(e.message.matches("Next:").count(), 1);
        assert!(e.message.contains("call squad_quote with"));
        for unwanted in ["Back", "recommended", "doctor", "1.", "2."] {
            assert!(!e.message.contains(unwanted), "{}", e.message);
        }
    }
    let e = McpError::from(super::CliError::ConsentRequired);
    assert_eq!(e.code, "CLI_CONSENT_REQUIRED");
    assert_eq!(e.message.matches("(recommended)").count(), 1);
    assert_eq!(e.message.matches("Next:").count(), 1);
    assert!(e.message.contains("allow_openrouter_fallback: true"));
}

#[tokio::test]
async fn missing_ceiling_without_effective_seats_keeps_receipt_valid() {
    for off in [false, true] {
        let (_t, server, mut b) = fixture("ok", true).await;
        if off {
            b.cfg.cli.off = true;
        } else {
            b.cfg.seats.clear();
        }
        let mut a = args();
        a.as_object_mut().unwrap().remove("max_usd");
        let q = quote(&b, a.clone()).await;
        assert!(!q["notes"].to_string().contains("max_usd is missing"));
        a["max_usd"] = json!(100);
        a["receipt_id"] = q["receiptId"].clone();
        if off {
            let initial = b
                .parse(Tool::PlanIdea, {
                    let mut initial = a.clone();
                    initial.as_object_mut().unwrap().remove("max_usd");
                    initial
                })
                .unwrap();
            let with_ceiling = b.parse(Tool::PlanIdea, a).unwrap();
            assert_eq!(
                b.fingerprint(&initial).await,
                b.fingerprint(&with_ceiling).await
            );
            continue; // Explicit consent remains an operator-off refusal.
        }
        server.behave("vendor/own", Reply::Text(full_prd("Paid", 2600)), 0, None);
        let (_, run) = b.start(Tool::PlanIdea, a).await.unwrap();
        terminal(&run.unwrap()).await;
    }
}

#[tokio::test]
async fn unrelated_installation_does_not_change_receipt() {
    let (t, _server, mut b) = fixture("ok", true).await;
    let mut a = args();
    let q = quote(&b, a.clone()).await;
    a["receipt_id"] = q["receiptId"].clone();
    let mut unrelated = b.cfg.cli.pins[&CliKind::Muse].clone();
    unrelated.bin = t.path().join("not-used");
    b.cfg.cli.pins.insert(CliKind::Claude, unrelated);
    let (_, run) = b.start(Tool::PlanIdea, a).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    assert_eq!(run.status().word(), "completed");
}

#[tokio::test]
async fn failing_debate_cli_uses_explicit_paid_fallback_and_records_it() {
    for mode in ["ok", "quota"] {
        let (t, server, mut b) = fixture(mode, true).await;
        // Keep the fixture argument inside the prepared paid transcript bound.
        std::fs::write(t.path().join("fixture/answer"), "A short CLI argument.").unwrap();
        b.cfg.seats.retain(|s, _| s == "debate_a");
        server.behave(
            "vendor/own",
            Reply::Text("A paid argument.".into()),
            0,
            None,
        );
        server.behave(
            "vendor/repair",
            Reply::Text("Another paid argument.".into()),
            0,
            None,
        );
        let a = json!({"question":"Tabs or spaces?","model_a":"vendor/own","model_b":"vendor/repair","judge":"vendor/own","rounds":1,"summarize":false,"use_cli_seats":true,"allow_openrouter_fallback":true,"max_usd":100});
        let (_, run) = b.start(Tool::Debate, a).await.unwrap();
        let run = run.unwrap();
        terminal(&run).await;
        assert_eq!(
            run.status().word(),
            "completed",
            "{:?}",
            run.status_json(false)
        );
        assert!(server.chat_requests("vendor/own") > 0);
        let result = run.result_value().unwrap();
        assert_eq!(result["judge"], "vendor/own");
        let parsed = crate::debate::rules::parse_log(result["logText"].as_str().unwrap()).unwrap();
        assert_eq!(parsed.transcript.len(), 2);
        assert_eq!(
            parsed.transcript[0].backend.as_deref(),
            Some(if mode == "ok" {
                "cli:muse"
            } else {
                "vendor/own"
            })
        );
        assert_eq!(
            parsed.transcript[1].backend.as_deref(),
            Some("vendor/repair")
        );
    }
}

#[tokio::test]
async fn debate_without_server_cli_consent_has_identical_wire_and_log() {
    let (_t, server, configured) = fixture("ok", false).await;
    let (_t2, server2, mut baseline) = fixture("ok", false).await;
    baseline.cfg.seats.clear();
    baseline.cfg.cli.pins.clear();
    fn normalize(mut v: Value) -> Value {
        for key in ["receiptId", "allowedPaths", "runId", "folder", "logPath"] {
            v.as_object_mut().unwrap().remove(key);
        }
        v
    }
    let a = json!({"question":"Tabs or spaces?","model_a":"vendor/own","model_b":"vendor/repair","judge":"vendor/own","rounds":1,"summarize":false,"max_usd":100});
    let mut quotes = Vec::new();
    let mut starts = Vec::new();
    let mut results = Vec::new();
    for (b, mock) in [(&configured, &server), (&baseline, &server2)] {
        for model in ["vendor/own", "vendor/repair"] {
            mock.behave(model, Reply::Text("A paid argument.".into()), 0, None);
        }
        let q = b
            .quote(crate::mcp::types::QuoteArgs {
                tool: Tool::Debate.name().into(),
                args: a.clone(),
            })
            .await
            .unwrap();
        assert!(q.get("cliSeats").is_none());
        quotes.push(normalize(q));
        let (view, run) = b.start(Tool::Debate, a.clone()).await.unwrap();
        starts.push(normalize(view));
        let run = run.unwrap();
        terminal(&run).await;
        assert_eq!(run.status().word(), "completed");
        let result = run.result_value().unwrap();
        let parsed = crate::debate::rules::parse_log(result["logText"].as_str().unwrap()).unwrap();
        assert!(parsed.transcript.iter().all(|t| t.backend.is_none()));
        results.push(normalize(result));
    }
    assert_eq!(quotes[0], quotes[1]);
    assert_eq!(starts[0], starts[1]);
    assert_eq!(results[0], results[1]);
}

#[tokio::test]
async fn whole_prd_quote_merges_stage_counterfactual_and_saving_notes() {
    let (_t, _server, b) = fixture("ok", true).await;
    let q = quote(&b, args()).await;
    let notes = q["notes"].as_array().unwrap();
    for prefix in [
        "If these seats were OpenRouter:",
        "Estimated OpenRouter saving:",
    ] {
        assert_eq!(
            notes
                .iter()
                .filter(|n| n.as_str().unwrap().starts_with(prefix))
                .count(),
            1,
            "{q}"
        );
    }
    assert_eq!(
        notes
            .iter()
            .filter(|n| n.as_str() == Some(cli_seats::prove::MUSE_CONSENT))
            .count(),
        1
    );
}

/// Three writers and the Squad Leader on Claude plan seats, at the real Claude prompt cap.
async fn claude_fixture() -> (tempfile::TempDir, OfflineServer, Backend) {
    let (t, server, mut b) = fixture("ok", true).await;
    // A free format model, so nothing paid is left in an all-seat quote.
    server.set_listing(json!({"data":[
        price_entry("vendor/own","0.000001","0.000004"),
        price_entry("vendor/repair","0","0")
    ]}));
    let bin = fakecli::write(&t.path().join("claude"), "claude-success");
    let mut pin = b.cfg.cli.pins[&CliKind::Muse].clone();
    pin.bin = bin.clone();
    pin.sha256 = cli_seats::detect::hash(&bin).unwrap();
    pin.runtime_sha256 = cli_seats::detect::runtime_hash(CliKind::Claude, &bin);
    b.cfg.cli.pins.insert(CliKind::Claude, pin);
    std::fs::write(t.path().join("claude/answer"), full_prd("Synthetic", 2600)).unwrap();
    b.cfg
        .cli
        .token_limits
        .insert(CliKind::Claude, CliKind::Claude.prompt_token_limit());
    b.cfg.cli.fake_env.insert(
        "CLAUDE_CODE_OAUTH_TOKEN".into(),
        "synthetic-plan-token".into(),
    );
    b.cfg.members = ["a", "b", "c"]
        .into_iter()
        .map(|nick| config::Member {
            nick: nick.into(),
            model: "vendor/own".into(),
        })
        .collect();
    b.cfg.seats.clear();
    for seat in ["member:a", "member:b", "member:c", "leader"] {
        b.cfg.seats.insert(seat.into(), CliKind::Claude);
    }
    (t, server, b)
}

#[tokio::test]
async fn three_writer_claude_leader_quote_is_free_instead_of_unhealthy() {
    let (t, server, b) = claude_fixture().await;
    let mut a = args();
    a["blow_it_up"] = json!(true);
    let view = quote(&b, a).await;
    assert_eq!(view["worstCaseUsd"], json!(0.0), "{view}");
    assert_eq!(view["typicalUsd"], json!(0.0), "{view}");
    assert_eq!(view["cliSeats"].as_array().unwrap().len(), 4, "{view}");
    assert_eq!(server.chat_requests("vendor/own"), 0);
    assert!(!t.path().join("fixture/spawns").exists());
}

#[tokio::test]
async fn paid_cover_for_a_seat_leader_is_still_priced_on_the_ceiling() {
    let mut a = args();
    a["allow_openrouter_fallback"] = json!(true);
    let (_t, _server, b) = claude_fixture().await;
    let seat = quote(&b, a.clone()).await;
    // The same combine with a paid leader is priced on three 64,000-token PRDs.
    let (_t2, _server2, mut paid) = claude_fixture().await;
    paid.cfg.seats.remove("leader");
    let paid = quote(&paid, a).await;
    let cover = seat["stages"]["combineWorstCaseUsd"].as_f64().unwrap();
    let ceiling = paid["stages"]["combineWorstCaseUsd"].as_f64().unwrap();
    assert!(
        (cover - ceiling).abs() < 0.001,
        "cover {cover}, ceiling {ceiling}"
    );
}

/// The dollar amounts in the two OpenRouter money notes.
fn money_notes(view: &Value) -> Vec<String> {
    view["notes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|n| n.as_str())
        .filter(|n| n.contains("OpenRouter:") || n.contains("OpenRouter saving:"))
        .map(|n| n.split_once(": ").unwrap().1.to_owned())
        .collect()
}

#[tokio::test]
async fn money_notes_agree_with_the_fields_beside_them() {
    let (_t, _server, b) = claude_fixture().await;
    let mut a = args();
    a["blow_it_up"] = json!(true);
    let view = quote(&b, a).await;
    let all = crate::money::fmt_usd(crate::money::usd_up(
        view["counterfactualUsd"].as_f64().unwrap(),
    ));
    assert_eq!(
        money_notes(&view),
        [format!("about {all} typical"), format!("{all} (100%)")],
        "{view}"
    );

    let (_t, _server, b) = fixture("ok", true).await;
    let a = json!({"question":"Tabs or spaces?","model_a":"vendor/own","model_b":"vendor/repair","judge":"vendor/own","rounds":1,"use_cli_seats":true,"max_usd":1});
    let view = b
        .quote(crate::mcp::types::QuoteArgs {
            tool: Tool::Debate.name().into(),
            args: a,
        })
        .await
        .unwrap();
    let all = crate::money::fmt_usd(crate::money::usd_up(
        view["counterfactualUsd"].as_f64().unwrap(),
    ));
    assert_eq!(
        money_notes(&view),
        [format!("at most {all}"), format!("up to {all} (100%)")],
        "{view}"
    );
}

#[tokio::test]
async fn a_free_quote_says_zero_and_a_start_with_zero_runs() {
    let (_t, server, b) = claude_fixture().await;
    let mut a = args();
    let view = quote(&b, a.clone()).await;
    assert_eq!(view["startWith"]["max_usd"], json!(0.0), "{view}");
    let notes = view["notes"].to_string();
    assert!(!notes.contains("Writers: typical"), "{notes}");
    assert!(notes.contains("spends plan quota"), "{notes}");
    a["max_usd"] = view["startWith"]["max_usd"].clone();
    a["receipt_id"] = view["receiptId"].clone();
    let (_, run) = b.start(Tool::PlanIdea, a).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    assert_eq!(
        run.status().word(),
        "completed",
        "{}",
        run.status_json(false)["error"]
    );
    assert_eq!(server.chat_requests("vendor/own"), 0);
}

/// What a caller does with an offer: its own arguments with the offered ones on top.
async fn take_offer(b: &Backend, mut args: Value, offer: &Value) -> Value {
    for (k, v) in offer.as_object().unwrap() {
        args[k] = v.clone();
    }
    let q = quote(b, args.clone()).await;
    assert_eq!(q["wouldStart"], true, "{q}");
    let (_, run) = b.start(Tool::PlanIdea, args).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    assert_eq!(
        run.status().word(),
        "completed",
        "{}",
        run.status_json(false)["error"]
    );
    b.run_result(&run.id).unwrap()
}

#[tokio::test]
async fn a_held_job_that_only_lacks_max_usd_is_offered_whole_on_its_seats() {
    let (_t, server, mut b) = claude_fixture().await;
    b.opts.allow_self_confirm = false;
    b.opts.confirm_usd = 0.01;
    let mut a = args();
    a["blow_it_up"] = json!(true);
    a.as_object_mut().unwrap().remove("max_usd");
    // The quote prices the seats, so at $0 nothing holds it.
    let q = quote(&b, a.clone()).await;
    assert_eq!(q["startWith"]["max_usd"], 0.0, "{q}");
    assert!(q.get("smallerThatStarts").is_none(), "{q}");
    // A start without max_usd is priced on OpenRouter and held there.
    let e = b.start(Tool::PlanIdea, a.clone()).await.err().unwrap();
    assert_eq!(e.code, "NEEDS_SELF_CONFIRM", "{}", e.message);
    let q = e.data.unwrap()["quote"].clone();
    assert_eq!(
        q["smallerThatStarts"]["args"],
        json!({"max_usd": 0.0}),
        "{q}"
    );
    let blockers = q["blockers"].to_string();
    assert!(blockers.contains("the whole job would start"), "{q}");
    assert!(!blockers.contains("alone will not start"), "{q}");
    // No receipt was issued, so no note may speak of one.
    assert!(q.get("receiptId").is_none(), "{q}");
    let notes = q["notes"].to_string();
    assert!(
        notes.contains("not priced because max_usd is missing"),
        "{notes}"
    );
    assert!(!notes.contains("receipt"), "{notes}");
    // The whole job, Blow it up included: the attackers need a finding to report.
    std::fs::write(
        _t.path().join("claude/attacker-answer"),
        "### D1. Clarify scope\n- Type: CLARIFY\n- Section: 3\n- Quote: \"Synthetic section 3 body.\"\n- Problem: The scope is vague.\n- Fix: say it is offline.\n",
    )
    .unwrap();
    let result = take_offer(&b, a, &q["smallerThatStarts"]["args"]).await;
    let attackers = result["attackers"].as_array().unwrap();
    assert_eq!(attackers.len(), 3, "{result}");
    assert!(attackers.iter().all(|a| a["state"] == "done"), "{result}");
    assert_eq!(server.chat_requests("vendor/own"), 0);
}

#[tokio::test]
async fn a_held_job_no_seat_applies_to_is_not_priced_whole_again() {
    let (_t, server, mut b) = fixture("ok", true).await;
    b.cfg.seats.clear();
    b.opts.allow_self_confirm = false;
    b.opts.confirm_usd = 0.01;
    let mut a = args();
    a.as_object_mut().unwrap().remove("max_usd");
    a["blow_it_up"] = json!(true);
    let mut listed = Vec::new();
    for seats in [false, true] {
        a["use_cli_seats"] = json!(seats);
        let before = server.listing_requests();
        quote(&b, a.clone()).await;
        listed.push(server.listing_requests() - before);
    }
    assert_eq!(listed[0], listed[1]);
}

#[tokio::test]
async fn with_seats_switched_off_the_smaller_offer_is_on_openrouter() {
    let (_t, server, mut b) = fixture("ok", true).await;
    b.cfg.cli.off = true;
    server.behave("vendor/own", Reply::Text(full_prd("Paid", 2600)), 0, None);
    let mut a = args();
    a.as_object_mut().unwrap().remove("max_usd");
    b.opts.confirm_usd = quote(&b, a.clone()).await["worstCaseUsd"].as_f64().unwrap();
    b.opts.allow_self_confirm = false;
    a["blow_it_up"] = json!(true);
    let q = quote(&b, a.clone()).await;
    let offer = &q["smallerThatStarts"]["args"];
    assert_eq!(offer["blow_it_up"], false, "{q}");
    assert_eq!(offer["use_cli_seats"], false, "{q}");
    assert!(offer["max_usd"].as_f64().unwrap() > 0.0, "{q}");
    take_offer(&b, a, offer).await;
}

#[tokio::test]
async fn paid_cover_for_a_debate_is_not_counted_as_money_spent() {
    let (_t, _server, b) = fixture("ok", true).await;
    let a = json!({"question":"Tabs or spaces?","model_a":"vendor/own","model_b":"vendor/repair","judge":"vendor/own","rounds":2,"use_cli_seats":true,"allow_openrouter_fallback":true,"max_usd":100});
    let view = b
        .quote(crate::mcp::types::QuoteArgs {
            tool: Tool::Debate.name().into(),
            args: a,
        })
        .await
        .unwrap();
    assert!(view["worstCaseUsd"].as_f64().unwrap() > 0.0, "{view}");
    let all = crate::money::fmt_usd(crate::money::usd_up(
        view["counterfactualUsd"].as_f64().unwrap(),
    ));
    assert_eq!(
        money_notes(&view),
        [format!("at most {all}"), format!("up to {all} (100%)")],
        "{view}"
    );
}

/// 4.03 dollars read back from the JSON number rounds up to 4.04.
#[test]
fn money_notes_use_the_micros_not_the_json_number() {
    let all = 4_030_000;
    let mut view = json!({
        "tool": "squad_plan_idea", "cliSeats": [{}], "notes": [],
        "counterfactualUsd": crate::mcp::runs::usd(all), "typicalUsd": 0.0,
    });
    Backend::money_notes(&mut view, Some(all), 0);
    assert_eq!(
        money_notes(&view),
        ["about $4.03 typical", "$4.03 (100%)"],
        "{view}"
    );
}

/// The writers answer with PRDs far past the expected size, and the seat cap admits the
/// expected combine but not the real one.
async fn oversize() -> (tempfile::TempDir, OfflineServer, Backend) {
    let (t, server, mut b) = claude_fixture().await;
    b.cfg.cli.token_limits.insert(CliKind::Claude, 90_000);
    std::fs::write(
        t.path().join("claude/answer"),
        full_prd("Synthetic", 60_000),
    )
    .unwrap();
    (t, server, b)
}

#[tokio::test]
async fn oversize_real_combine_stops_typed_and_never_pays() {
    let (_t, server, b) = oversize().await;
    let (_, run) = b.start(Tool::PlanIdea, args()).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    let result = b.run_result(&run.id).unwrap();
    let status = b.run_status(&run.id).unwrap();
    let error = status["error"].as_str().unwrap();
    assert!(error.starts_with("CLI_PROMPT_TOO_BIG"), "{error}");
    assert!(error.contains("Saved in"), "{error}");
    assert!(error.contains("allow_openrouter_fallback: true"), "{error}");
    assert!(result["members"].as_array().unwrap().len() == 3, "{result}");
    assert_eq!(server.chat_requests("vendor/own"), 0);
}

#[tokio::test]
async fn oversize_real_combine_moves_to_openrouter_only_with_consent() {
    let (_t, server, b) = oversize().await;
    server.behave(
        "vendor/own",
        Reply::Text(format!(
            "# Analysis\nAgreed.\n# Master PRD\n{}\n# Audit\nComplete.",
            full_prd("Ultimate", 200)
        )),
        0,
        None,
    );
    let mut a = args();
    a["allow_openrouter_fallback"] = json!(true);
    let (_, run) = b.start(Tool::PlanIdea, a).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    let status = b.run_status(&run.id).unwrap();
    assert_eq!(status["status"], "completed", "{status}");
    assert_eq!(server.chat_requests("vendor/own"), 1);
}

#[tokio::test]
async fn writer_only_attacker_is_left_out_without_consent() {
    for kind in [CliKind::Gemini, CliKind::Antigravity] {
        let (t, _server, mut b) = claude_fixture().await;
        let bin = fakecli::write(
            &t.path().join("writer"),
            if kind == CliKind::Gemini {
                "gemini-ok"
            } else {
                "agy-ok"
            },
        );
        let mut pin = b.cfg.cli.pins[&CliKind::Muse].clone();
        pin.bin = bin.clone();
        pin.sha256 = cli_seats::detect::hash(&bin).unwrap();
        pin.runtime_sha256 = cli_seats::detect::runtime_hash(kind, &bin);
        b.cfg.cli.pins.insert(kind, pin);
        b.cfg.cli.token_limits.insert(kind, 1_000_000);
        b.cfg.seats.insert("member:c".into(), kind);
        let mut a = args();
        a["blow_it_up"] = json!(true);
        let view = quote(&b, a).await;
        assert_eq!(view["worstCaseUsd"], json!(0.0), "{view}");
        let notes = view["notes"].to_string();
        // Antigravity attacks on its plan; only Gemini is left out.
        assert_eq!(
            notes.contains("c: Writer-only CLI seat"),
            kind == CliKind::Gemini,
            "{notes}"
        );
    }
}

/// Over MCP an Antigravity member attacks on its plan, and sits out only when the
/// PRD is too large for its seat.
#[tokio::test]
async fn antigravity_attacks_over_mcp_unless_the_prd_is_too_large() {
    for (words, attacks) in [(2600, true), (30_000, false)] {
        let (t, _server, mut b) = claude_fixture().await;
        let kind = CliKind::Antigravity;
        let dir = t.path().join("agy");
        let bin = fakecli::write(&dir, "agy-ok");
        let mut pin = b.cfg.cli.pins[&CliKind::Muse].clone();
        pin.bin = bin.clone();
        pin.sha256 = cli_seats::detect::hash(&bin).unwrap();
        pin.version = "1.5.30".into();
        pin.runtime_sha256 = cli_seats::detect::runtime_hash(kind, &bin);
        b.cfg.cli.pins.insert(kind, pin);
        b.cfg.cli.token_limits.insert(CliKind::Claude, 1_000_000);
        b.cfg.seats.insert("member:c".into(), kind);
        let login =
            std::path::PathBuf::from(&b.cfg.cli.fake_env["HOME"]).join(".gemini/antigravity-cli");
        std::fs::create_dir_all(&login).unwrap();
        config::write_private(
            &login.join("antigravity-oauth-token-unified"),
            r#"{"token":{"access_token":"synthetic-agy-mcp-token"}}"#,
        )
        .unwrap();
        std::fs::write(dir.join("answer"), full_prd("Agy", 2600)).unwrap();
        std::fs::write(t.path().join("claude/answer"), full_prd("Synthetic", words)).unwrap();
        // A finding that survives the quote check, so the round can finish.
        std::fs::write(
            t.path().join("claude/review-answer"),
            "### D1. Thin\n- Type: EXPAND\n- Section: 1\n- Quote: \"Synthetic section 1 body.\"\n- Problem: thin\n- Fix: more\n",
        )
        .unwrap();
        let mut a = args();
        a["blow_it_up"] = json!(true);
        let (view, run) = b.start(Tool::PlanIdea, a).await.unwrap();
        let run = run.unwrap_or_else(|| panic!("{view}"));
        terminal(&run).await;
        let status = b.run_status(&run.id).unwrap();
        let lane = &status["attackers"][2];
        assert_eq!(lane["state"] == "skipped", !attacks, "{status}");
        let spawns = std::fs::read_to_string(dir.join("spawns")).unwrap();
        assert_eq!(
            spawns.lines().count(),
            if attacks { 2 } else { 1 },
            "{status}"
        );
        let text = status.to_string();
        assert_eq!(text.contains("sits out"), !attacks, "{status}");
        assert!(!text.contains("Writer-only CLI seat"), "{status}");
        // The lane says why, and sitting out neither fails the run nor leaves it unfinished.
        assert_eq!(status["status"], "completed", "{status}");
        let result = b.run_result(&run.id).unwrap();
        for lane in [lane, &result["attackers"][2]] {
            let reason = lane["reason"].as_str().unwrap_or_default();
            assert_eq!(reason.contains("sits out"), !attacks, "{status} {result}");
        }
    }
}

/// The up-front estimate must count an Antigravity attack: its paid cover with
/// fallback on, and its plan seat with fallback off.
#[tokio::test]
async fn the_estimate_counts_the_antigravity_attack() {
    for fallback in [true, false] {
        let mut worst = Vec::new();
        for kind in [CliKind::Claude, CliKind::Antigravity] {
            let (t, _server, mut b) = claude_fixture().await;
            if kind == CliKind::Antigravity {
                let bin = fakecli::write(&t.path().join("agy"), "agy-ok");
                let mut pin = b.cfg.cli.pins[&CliKind::Muse].clone();
                pin.bin = bin.clone();
                pin.sha256 = cli_seats::detect::hash(&bin).unwrap();
                pin.version = "1.5.30".into();
                pin.runtime_sha256 = cli_seats::detect::runtime_hash(kind, &bin);
                b.cfg.cli.pins.insert(kind, pin);
                b.cfg.seats.insert("member:c".into(), kind);
            }
            let mut a = args();
            a["blow_it_up"] = json!(true);
            a["allow_openrouter_fallback"] = json!(fallback);
            let view = quote(&b, a).await;
            assert!(!view.to_string().contains("sits out"), "{view}");
            assert_eq!(view["cliSeats"].as_array().unwrap().len(), 4, "{view}");
            worst.push(view["worstCaseUsd"].as_f64().unwrap());
        }
        // Left out, the Antigravity attack and its findings would price lower.
        assert!((worst[0] - worst[1]).abs() < 1e-6, "{fallback}: {worst:?}");
        assert_eq!(worst[0] > 0.0, fallback, "{worst:?}");
    }
}

#[tokio::test]
async fn plan_seat_note_names_the_paid_stages_of_a_mixed_roster() {
    let (_t, _server, mut b) = claude_fixture().await;
    b.cfg.seats.remove("leader");
    b.cfg.seats.remove("member:c");
    let mut a = args();
    a["blow_it_up"] = json!(true);
    let view = quote(&b, a).await;
    let notes = view["notes"].to_string();
    assert!(
        notes.contains("writing by c; the combine; Blow it up; format repair"),
        "{notes}"
    );
}

#[tokio::test]
async fn plan_seat_note_leaves_out_stages_that_only_carry_cover() {
    let (_t, _server, mut b) = claude_fixture().await;
    b.cfg.seats.remove("member:c");
    let mut a = args();
    a["blow_it_up"] = json!(true);
    a["allow_openrouter_fallback"] = json!(true);
    let view = quote(&b, a).await;
    let notes = view["notes"].to_string();
    // c attacks on OpenRouter; the combine runs on the leader's plan.
    assert!(notes.contains("writing by c; Blow it up"), "{view}");
    assert!(!notes.contains("the combine;"), "{notes}");
    assert!(notes.contains("the cover you allowed"), "{notes}");
}

#[tokio::test]
async fn plan_seat_note_ignores_a_skipped_writer() {
    let (_t, _server, mut b) = claude_fixture().await;
    // c has no seat and no price, so it is left out of the whole run.
    b.cfg.seats.remove("member:c");
    b.cfg.members[2].model = "vendor/unlisted".into();
    let mut a = args();
    a["blow_it_up"] = json!(true);
    a["allow_openrouter_fallback"] = json!(true);
    let view = quote(&b, a).await;
    assert_eq!(view["skippedWriters"][0]["nick"], "c", "{view}");
    let note = view["notes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .find(|note| note.starts_with("Plan seat calls cost"))
        .unwrap();
    assert!(!note.contains("Blow it up"), "{note}");
}

#[tokio::test]
async fn a_leader_seat_that_cannot_lead_names_the_ways_on() {
    let (_t, server, mut b) = claude_fixture().await;
    b.cfg.seats.insert("leader".into(), CliKind::Antigravity);
    let error = b
        .quote(crate::mcp::types::QuoteArgs {
            tool: Tool::PlanIdea.name().into(),
            args: args(),
        })
        .await
        .unwrap_err()
        .message;
    assert!(error.contains("allow_openrouter_fallback: true"), "{error}");
    assert!(error.contains("SQUAD_LEADER_SEAT"), "{error}");
    assert!(!error.contains("use_cli_seats: false"), "{error}");
    assert_eq!(server.chat_requests("vendor/own"), 0);
}

#[tokio::test]
async fn a_plan_repair_shows_the_prompt_its_seat_received() {
    let (t, _server, b) = priced_repair_fixture().await;
    let (draft, full) = draft_and_full();
    std::fs::write(t.path().join("claude/answer"), &draft).unwrap();
    std::fs::write(t.path().join("claude/repair-answer"), &full).unwrap();
    std::fs::create_dir_all(t.path().join("output")).unwrap();
    let (cmd, mut events) = engine::spawn_tuned(
        b.cfg.clone(),
        t.path().join("output"),
        std::sync::Arc::new(std::sync::Mutex::new(crate::money::Ledger::in_memory())),
        engine::Tuning {
            retry_wait: Duration::ZERO,
        },
    )
    .unwrap();
    cmd.send(engine::Cmd::Submit("A scheduling app".into()))
        .unwrap();
    let mut shown = Vec::new();
    let mut done = 0;
    while done < 3 {
        match tokio::time::timeout(Duration::from_secs(30), events.recv())
            .await
            .unwrap()
            .unwrap()
        {
            engine::Ev::Quote { .. } => cmd.send(engine::Cmd::Approve).unwrap(),
            engine::Ev::Member(_, engine::MemberEv::Prompt { label, user, .. })
                if label.contains("Format repair") =>
            {
                shown.push(user)
            }
            engine::Ev::Member(_, engine::MemberEv::Done { .. }) => done += 1,
            _ => {}
        }
    }
    let received: Vec<String> = std::fs::read_to_string(t.path().join("claude/repairs"))
        .unwrap()
        .lines()
        .map(|line| {
            serde_json::from_str::<Value>(line).unwrap()["text"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(shown.len(), 3, "{shown:?}");
    for prompt in shown {
        // The seat's own framing is part of what it was sent.
        assert!(prompt.contains("SQUAD_ANSWER"), "{prompt}");
        assert!(
            received.iter().any(|sent| sent.contains(&prompt)),
            "shown: {prompt}\nreceived: {received:?}"
        );
    }
}

/// The Ultimate PRD fits the leader's seat, and the ruling prompt with three long finding
/// lists does not.
async fn oversize_ruling() -> (tempfile::TempDir, OfflineServer, Backend) {
    let (t, server, mut b) = claude_fixture().await;
    b.cfg.cli.token_limits.insert(CliKind::Claude, 90_000);
    let write = |name: &str, text: String| {
        std::fs::write(t.path().join("claude").join(name), text).unwrap();
    };
    write(
        "combine-answer",
        format!(
            "# Analysis\nAgreed.\n# Master PRD\n{}\n# Audit\nComplete.",
            full_prd("Synthetic", 30_000)
        ),
    );
    write(
        "review-answer",
        format!(
            "### D1. Thin\n- Type: EXPAND\n- Section: 1\n- Quote: \"Synthetic section 1 body.\"\n- Problem: thin\n- Fix: {}\n",
            "more ".repeat(8_000)
        ),
    );
    (t, server, b)
}

#[tokio::test]
async fn oversize_ruling_stops_typed_and_never_pays() {
    let (_t, server, b) = oversize_ruling().await;
    let mut a = args();
    a["blow_it_up"] = json!(true);
    let (_, run) = b.start(Tool::PlanIdea, a).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    let status = b.run_status(&run.id).unwrap();
    let error = status["error"].as_str().unwrap();
    assert!(error.starts_with("CLI_PROMPT_TOO_BIG"), "{error}");
    assert!(error.contains("Ultimate PRD"), "{error}");
    assert_eq!(server.chat_requests("vendor/own"), 0);
}

#[tokio::test]
async fn failed_paid_ruling_reports_the_failure_and_the_spend() {
    let (_t, server, b) = oversize_ruling().await;
    server.behave("vendor/own", Reply::Status(500), 0, None);
    let mut a = args();
    a["blow_it_up"] = json!(true);
    a["allow_openrouter_fallback"] = json!(true);
    let (_, run) = b.start(Tool::PlanIdea, a).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    let status = b.run_status(&run.id).unwrap();
    let error = status["error"].as_str().unwrap();
    assert!(error.starts_with("The ruling failed"), "{error}");
    assert!(error.contains("HTTP 5xx"), "{error}");
    assert!(error.contains("Spent on OpenRouter"), "{error}");
    assert!(!error.contains("not used"), "{error}");
    assert!(server.chat_requests("vendor/own") > 0);
}

/// Writers a and b on Claude, c on Muse with a cap its attack prompt overruns once the
/// Ultimate PRD exists.
#[tokio::test]
async fn a_moved_attacker_uses_only_its_own_model() {
    let (t, server, mut b) = claude_fixture().await;
    server.set_listing(json!({"data":[
        price_entry("vendor/own","0.000001","0.000004"),
        price_entry("vendor/other","0.000001","0.000004"),
        price_entry("vendor/repair","0","0")
    ]}));
    b.cfg.fallback_models = vec!["vendor/other".into()];
    b.cfg.seats.insert("member:c".into(), CliKind::Muse);
    b.cfg.cli.token_limits.insert(CliKind::Muse, 45_000);
    let write = |name: &str, text: String| {
        std::fs::write(t.path().join("claude").join(name), text).unwrap();
    };
    write(
        "combine-answer",
        format!(
            "# Analysis\nAgreed.\n# Master PRD\n{}\n# Audit\nComplete.",
            full_prd("Synthetic", 60_000)
        ),
    );
    server.behave("vendor/own", Reply::Status(500), 0, None);
    let mut a = args();
    a["blow_it_up"] = json!(true);
    a["allow_openrouter_fallback"] = json!(true);
    let (_, run) = b.start(Tool::PlanIdea, a).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    let status = b.run_status(&run.id).unwrap();
    assert!(server.chat_requests("vendor/own") > 0, "{status}");
    assert_eq!(server.chat_requests("vendor/other"), 0, "{status}");
}

#[tokio::test]
async fn a_ruling_returns_to_the_plan_seat_after_an_oversize_combine() {
    let (t, server, b) = oversize().await;
    server.behave(
        "vendor/own",
        Reply::Text(format!(
            "# Analysis\nAgreed.\n# Master PRD\n{}\n# Audit\nComplete.",
            full_prd("Synthetic", 200)
        )),
        0,
        None,
    );
    // A finding that survives the quote check, so the ruling is really sent.
    std::fs::write(
        t.path().join("claude/review-answer"),
        "### D1. Thin\n- Type: EXPAND\n- Section: 1\n- Quote: \"Synthetic section 1 body.\"\n- Problem: thin\n- Fix: more\n",
    )
    .unwrap();
    let mut a = args();
    a["blow_it_up"] = json!(true);
    a["allow_openrouter_fallback"] = json!(true);
    let (_, run) = b.start(Tool::PlanIdea, a).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    let status = b.run_status(&run.id).unwrap();
    assert_eq!(status["status"], "completed", "{status}");
    // Only the combine was paid: the attacks and the ruling ran on the plan.
    assert_eq!(server.chat_requests("vendor/own"), 1, "{status}");
}

#[tokio::test]
async fn the_note_and_descriptions_fit_the_call() {
    let (_t, _server, mut b) = claude_fixture().await;
    let mut a = args();
    a["allow_openrouter_fallback"] = json!(true);
    let notes = quote(&b, a).await["notes"].to_string();
    assert!(
        notes.contains("allow_openrouter_fallback: true and max_usd"),
        "{notes}"
    );
    assert!(
        !notes.contains("without allow_openrouter_fallback"),
        "{notes}"
    );

    b.cfg.cli.off = true;
    let server = crate::mcp::SquadMcp::new(Arc::new(b));
    for tool in server.tool_router.list_all() {
        let text = tool.description.unwrap_or_default();
        assert!(!text.contains("plan seats at $0"), "{}: {text}", tool.name);
    }
}

#[tokio::test]
async fn a_job_without_a_plan_seat_keeps_none_in_its_config() {
    let (_t, _server, mut b) = claude_fixture().await;
    b.cfg.seats.clear();
    b.cfg.seats.insert("debate_a".into(), CliKind::Claude);
    let req = b.parse(Tool::PlanIdea, args()).unwrap();
    assert!(b.call_config(&req).seats.is_empty());
}

/// Three writers and a leader on Claude plan seats, with a format model that costs money.
async fn priced_repair_fixture() -> (tempfile::TempDir, OfflineServer, Backend) {
    let (t, server, mut b) = claude_fixture().await;
    server.set_listing(json!({"data":[
        price_entry("vendor/own","0.000001","0.000004"),
        price_entry("vendor/repair","0.000001","0.000004")
    ]}));
    b.cfg.cli.review_leader_effort = Some(cli_seats::Effort::High);
    (t, server, b)
}

/// A PRD with its last section removed, and the whole one.
fn draft_and_full() -> (String, String) {
    let full = full_prd("Synthetic", 2600);
    let draft = full.split("## 13.").next().unwrap().to_owned();
    (draft, full)
}

#[tokio::test]
async fn all_plan_seats_quote_zero_with_a_priced_format_model() {
    let (t, server, b) = priced_repair_fixture().await;
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("main.rs"), "fn main() {}\n").unwrap();
    for (tool, mut a) in [
        (Tool::PlanIdea, json!({"idea":"A scheduling app"})),
        (
            Tool::PlanFeature,
            json!({"repo_path":repo,"feature":"Add reminders"}),
        ),
        (Tool::CodeReview, json!({"repo_path":repo})),
    ] {
        a["use_cli_seats"] = json!(true);
        a["max_usd"] = json!(100);
        let view = b
            .quote(crate::mcp::types::QuoteArgs {
                tool: tool.name().into(),
                args: a,
            })
            .await
            .unwrap();
        assert_eq!(view["worstCaseUsd"], json!(0.0), "{view}");
        assert!(
            view["notes"].to_string().contains("Possible plan call"),
            "{view}"
        );
    }
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn a_missing_section_is_repaired_on_the_leader_plan_and_never_posts() {
    let (t, server, b) = priced_repair_fixture().await;
    let (draft, full) = draft_and_full();
    std::fs::write(t.path().join("claude/answer"), &draft).unwrap();
    std::fs::write(t.path().join("claude/repair-answer"), &full).unwrap();
    let (_, run) = b.start(Tool::PlanIdea, args()).await.unwrap();
    let run = run.unwrap();
    terminal(&run).await;
    assert!(
        server.chat_bodies().is_empty(),
        "{:?}",
        server.chat_bodies()
    );
    let repairs = std::fs::read_to_string(t.path().join("claude/repairs")).unwrap();
    assert_eq!(repairs.lines().count(), 3, "{repairs}");
    let result = b.run_result(&run.id).unwrap();
    let folder = std::path::PathBuf::from(result["folder"].as_str().unwrap());
    let record: Value =
        serde_json::from_slice(&std::fs::read(folder.join("run.json")).unwrap()).unwrap();
    assert_eq!(record["openrouterMicros"], 0, "{record}");
    assert_eq!(record["cliCalls"], 7, "{record}");
    assert_eq!(record["seatFallbacks"], 0, "{record}");
    let turns = record["turns"].as_array().unwrap();
    let leader: Vec<_> = turns.iter().filter(|t| t["seat"] == "leader").collect();
    assert_eq!(leader.len(), 4, "{record}");
    assert!(leader.iter().all(|t| t["effort"] == "low"), "{record}");
    for nick in ["a", "b", "c"] {
        let prd = std::fs::read_to_string(folder.join(format!(
            "{}-{nick}.prd.md",
            folder.file_name().unwrap().to_str().unwrap()
        )))
        .unwrap();
        assert!(prd.contains("## 13."), "{prd}");
    }
}

#[tokio::test]
async fn a_failed_plan_repair_keeps_the_draft_unless_paid_cover_was_allowed() {
    for allow in [false, true] {
        let (t, server, b) = priced_repair_fixture().await;
        let (draft, full) = draft_and_full();
        std::fs::write(t.path().join("claude/answer"), &draft).unwrap();
        std::fs::write(t.path().join("claude/repair-fail"), "").unwrap();
        server.repair_with(Reply::Text(full));
        let mut a = args();
        a["allow_openrouter_fallback"] = json!(allow);
        let (_, run) = b.start(Tool::PlanIdea, a).await.unwrap();
        let run = run.unwrap();
        terminal(&run).await;
        assert_eq!(
            server.chat_requests("vendor/repair"),
            if allow { 3 } else { 0 }
        );
        let result = b.run_result(&run.id).unwrap();
        assert_eq!(
            result.to_string().contains("Missing sections"),
            !allow,
            "{result}"
        );
    }
}

#[tokio::test]
async fn a_review_repair_carries_no_code_pack_and_stays_at_low_effort() {
    let (t, server, b) = priced_repair_fixture().await;
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(
        repo.join("main.rs"),
        format!("fn main() {{}}\n{}", "// filler line\n".repeat(4000)),
    )
    .unwrap();
    let a = json!({"repo_path":repo,"blow_it_up":false,"use_cli_seats":true,"max_usd":100});
    let (view, run) = b.start(Tool::CodeReview, a).await.unwrap();
    let run = run.unwrap_or_else(|| panic!("{view}"));
    terminal(&run).await;
    assert!(server.chat_bodies().is_empty());
    let repairs = std::fs::read_to_string(t.path().join("claude/repairs")).unwrap();
    assert_eq!(repairs.lines().count(), 3, "{repairs}");
    for line in repairs.lines() {
        let call: Value = serde_json::from_str(line).unwrap();
        assert!(call["bytes"].as_u64().unwrap() < 40_000, "{call}");
    }
    let result = b.run_result(&run.id).unwrap();
    let folder = std::path::PathBuf::from(result["folder"].as_str().unwrap());
    let record: Value =
        serde_json::from_slice(&std::fs::read(folder.join("run.json")).unwrap()).unwrap();
    // The three writers carry the pack at low effort, the repairs carry none, and only the
    // combine runs at the leader's high review effort.
    let turns = record["turns"].as_array().unwrap();
    let repairs: Vec<_> = turns.iter().filter(|t| t["pack"] == false).collect();
    assert_eq!(repairs.len(), 3, "{record}");
    assert!(
        repairs
            .iter()
            .all(|t| t["seat"] == "leader" && t["effort"] == "low"),
        "{record}"
    );
    assert!(turns.iter().any(|t| t["effort"] == "high"), "{record}");
}

#[tokio::test]
async fn a_slow_check_of_another_seat_is_dropped_and_leaves_no_process() {
    let (t, _server, mut b) = fixture("slow-version", true).await;
    // Turns the health check on for a fake seat.
    b.cfg.cli.fake_gemini_endpoints = Some("http://127.0.0.1:1".into());
    let pin = b.cfg.cli.pins[&CliKind::Muse].clone();
    b.cfg.cli.pins.insert(CliKind::Claude, pin);
    b.cfg.cli.token_limits.insert(CliKind::Claude, 1);
    b.cfg.seats.insert("member:a".into(), CliKind::Claude);
    let quote = b.quote(crate::mcp::types::QuoteArgs {
        tool: Tool::PlanIdea.name().into(),
        args: args(),
    });
    let e = tokio::time::timeout(Duration::from_secs(9), quote)
        .await
        .expect("the size answer waited for a slow check")
        .expect_err("the job is too big");
    assert_eq!(e.code, "CLI_PROMPT_TOO_BIG", "{}", e.message);
    let pid = std::fs::read_to_string(t.path().join("fixture/slow-pid")).expect("the check ran");
    let pid = rustix::process::Pid::from_raw(pid.parse().unwrap()).unwrap();
    assert!(
        rustix::process::test_kill_process(pid).is_err(),
        "the check's process is still there"
    );
}

fn source_file(root: &std::path::Path, path: &str, line: &str, kb: usize) {
    let file = root.join("repo").join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, line.repeat(kb * 1024 / line.len())).unwrap();
}
fn paths(list: &Value) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|e| e["path"].as_str().or(e.as_str()).unwrap().to_owned())
        .collect()
}
/// Quote again with the suggested folders: they must fit.
async fn suggestion_fits(b: &Backend, data: &Value) {
    let mut focused = code_args(Tool::CodeReview);
    focused["focus"] = data["suggestedFocus"].clone();
    let q = b
        .quote(crate::mcp::types::QuoteArgs {
            tool: Tool::CodeReview.name().into(),
            args: focused,
        })
        .await;
    assert!(q.is_ok(), "{data}: {}", q.unwrap_err().message);
}

#[tokio::test]
async fn nested_folders_are_listed_once_and_never_inside_each_other() {
    let (t, _server, mut b) = fixture("ok", true).await;
    let line = "fn one_more_line_of_source_code() {}\n";
    for (path, kb) in [
        ("crates/a/src/one.rs", 100),
        ("crates/a/src/two.rs", 90),
        ("crates/b/src/one.rs", 10),
        ("crates/b/src/two.rs", 8),
        ("other/a/one.rs", 10),
        ("other/crates/two.rs", 5),
    ] {
        source_file(t.path(), path, line, kb);
    }
    b.cfg.cli.token_limits.insert(CliKind::Muse, 60_000);
    // The combine has its own check: leave it off the plan, so only the writers decide.
    b.cfg.seats.remove("leader");
    let e = refused(&b, Tool::CodeReview, code_args(Tool::CodeReview)).await;
    let data = e.data.unwrap();
    assert_eq!(paths(&data["largest"]), ["crates/", "other/"], "{data}");
    let suggested = paths(&data["suggestedFocus"]);
    assert!(suggested.len() > 1, "{data}");
    for (i, one) in suggested.iter().enumerate() {
        for (j, two) in suggested.iter().enumerate() {
            assert!(i == j || !two.starts_with(one.as_str()), "{data}");
        }
    }
    suggestion_fits(&b, &data).await;
}

#[tokio::test]
async fn a_suggested_folder_of_short_lines_is_measured_as_it_will_be_packed() {
    let (t, _server, mut b) = fixture("ok", true).await;
    let long = format!("// {}\n", "a long line of source ".repeat(8));
    source_file(t.path(), "big/one.rs", &long, 400);
    // Little source, but every line gains a number in the pack.
    source_file(t.path(), "short/list.rs", "x\n", 80);
    source_file(t.path(), "ok/fine.rs", &long, 20);
    b.cfg.cli.token_limits.insert(CliKind::Muse, 60_000);
    let e = refused(&b, Tool::CodeReview, code_args(Tool::CodeReview)).await;
    let data = e.data.unwrap();
    assert_eq!(data["suggestedFocus"], json!(["ok/"]), "{data}");
    suggestion_fits(&b, &data).await;
}

#[tokio::test]
async fn a_chosen_file_that_is_not_read_is_named_in_the_quote() {
    let (t, _server, b) = fixture("ok", true).await;
    source_file(t.path(), "src/ok.rs", "fn fine() {}\n", 1);
    // Put together here, or this file would be left out of a review of Squad itself.
    let line = format!("// https://user:{}@host\n", "hunter22");
    source_file(t.path(), "src/key.rs", &line, 1);
    let mut args = code_args(Tool::CodeReview);
    args["focus"] = json!(["src/ok.rs", "src/key.rs"]);
    let quote = b
        .quote(crate::mcp::types::QuoteArgs {
            tool: Tool::CodeReview.name().into(),
            args,
        })
        .await
        .unwrap();
    assert!(
        quote["notes"].as_array().unwrap().contains(&json!(
            "Not read: src/key.rs (possible secret: credentials in a URL)."
        )),
        "{quote}"
    );
}

#[tokio::test]
async fn a_scope_without_tests_still_leaves_room_for_the_list_of_them() {
    let (t, _server, mut b) = fixture("ok", true).await;
    let long = format!("// {}\n", "a long line of source ".repeat(8));
    source_file(t.path(), "src/big/one.rs", &long, 400);
    for file in 0..400 {
        source_file(t.path(), &format!("tests/{file}.rs"), &long, 1);
    }
    b.cfg.cli.token_limits.insert(CliKind::Muse, 60_000);
    let mut args = code_args(Tool::CodeReview);
    args["focus"] = json!(["src/"]);
    let e = refused(&b, Tool::CodeReview, args.clone()).await;
    let room = e.data.unwrap()["room"]["tokens"].as_u64().unwrap();
    // A file that fits the room, but not together with the names of the tests left out.
    let tokens = |kb| {
        source_file(t.path(), "src/ok/fine.rs", &long, kb);
        let size = crate::codepack::packed_size(&t.path().join("repo"), "src/ok/fine.rs");
        cli_seats::plan::code_tokens(CliKind::Muse, size.unwrap().text())
    };
    let kb = (1..400).rev().find(|kb| tokens(*kb) + 800 <= room).unwrap();
    let e = refused(&b, Tool::CodeReview, args).await;
    assert_eq!(e.data.unwrap()["suggestedFocus"], json!([]), "{kb} KB");
}

/// Only where `Src` and `src` are two folders.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn folders_that_differ_only_in_case_stay_apart() {
    let (t, _server, mut b) = fixture("ok", true).await;
    let line = "fn one_more_line_of_source_code() {}\n";
    source_file(t.path(), "Src/big.rs", line, 300);
    source_file(t.path(), "Src/ok.rs", line, 8);
    source_file(t.path(), "src/small.rs", line, 10);
    b.cfg.cli.token_limits.insert(CliKind::Muse, 60_000);
    let e = refused(&b, Tool::CodeReview, code_args(Tool::CodeReview)).await;
    let data = e.data.unwrap();
    assert_eq!(
        paths(&data["suggestedFocus"]),
        ["src/", "Src/ok.rs"],
        "{data}"
    );
}

#[tokio::test]
async fn letters_of_more_than_one_byte_count_as_bytes_at_the_byte_limit() {
    let (t, _server, mut b) = fixture("ok", true).await;
    let wide = format!("// {}\n", "計画を作る".repeat(12));
    source_file(t.path(), "big/one.rs", &wide, 300);
    source_file(t.path(), "wide/two.rs", &wide, 100);
    source_file(t.path(), "ok/fine.rs", &wide, 20);
    b.cfg.cli.token_limits.insert(CliKind::Muse, 1_000_000);
    b.cfg.cli.max_prompt_bytes = 100_000;
    let e = refused(&b, Tool::CodeReview, code_args(Tool::CodeReview)).await;
    let data = e.data.unwrap();
    assert!(data["room"]["kb"].as_u64().unwrap() > 20, "{data}");
    assert_eq!(data["suggestedFocus"], json!(["ok/"]), "{data}");
    suggestion_fits(&b, &data).await;
}

#[tokio::test]
async fn a_leader_that_cannot_run_is_named_whatever_the_size_of_the_code() {
    let (t, _server, mut b) = fixture("ok", true).await;
    big_repo(t.path());
    // Turns the health check on for a fake seat.
    b.cfg.cli.fake_gemini_endpoints = Some("http://127.0.0.1:1".into());
    let pin = b.cfg.cli.pins[&CliKind::Muse].clone();
    b.cfg.cli.pins.insert(CliKind::Claude, pin);
    b.cfg.cli.token_limits.insert(CliKind::Claude, 60_000);
    b.cfg.cli.token_limits.insert(CliKind::Muse, 1);
    // Only the health check sees that the leader's CLI changed since it was confirmed.
    b.cfg.cli.pins.get_mut(&CliKind::Muse).unwrap().version = "older".into();
    b.cfg.seats.insert("member:a".into(), CliKind::Claude);
    b.cfg.seats.insert("member:b".into(), CliKind::Claude);
    let e = refused(&b, Tool::CodeReview, code_args(Tool::CodeReview)).await;
    assert_eq!(e.code, "CLI_UNHEALTHY", "{}", e.message);
    assert!(e.message.contains("Squad Leader (muse)"), "{}", e.message);
    assert!(
        !e.message.contains("Squad Leader (muse): prompt exceeds"),
        "{}",
        e.message
    );
}

#[tokio::test]
async fn one_big_file_deep_down_is_found_without_listing_every_level_again() {
    let (t, _server, mut b) = fixture("ok", true).await;
    let deep = format!(
        "{}huge.rs",
        (0..24).map(|i| format!("d{i}/")).collect::<String>()
    );
    source_file(
        t.path(),
        &deep,
        "fn one_more_line_of_source_code() {}\n",
        400,
    );
    b.cfg.cli.token_limits.insert(CliKind::Muse, 60_000);
    let began = std::time::Instant::now();
    let e = refused(&b, Tool::CodeReview, code_args(Tool::CodeReview)).await;
    let data = e.data.unwrap();
    assert!(
        began.elapsed() < std::time::Duration::from_secs(10),
        "{data}"
    );
    assert_eq!(paths(&data["largest"]), [deep], "{data}");
    assert_eq!(data["suggestedFocus"], json!([]), "{data}");
}

#[tokio::test]
async fn a_suggestion_keeps_the_byte_limit_when_that_is_what_refuses() {
    let (t, _server, mut b) = fixture("ok", true).await;
    let long = format!("// {}\n", "a long line of source ".repeat(8));
    // Many tokens for each byte, so the room counted in tokens is generous for long lines.
    source_file(t.path(), "short/list.rs", "x\n", 100);
    source_file(t.path(), "long/one.rs", &long, 210);
    source_file(t.path(), "ok/fine.rs", &long, 20);
    b.cfg.cli.token_limits.insert(CliKind::Muse, 1_000_000);
    b.cfg.cli.max_prompt_bytes = 200_000;
    let e = refused(&b, Tool::CodeReview, code_args(Tool::CodeReview)).await;
    let data = e.data.unwrap();
    assert_eq!(data["suggestedFocus"], json!(["ok/"]), "{data}");
    suggestion_fits(&b, &data).await;
}
