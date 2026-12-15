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
    let bin = fakecli::write(&t.path().join("fixture"), mode);
    let interp = fakecli::interpreter();
    let mut env = fakecli::env(t.path());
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
    cfg.cli.token_limits.insert(CliKind::Codex, 1_000_000);
    cfg.cli.pins.insert(
        CliKind::Codex,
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
        cfg.seats.insert(seat.into(), CliKind::Codex);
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
            q["cliSeats"].as_array().unwrap().len(),
            if missing == "none" { 3 } else { 0 }
        );
        assert!(
            !t.path().join("fixture/spawns").exists(),
            "quote cannot spend plan quota"
        );
        if missing == "none" {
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
    let (_t, _server, b) = fixture("ok", true).await;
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
    terminal(&run.unwrap()).await;
}
#[tokio::test]
async fn changed_seat_map_or_pin_invalidates_receipt() {
    for pin in [false, true] {
        let (_t, _server, mut b) = fixture("ok", true).await;
        let mut a = args();
        let q = quote(&b, a.clone()).await;
        a["receipt_id"] = q["receiptId"].clone();
        if pin {
            b.cfg.cli.pins.get_mut(&CliKind::Codex).unwrap().sha256 = "changed".into();
        } else {
            b.cfg.seats.remove("member:a");
        }
        assert_eq!(
            b.start(Tool::PlanIdea, a).await.err().unwrap().code,
            "RECEIPT_INVALID"
        );
    }
}
#[tokio::test]
async fn unconfirmed_binary_returns_cli_unhealthy_with_next() {
    let (t, _server, mut b) = fixture("ok", true).await;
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
    for code in ["CLI_NOT_ALLOWED", "CLI_UNHEALTHY", "CLI_QUOTA"] {
        assert!(McpError::new(code, "test").message.contains("Next:"));
    }
}

#[tokio::test]
async fn explicit_fallback_is_priced_and_does_not_grant_the_next_call_consent() {
    let (_t, server, b) = fixture("quota", true).await;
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
    terminal(&run.unwrap()).await;
    assert!(server.chat_requests("vendor/own") > 0);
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
    assert_eq!(q["cliSeats"].as_array().unwrap().len(), 4);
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
        assert_eq!(roster["cliAllowed"], json!(allow));
        assert_eq!(
            roster["cliSeats"].as_array().unwrap().len(),
            if allow { 6 } else { 0 }
        );
    }
}
