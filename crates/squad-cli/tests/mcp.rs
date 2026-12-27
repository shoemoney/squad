//! The MCP server against the offline OpenRouter: every tool, every money gate, path
//! confinement, fit choices, idempotency, and stdio and HTTP conformance. No live calls.
mod support;
use serde_json::{Value, json};
use squad::{
    config::{self, Config},
    debate::rules::{JUDGE_MARK, SUMMARY_MARK},
    engine,
    mcp::backend::{Backend, Options, Tool},
    money::{Ledger, SharedLedger},
    prompts,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Stdio,
    sync::{Arc, Mutex},
    time::Duration,
};
use support::*;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{Child, Command},
};

const MODELS: [(&str, &str); 6] = [
    ("gemini", "~google/gemini-neon-latest"),
    ("opus", "~anthropic/claude-opus-latest"),
    ("gpt", "~openai/gpt-sol-latest"),
    ("grok", "~x-ai/grok-latest"),
    ("deepseek", "~deepseek/deepseek-flash-latest"),
    ("kimi", "~moonshotai/kimi-pro-latest"),
];
const LEADER: &str = "~anthropic/claude-fable-latest";
const FORMAT: &str = "~deepseek/deepseek-flash-latest";
const VERDICT: &str = "WINNER: B\nROUND 1: A=6 B=7\nROUND 2: A=5 B=8\nROUND 3: A=6 B=7\nSTRONGEST_A: Tabs let each reader pick a width.\nSTRONGEST_B: Spaces render the same everywhere.\nWOULD_CHANGE: Evidence.\nREASON: B answered every point.";

fn ids() -> Vec<&'static str> {
    MODELS.iter().map(|m| m.1).chain([LEADER]).collect()
}

fn entries(
    server: &OfflineServer,
    extra: &[(&str, &str)],
) -> (Vec<(String, String)>, BTreeMap<String, String>) {
    let mut env: BTreeMap<String, String> = BTreeMap::new();
    env.insert("OPENROUTER_API_KEY".into(), "sk-or-test-key-123456".into());
    env.insert("OPENROUTER_BASE_URL".into(), server.base_url.clone());
    env.insert("HOME".into(), "/tmp/squad-test-home".into());
    env.insert("SQUAD_DATA_DIR".into(), "/tmp/squad-test-data".into());
    env.insert("SQUAD_JUDGE_MODEL".into(), LEADER.into());
    env.insert("SQUAD_FORMAT_MODEL".into(), FORMAT.into());
    env.insert("SQUAD_FALLBACK_MODELS".into(), String::new());
    for (k, v) in extra {
        env.insert((*k).into(), (*v).into());
    }
    let file = MODELS
        .iter()
        .map(|(nick, model)| {
            (
                format!("SQUAD_MODEL_{}", nick.to_uppercase()),
                (*model).to_owned(),
            )
        })
        .collect();
    (file, env)
}

fn config(server: &OfflineServer, extra: &[(&str, &str)]) -> Config {
    let (file, env) = entries(server, extra);
    config::from_entries(&file, &env, None).expect("config")
}

struct Rig {
    backend: Arc<Backend>,
    server: OfflineServer,
    cwd: tempfile::TempDir,
    ledger: SharedLedger,
}

async fn rig_with(extra: &[(&str, &str)], tweak: impl FnOnce(&mut Options)) -> Rig {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    rig_on(server, extra, tweak)
}

fn rig_on(server: OfflineServer, extra: &[(&str, &str)], tweak: impl FnOnce(&mut Options)) -> Rig {
    let cwd = tempfile::tempdir().unwrap();
    let ledger: SharedLedger = Arc::new(Mutex::new(Ledger::in_memory()));
    let mut opts = Options {
        tuning: engine::Tuning {
            retry_wait: Duration::from_millis(10),
        },
        allow_self_confirm: true,
        ..Options::default()
    };
    tweak(&mut opts);
    let backend = Arc::new(
        Backend::new(
            config(&server, extra),
            cwd.path().to_path_buf(),
            ledger.clone(),
            opts,
        )
        .unwrap(),
    );
    Rig {
        backend,
        server,
        cwd,
        ledger,
    }
}

async fn rig() -> Rig {
    rig_with(&[], |_| {}).await
}

fn priced_listing(server: &OfflineServer, tweak: impl Fn(&str, &mut Value)) {
    let data: Vec<Value> = ids()
        .iter()
        .map(|id| {
            let mut entry = price_entry(id, "0.000001", "0.000004");
            entry["pricing"]["input_cache_read"] = json!("0.0000001");
            entry["pricing"]["input_cache_write"] = json!("0.00000125");
            entry["architecture"] = json!({"input_modalities": ["text", "image"]});
            tweak(id, &mut entry);
            entry
        })
        .collect();
    server.set_listing(json!({ "data": data }));
}

// ---- the offline model answers ----

fn combined(prd: &str) -> String {
    format!("# Analysis\nread them all\n# Master PRD\n{prd}\n# Audit\nPASS")
}

fn ruling(ids: &[String], changed: &str) -> String {
    let rows: String = ids
        .iter()
        .map(|id| format!("| {id} | ACCEPT | real |\n"))
        .collect();
    format!(
        "# Rulings\n| ID | Verdict | Reason |\n|---|---|---|\n{rows}\n# Changed sections\n{changed}"
    )
}

fn kept_ids() -> Vec<String> {
    "ABCDEF"
        .chars()
        .flat_map(|l| [format!("{l}-D1"), format!("{l}-D4")])
        .collect()
}

fn patch_3() -> String {
    format!(
        "## 3. Scope\n\nPatched scope section. {}\n",
        "fresh ".repeat(120)
    )
}

/// Answers for a whole Plan My Idea run.
fn plan_server(server: &OfflineServer, delay_ms: u64) {
    for (nick, model) in MODELS {
        server.behave(
            model,
            Reply::Text(full_prd(nick, 260)),
            delay_ms,
            Some(0.01),
        );
    }
    server.behave(
        LEADER,
        Reply::Text(combined(&full_prd("Ultimate", 260))),
        0,
        Some(0.05),
    );
    server.answer_when(
        None,
        "Below is a PRD written for this idea.",
        Reply::Text("### D1. Vague\n- Type: CLARIFY\n- Section: 5\n- Quote: \"Ultimate section 5 body\"\n- Problem: vague\n- Fix: be exact\n".into()),
        Some(0.01),
    );
    server.answer_when(
        None,
        "followed by the findings that independent reviewers made",
        Reply::Text(ruling(&kept_ids(), &patch_3())),
        Some(0.05),
    );
}

fn review_prd(tag: &str) -> String {
    let mut text = format!("# {tag}\n\n");
    for (i, (name, _)) in prompts::REVIEW_SECTIONS.iter().enumerate() {
        text.push_str(&format!("## {}. {name}\n\n{tag} body {}. ", i + 1, i + 1));
        text.push_str(&"word ".repeat(200));
        text.push_str("\n\n");
    }
    text
}

fn feature_prd(tag: &str) -> String {
    let mut text = format!("# {tag}\n\n");
    for (i, (name, _)) in prompts::FEATURE_SECTIONS.iter().enumerate() {
        text.push_str(&format!("## {}. {name}\n\n{tag} body {}. ", i + 1, i + 1));
        text.push_str(&"word ".repeat(200));
        text.push_str("\n\n");
    }
    text
}

fn code_server(server: &OfflineServer, delay_ms: u64, feature: bool) {
    for (nick, model) in MODELS {
        let body = if feature {
            feature_prd(nick)
        } else {
            review_prd(nick)
        };
        server.behave(model, Reply::Text(body), delay_ms, Some(0.01));
    }
    let (marker, prd) = if feature {
        (
            "ONE complete, extremely detailed ultimate feature PRD",
            feature_prd("Ultimate"),
        )
    } else {
        ("ONE complete ultimate code review", review_prd("Ultimate"))
    };
    server.answer_when(None, marker, Reply::Text(combined(&prd)), Some(0.05));
    server.answer_when(
        None,
        "Below is a PRD written for this repository.",
        Reply::Text("### D1. Vague\n- Type: CLARIFY\n- Section: 5\n- Quote: \"Ultimate body 5\"\n- Code: \"pub fn run() {}\"\n- Problem: unclear\n- Fix: say what it does\n".into()),
        Some(0.01),
    );
    server.answer_when(
        None,
        "followed by the findings that independent reviewers made",
        Reply::Text(ruling(
            &kept_ids(),
            "## 3. Bugs\n\nPatched bugs section. fresh fresh\n",
        )),
        Some(0.05),
    );
}

fn debate_server(server: &OfflineServer) {
    server.answer_when(None, JUDGE_MARK, Reply::Text(VERDICT.into()), Some(0.02));
    server.answer_when(
        None,
        SUMMARY_MARK,
        Reply::Text("# Summary\nSpaces win.".into()),
        Some(0.02),
    );
}

fn repo(root: &Path, name: &str, big_src_kb: usize) -> PathBuf {
    let root = root.join(name);
    let write = |path: &str, text: &str| {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    };
    write("README.md", "# Demo\nA demo repository.\n");
    write("Cargo.toml", "[package]\nname = \"demo\"\n");
    write("src/lib.rs", "pub fn run() {}\n");
    write("tests/it.rs", "#[test]\nfn works() {}\n");
    if big_src_kb > 0 {
        write(
            "src/big.rs",
            &"// padding for the source\n".repeat(big_src_kb * 1024 / 26),
        );
    }
    root
}

// ---- helpers over the backend ----

impl Rig {
    async fn start(
        &self,
        tool: Tool,
        args: Value,
    ) -> Result<(Value, Option<Arc<squad::mcp::runs::RunHandle>>), squad::mcp::backend::McpError>
    {
        self.backend.start(tool, args).await
    }
    async fn quote(&self, tool: &str, args: Value) -> Value {
        self.backend
            .quote(serde_json::from_value(json!({"tool": tool, "args": args})).unwrap())
            .await
            .unwrap()
    }
    async fn finished(&self, run_id: &str) -> Value {
        for _ in 0..600 {
            let status = self.backend.run_status(run_id).unwrap();
            if status["status"] != "running" {
                return self.backend.run_result(run_id).unwrap();
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!(
            "run {run_id} did not finish: {}",
            self.backend.run_status(run_id).unwrap()
        );
    }
    fn nothing_sent(&self) {
        assert!(
            self.server.chat_bodies().is_empty(),
            "nothing may be sent to a model"
        );
        assert!(
            !self.cwd.path().join("squad-prds").exists(),
            "no run folder"
        );
    }
}

fn err_code(e: &squad::mcp::backend::McpError) -> &'static str {
    e.code
}

// ---- quote ----

#[tokio::test]
async fn a_quote_is_exact_read_only_and_carries_a_receipt() {
    let rig = rig().await;
    let q = rig
        .quote("squad_plan_idea", json!({"idea": "A habit tracker"}))
        .await;
    let worst = q["worstCaseUsd"].as_f64().unwrap();
    assert!(worst > 1.0, "{q}");
    let stages = &q["stages"];
    let sum = stages["writers"]["totalUsd"].as_f64().unwrap()
        + stages["combineWorstCaseUsd"].as_f64().unwrap()
        + stages["blowItUpWorstCaseUsd"].as_f64().unwrap();
    assert!((worst - sum).abs() < 1e-6, "{worst} vs {sum}");
    assert_eq!(stages["writers"]["calls"].as_array().unwrap().len(), 6);
    assert!(q["receiptId"].as_str().unwrap().starts_with("rc-"));
    assert_eq!(q["wouldStart"], false, "no ceiling means no start");
    assert_eq!(q["fit"]["ok"], true);
    assert!(q["dailyCap"]["fits"].as_bool().unwrap());
    assert!(q["withCachingLikelyUsd"].as_f64().unwrap() <= worst);
    // Plan mode has no pack, yet the typical is still computed and sits below the worst case.
    let typical = q["typicalUsd"].as_f64().unwrap();
    assert!(typical > 0.0 && typical < worst, "{typical} vs {worst}");
    assert_eq!(q["withCachingLikelyUsd"], q["typicalUsd"]);
    rig.nothing_sent();
    // Without Blow it up the whole run is cheaper.
    let no_blow = rig
        .quote(
            "squad_plan_idea",
            json!({"idea": "A habit tracker", "blow_it_up": false}),
        )
        .await;
    assert!(no_blow["worstCaseUsd"].as_f64().unwrap() < worst);
    assert_eq!(no_blow["stages"]["blowItUpWorstCaseUsd"], 0.0);
}

#[tokio::test]
async fn a_code_quote_reports_the_pack_and_the_caching_figure() {
    let rig = rig().await;
    let repo = repo(rig.cwd.path(), "demo", 0);
    let q = rig
        .quote("squad_code_review", json!({"repo_path": repo}))
        .await;
    assert_eq!(q["pack"]["files"], 4);
    assert!(q["pack"]["tokens"].as_u64().unwrap() > 0);
    assert!(!q["notes"].as_array().unwrap().is_empty());
    assert!(q["worstCaseUsd"].as_f64().unwrap() > 1.0);
    rig.nothing_sent();
}

// ---- money gates ----

#[tokio::test]
async fn no_ceiling_is_a_quote_only_and_sends_nothing() {
    let rig = rig().await;
    let (value, run) = rig
        .start(Tool::PlanIdea, json!({"idea": "x"}))
        .await
        .unwrap();
    assert!(run.is_none());
    assert_eq!(value["started"], false);
    assert!(value["message"].as_str().unwrap().contains("quote only"));
    assert!(value["receiptId"].is_string());
    assert!(value.get("runId").is_none());
    rig.nothing_sent();
}

#[tokio::test]
async fn a_ceiling_below_the_complete_worst_case_refuses() {
    let rig = rig().await;
    let worst = rig.quote("squad_plan_idea", json!({"idea": "x"})).await["worstCaseUsd"]
        .as_f64()
        .unwrap();
    let err = rig
        .start(Tool::PlanIdea, json!({"idea": "x", "max_usd": worst * 0.5}))
        .await
        .unwrap_err();
    assert_eq!(err_code(&err), "OVER_MAX_USD", "{err:?}");
    assert!(
        err.message.contains("above your max_usd"),
        "{}",
        err.message
    );
    // Writers alone would fit; the complete worst case does not.
    let writers =
        rig.quote("squad_plan_idea", json!({"idea": "x"})).await["stages"]["writers"]["totalUsd"]
            .as_f64()
            .unwrap();
    assert!(writers < worst);
    let err = rig
        .start(
            Tool::PlanIdea,
            json!({"idea": "x", "max_usd": writers + 0.01}),
        )
        .await
        .unwrap_err();
    assert_eq!(err_code(&err), "OVER_MAX_USD");
    rig.nothing_sent();
}

#[tokio::test]
async fn above_the_confirm_threshold_a_run_needs_the_flag() {
    let rig = rig_with(&[], |o| {
        o.allow_self_confirm = false;
        o.confirm_usd = 2.0;
    })
    .await;
    let q = rig
        .quote("squad_plan_idea", json!({"idea": "x", "max_usd": 100}))
        .await;
    assert!(q["worstCaseUsd"].as_f64().unwrap() > 2.0);
    assert_eq!(q["confirm"]["aboveThreshold"], true);
    assert_eq!(q["confirm"]["selfConfirmEnabled"], false);
    let err = rig
        .start(Tool::PlanIdea, json!({"idea": "x", "max_usd": 100}))
        .await
        .unwrap_err();
    assert_eq!(err_code(&err), "NEEDS_SELF_CONFIRM");
    assert!(err.message.contains("--allow-self-confirm"));
    assert!(err.data.as_ref().unwrap()["quote"]["worstCaseUsd"].is_number());
    rig.nothing_sent();

    // The same run under the threshold needs no flag.
    let rig = rig_with(&[], |o| {
        o.allow_self_confirm = false;
        o.confirm_usd = 1000.0;
    })
    .await;
    plan_server(&rig.server, 0);
    let (value, run) = rig
        .start(Tool::PlanIdea, json!({"idea": "x", "max_usd": 100}))
        .await
        .unwrap();
    assert_eq!(value["started"], true);
    let result = rig.finished(&run.unwrap().id).await;
    assert_eq!(result["status"], "completed", "{result}");

    // And with the flag, above the threshold, it starts.
    let rig = rig_with(&[], |o| {
        o.allow_self_confirm = true;
        o.confirm_usd = 0.01;
    })
    .await;
    plan_server(&rig.server, 0);
    let (value, run) = rig
        .start(Tool::PlanIdea, json!({"idea": "x", "max_usd": 100}))
        .await
        .unwrap();
    assert_eq!(value["started"], true);
    assert_eq!(rig.finished(&run.unwrap().id).await["status"], "completed");
}

#[tokio::test]
async fn the_daily_cap_always_applies() {
    let rig = rig_with(&[("SQUAD_DAILY_MAX_USD", "0.5")], |_| {}).await;
    let q = rig
        .quote("squad_plan_idea", json!({"idea": "x", "max_usd": 100}))
        .await;
    assert_eq!(q["dailyCap"]["fits"], false);
    assert_eq!(q["wouldStart"], false);
    let err = rig
        .start(Tool::PlanIdea, json!({"idea": "x", "max_usd": 100}))
        .await
        .unwrap_err();
    assert_eq!(err_code(&err), "DAILY_CAP");
    assert!(err.message.contains("daily cap"), "{}", err.message);
    rig.nothing_sent();
    // Spend already counted today also counts.
    let rig = rig_with(&[("SQUAD_DAILY_MAX_USD", "150")], |_| {}).await;
    rig.ledger
        .lock()
        .unwrap()
        .reserve(149_990_000, 150_000_000)
        .unwrap();
    let err = rig
        .start(Tool::PlanIdea, json!({"idea": "x", "max_usd": 100}))
        .await
        .unwrap_err();
    assert_eq!(err_code(&err), "DAILY_CAP");
    rig.nothing_sent();
}

#[tokio::test]
async fn a_stage_that_would_pass_the_ceiling_does_not_start() {
    // The up-front bound passes, but the real combine is priced from the real text and the run
    // stops if spent plus that price would pass max_usd. Here the writers are dear to settle.
    let rig = rig().await;
    plan_server(&rig.server, 0);
    for (nick, model) in MODELS {
        rig.server
            .behave(model, Reply::Text(full_prd(nick, 260)), 0, Some(3.0));
    }
    let worst = rig.quote("squad_plan_idea", json!({"idea": "x"})).await["worstCaseUsd"]
        .as_f64()
        .unwrap();
    let (_, run) = rig
        .start(Tool::PlanIdea, json!({"idea": "x", "max_usd": worst}))
        .await
        .unwrap();
    let result = rig.finished(&run.unwrap().id).await;
    assert_eq!(result["status"], "failed", "{result}");
    assert!(
        result["members"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["path"].is_string()),
        "the writers' PRDs are kept"
    );
    let status = rig
        .backend
        .run_status(result["runId"].as_str().unwrap())
        .unwrap();
    assert!(
        status["error"].as_str().unwrap().contains("max_usd"),
        "{status}"
    );
}

// ---- paths ----

#[tokio::test]
async fn repo_paths_are_confined_and_symlinks_do_not_escape() {
    let rig = rig().await;
    let inside = repo(rig.cwd.path(), "inside", 0);
    let outside_dir = tempfile::tempdir().unwrap();
    let outside = repo(outside_dir.path(), "outside", 0);
    // Allowed: absolute and relative.
    rig.quote("squad_code_review", json!({"repo_path": inside}))
        .await;
    rig.quote("squad_code_review", json!({"repo_path": "inside"}))
        .await;
    let quote = |p: Value| {
        let b = rig.backend.clone();
        async move {
            b.quote(
                serde_json::from_value(
                    json!({"tool": "squad_code_review", "args": {"repo_path": p}}),
                )
                .unwrap(),
            )
            .await
        }
    };
    let e = quote(json!(outside)).await.unwrap_err();
    assert_eq!(e.code, "PATH_NOT_ALLOWED", "{e:?}");
    // `..` traversal.
    let e = quote(json!(inside.join("../../..").to_string_lossy()))
        .await
        .unwrap_err();
    assert_eq!(e.code, "PATH_NOT_ALLOWED");
    // A symlink inside the allowed root that points outside.
    std::os::unix::fs::symlink(&outside, rig.cwd.path().join("link")).unwrap();
    let e = quote(json!("link")).await.unwrap_err();
    assert_eq!(e.code, "PATH_NOT_ALLOWED", "{e:?}");
    // A missing folder, a file, an empty string.
    assert_eq!(quote(json!("nope")).await.unwrap_err().code, "NOT_FOUND");
    assert_eq!(
        quote(json!("inside/README.md")).await.unwrap_err().code,
        "INVALID_ARGUMENT"
    );
    assert_eq!(quote(json!("")).await.unwrap_err().code, "INVALID_ARGUMENT");
    // Focus entries are repo-relative and never climb.
    for bad in [json!(["../x"]), json!(["/etc"]), json!([""])] {
        let e = rig
            .backend
            .quote(serde_json::from_value(json!({"tool": "squad_code_review", "args": {"repo_path": "inside", "focus": bad}})).unwrap())
            .await
            .unwrap_err();
        assert_eq!(e.code, "INVALID_ARGUMENT", "{bad}");
    }
    rig.nothing_sent();
}

#[tokio::test]
async fn allow_path_adds_a_root_and_a_pack_never_reads_a_secret_or_a_link() {
    let outer = tempfile::tempdir().unwrap();
    let extra = repo(outer.path(), "extra", 0);
    std::fs::write(
        extra.join(".env"),
        // Joined here so that this file itself is not left out of a code review.
        concat!(
            "OPENROUTER_API_KEY=sk-",
            "or-v1-abcdefabcdefabcdefabcdefabcdefabcdefabcdef\n"
        ),
    )
    .unwrap();
    std::fs::write(outer.path().join("secret.txt"), "top secret").unwrap();
    std::os::unix::fs::symlink(outer.path().join("secret.txt"), extra.join("alias.txt")).unwrap();
    let extra_for_opts = outer.path().to_path_buf();
    let rig = rig_with(&[], move |o| o.allow_paths = vec![extra_for_opts]).await;
    let q = rig
        .quote("squad_code_review", json!({"repo_path": extra}))
        .await;
    assert_eq!(
        q["pack"]["files"], 4,
        "README, manifest, source and test only: {q}"
    );
    assert!(
        q["pack"]["skippedFiles"].as_u64().unwrap() >= 1,
        "the .env is left out: {q}"
    );
    // The working folder is no longer allowed on its own.
    let own = repo(rig.cwd.path(), "mine", 0);
    let e = rig
        .backend
        .quote(
            serde_json::from_value(
                json!({"tool": "squad_code_review", "args": {"repo_path": own}}),
            )
            .unwrap(),
        )
        .await
        .unwrap_err();
    assert_eq!(e.code, "PATH_NOT_ALLOWED");
}

// ---- fit ----

#[tokio::test]
async fn a_model_that_does_not_fit_is_reported_and_the_choice_decides() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |id, entry| {
        if id == MODELS[0].1 {
            entry["context_length"] = json!(40_000);
            entry["top_provider"]["context_length"] = json!(40_000);
        }
    });
    code_server(&server, 0, false);
    let rig = rig_on(server, &[], |_| {});
    let repo = repo(rig.cwd.path(), "big", 160);

    // The quote shows the problem and the proposed swap; nothing is priced past it.
    let q = rig
        .quote("squad_code_review", json!({"repo_path": repo}))
        .await;
    assert_eq!(q["fit"]["ok"], false, "{q}");
    assert_eq!(q["fit"]["tooSmall"][0]["who"], "gemini");
    assert_eq!(q["fit"]["canSwap"], true);
    assert_eq!(q["fit"]["proposedSwaps"][0]["from"], MODELS[0].1);
    assert_eq!(q["wouldStart"], false);
    assert!(q["fit"]["choices"].is_object());

    // The default is "fail" with a clear error that carries the same report.
    let e = rig
        .start(Tool::CodeReview, json!({"repo_path": repo, "max_usd": 100}))
        .await
        .unwrap_err();
    assert_eq!(e.code, "FIT_PROBLEM");
    assert!(e.message.contains("fit"), "{}", e.message);
    assert_eq!(
        e.data.as_ref().unwrap()["fit"]["tooSmall"][0]["who"],
        "gemini"
    );
    rig.nothing_sent();

    // "swap" prices again with the proposed model, and the run uses it.
    let q = rig
        .quote(
            "squad_code_review",
            json!({"repo_path": repo, "fit": "swap"}),
        )
        .await;
    assert_eq!(q["fit"]["ok"], true);
    assert_eq!(q["fit"]["applied"], "swap");
    let to = q["fit"]["swaps"][0]["to"].as_str().unwrap().to_owned();
    let (_, run) = rig
        .start(
            Tool::CodeReview,
            json!({"repo_path": repo, "fit": "swap", "max_usd": 100, "blow_it_up": false}),
        )
        .await
        .unwrap();
    let result = rig.finished(&run.unwrap().id).await;
    assert_eq!(result["status"], "completed", "{result}");
    assert_eq!(rig.server.chat_requests(MODELS[0].1), 0);
    assert!(rig.server.chat_requests(&to) >= 1);
}

#[tokio::test]
async fn no_tests_shrinks_the_pack_and_prices_again() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |id, entry| {
        if id == MODELS[0].1 {
            entry["context_length"] = json!(70_000);
            entry["top_provider"]["context_length"] = json!(70_000);
        }
    });
    let rig = rig_on(server, &[], |_| {});
    let root = repo(rig.cwd.path(), "demo", 0);
    std::fs::write(
        root.join("tests/big.rs"),
        "// padding for the tests\n".repeat(150 * 1024 / 25),
    )
    .unwrap();
    let q = rig
        .quote("squad_code_review", json!({"repo_path": root}))
        .await;
    assert_eq!(q["fit"]["ok"], false);
    assert_eq!(q["fit"]["hasTests"], true);
    let before = q["fit"]["packTokens"].as_u64().unwrap();
    let q = rig
        .quote(
            "squad_code_review",
            json!({"repo_path": root, "fit": "no_tests"}),
        )
        .await;
    assert_eq!(q["fit"]["ok"], true, "{q}");
    assert_eq!(q["fit"]["applied"], "no_tests");
    assert!(q["pack"]["tokens"].as_u64().unwrap() < before / 2);
}

#[tokio::test]
async fn a_pack_cut_at_the_size_cap_says_why_leaving_out_the_tests_cannot_help() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |id, entry| {
        if id == MODELS[0].1 {
            entry["context_length"] = json!(70_000);
            entry["top_provider"]["context_length"] = json!(70_000);
        }
    });
    let rig = rig_on(server, &[], |_| {});
    let root = repo(rig.cwd.path(), "demo", 0);
    // The cap skips file by file: the test must be bigger than the room left (about 40 KB).
    std::fs::write(
        root.join("tests/it.rs"),
        "// a long test file\n".repeat(5_000),
    )
    .unwrap();
    for i in 0..8 {
        // About 900 KB each: eight of them pass the six MB cap before the tests are read.
        std::fs::write(
            root.join(format!("src/big{i}.rs")),
            "let value = 12345;\n".repeat(47_000),
        )
        .unwrap();
    }
    let q = rig
        .quote(
            "squad_plan_feature",
            json!({"repo_path": root, "feature": "Add a dark mode"}),
        )
        .await;
    assert_eq!(q["fit"]["ok"], false, "{q}");
    assert_eq!(q["fit"]["hasTests"], false);
    assert_eq!(q["fit"]["testsCutBySize"], 1);
    let choice = q["fit"]["choices"]["no_tests"].as_str().unwrap();
    assert!(
        choice.starts_with("not possible: the pack reached"),
        "{choice}"
    );
    let message = q["blockers"][0]["message"].as_str().unwrap();
    assert!(message.contains("focus"), "{message}");
    // Focus still lists the tests elsewhere, so the offer must not say nothing else is read.
    assert!(
        message.contains("tests elsewhere are listed by path and test name"),
        "{message}"
    );
    assert!(!message.contains("no_tests"), "{message}");
    // Swap is offered exactly when the report has one.
    assert_eq!(
        message.contains("fit: \"swap\""),
        q["fit"]["canSwap"].as_bool().unwrap(),
        "{message}"
    );
    assert!(
        !q["fit"]["howToChoose"]
            .as_str()
            .unwrap()
            .contains("no_tests")
    );
    assert!(
        message.contains("Leaving out the tests cannot help"),
        "{message}"
    );
    // Naming the folders that matter brings the pack back inside every window.
    let q = rig
        .quote(
            "squad_plan_feature",
            json!({"repo_path": root, "feature": "Add a dark mode", "focus": ["src/lib.rs", "README.md"]}),
        )
        .await;
    assert_eq!(q["fit"]["ok"], true, "{q}");
    assert_eq!(q["pack"]["files"], 2, "{q}");
    rig.nothing_sent();
}

#[tokio::test]
async fn plan_feature_focus_must_stay_inside_the_repo() {
    let rig = rig().await;
    let root = repo(rig.cwd.path(), "inside", 0);
    for bad in [json!(["../x"]), json!(["/etc"]), json!([""])] {
        let e = rig
            .backend
            .quote(serde_json::from_value(json!({"tool": "squad_plan_feature", "args": {"repo_path": root, "feature": "Add a dark mode", "focus": bad}})).unwrap())
            .await
            .unwrap_err();
        assert_eq!(e.code, "INVALID_ARGUMENT", "{bad}");
    }
    // `.` is the whole repository and an inner `./` is dropped.
    let files = |focus: Value| {
        let rig = &rig;
        let root = root.clone();
        async move {
            rig.quote(
                "squad_plan_feature",
                json!({"repo_path": root, "feature": "Add a dark mode", "focus": focus}),
            )
            .await["pack"]["files"]
                .as_u64()
                .unwrap()
        }
    };
    assert_eq!(files(json!(["."])).await, files(json!([])).await);
    assert_eq!(files(json!(["src/./lib.rs"])).await, 1);
    // The 200-entry limit counts what was sent, not what is left after `.` is folded.
    let many: Vec<&str> = vec!["."; 201];
    let e = rig
        .backend
        .quote(serde_json::from_value(json!({"tool": "squad_plan_feature", "args": {"repo_path": root, "feature": "Add a dark mode", "focus": many}})).unwrap())
        .await
        .unwrap_err();
    assert_eq!(e.code, "INVALID_ARGUMENT");
    rig.nothing_sent();
}

// ---- end to end, one per tool ----

#[tokio::test]
async fn plan_idea_runs_end_to_end_and_locks_its_folder_while_it_writes() {
    let rig = rig().await;
    plan_server(&rig.server, 400);
    let (value, run) = rig
        .start(
            Tool::PlanIdea,
            json!({"idea": "A habit tracker", "max_usd": 100, "request_id": "plan-1"}),
        )
        .await
        .unwrap();
    let run = run.unwrap();
    assert_eq!(value["started"], true);
    assert!(value["runId"].as_str().unwrap().starts_with("run-"));
    // While it runs, the run folder is held by an advisory lock.
    let mut folder = None;
    for _ in 0..100 {
        folder = rig.backend.run_status(&run.id).unwrap()["folder"]
            .as_str()
            .map(PathBuf::from);
        if folder.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let folder = folder.expect("a run folder");
    let lock = std::fs::OpenOptions::new()
        .write(true)
        .open(folder.join(".squad-run.lock"))
        .unwrap();
    assert!(
        lock.try_lock().is_err(),
        "another process cannot take the run folder"
    );
    drop(lock);

    let result = rig.finished(&run.id).await;
    assert_eq!(result["status"], "completed", "{result}");
    assert_eq!(result["mode"], "plan");
    let final_path = result["finalPath"].as_str().unwrap();
    assert!(final_path.ends_with("-ultimate-v2.prd.md"), "{final_path}");
    assert!(
        result["finalText"]
            .as_str()
            .unwrap()
            .contains("Patched scope section")
    );
    assert_eq!(result["members"].as_array().unwrap().len(), 6);
    assert!(result["findings"]["found"].as_u64().is_some(), "{result}");
    assert!(result["costUsd"].as_f64().unwrap() > 0.1);
    assert!(result["notice"].as_str().unwrap().contains("not evidence"));
    assert!(
        !folder.join(".squad-run.lock").exists(),
        "the lock is released"
    );
    // The idempotent replay found the run; the list shows it.
    let list = rig.backend.runs_list();
    assert_eq!(list["runs"][0]["runId"], run.id.as_str());
    assert_eq!(list["runs"][0]["status"], "completed");
    // The saved folder is also listed and readable by id after the process is gone.
    let saved = list["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["status"] == "saved")
        .unwrap();
    let again = rig
        .backend
        .run_result(saved["runId"].as_str().unwrap())
        .unwrap();
    assert!(
        again["finalText"]
            .as_str()
            .unwrap()
            .contains("Patched scope section")
    );
    assert!(rig.backend.run_result("saved:prds/../../etc").is_err());
}

#[tokio::test]
async fn code_review_runs_end_to_end_with_the_final_file() {
    let rig = rig().await;
    code_server(&rig.server, 0, false);
    let root = repo(rig.cwd.path(), "demo", 0);
    let (_, run) = rig
        .start(
            Tool::CodeReview,
            json!({"repo_path": root, "focus": ["src", "README.md"], "max_usd": 100}),
        )
        .await
        .unwrap();
    let result = rig.finished(&run.unwrap().id).await;
    assert_eq!(result["status"], "completed", "{result}");
    assert_eq!(result["mode"], "review");
    let final_path = result["finalPath"].as_str().unwrap();
    assert!(
        final_path.ends_with("demo-code-review/demo-code-review.prd.md"),
        "{final_path}"
    );
    assert!(
        result["finalText"]
            .as_str()
            .unwrap()
            .contains("Patched bugs section")
    );
    let pack =
        std::fs::read_to_string(Path::new(result["folder"].as_str().unwrap()).join("code-pack.md"))
            .unwrap();
    assert!(
        pack.contains("src/lib.rs") && !pack.contains("=== tests/it.rs"),
        "focus limits the pack"
    );
}

#[tokio::test]
async fn plan_feature_runs_end_to_end_and_can_include_a_review() {
    let rig = rig().await;
    code_server(&rig.server, 0, true);
    let root = repo(rig.cwd.path(), "demo", 0);
    // An earlier review exists for the repo.
    let review_dir = rig.cwd.path().join("squad-prds/demo-code-review");
    std::fs::create_dir_all(&review_dir).unwrap();
    std::fs::write(
        review_dir.join("demo-code-review.prd.md"),
        "# Earlier review\nThe lock is global.\n",
    )
    .unwrap();
    let q = rig
        .quote(
            "squad_plan_feature",
            json!({"repo_path": root, "feature": "Add a dark mode", "include_review": true}),
        )
        .await;
    assert_eq!(q["usedPriorReview"], true);
    let (_, run) = rig
        .start(Tool::PlanFeature, json!({"repo_path": root, "feature": "Add a dark mode", "focus": ["src", "README.md"], "include_review": true, "max_usd": 100}))
        .await
        .unwrap();
    let result = rig.finished(&run.unwrap().id).await;
    assert_eq!(result["status"], "completed", "{result}");
    assert_eq!(result["mode"], "feature");
    assert!(
        result["finalPath"]
            .as_str()
            .unwrap()
            .ends_with("-newfeature.prd.md")
    );
    let bodies = rig.server.chat_bodies();
    assert!(bodies.iter().any(|b| {
        b["messages"][1]["content"]
            .as_str()
            .is_some_and(|u| u.contains("The lock is global."))
    }));
    let pack =
        std::fs::read_to_string(Path::new(result["folder"].as_str().unwrap()).join("code-pack.md"))
            .unwrap();
    assert!(
        pack.contains("src/lib.rs") && !pack.contains("=== tests/it.rs"),
        "focus limits the pack"
    );
}

#[tokio::test]
async fn debate_runs_end_to_end_with_log_and_summary() {
    let rig = rig().await;
    debate_server(&rig.server);
    let args = json!({"question": "Tabs or spaces?", "rounds": 2, "max_usd": 50});
    let q = rig.quote("squad_debate", args.clone()).await;
    assert_eq!(q["rounds"], 2);
    assert!(q["stages"]["summaryWorstCaseUsd"].as_f64().unwrap() > 0.0);
    let (_, run) = rig.start(Tool::Debate, args).await.unwrap();
    let result = rig.finished(&run.unwrap().id).await;
    assert_eq!(result["status"], "completed", "{result}");
    assert_eq!(result["mode"], "debate");
    assert_eq!(result["turnsArgued"], 4);
    assert_eq!(result["winner"]["side"], "B");
    let log = result["logPath"].as_str().unwrap();
    assert!(log.contains("squad-debates/") && log.ends_with("-debate-log.md"));
    assert!(result["logText"].as_str().unwrap().contains("Debater A"));
    assert!(
        result["summaryText"]
            .as_str()
            .unwrap()
            .contains("Spaces win")
    );
    assert!(Path::new(result["summaryPath"].as_str().unwrap()).is_file());
    // Without a summary there is no second call and no summary file.
    let rig = rig_with(&[], |_| {}).await;
    debate_server(&rig.server);
    let (_, run) = rig
        .start(
            Tool::Debate,
            json!({"question": "Tabs or spaces?", "rounds": 1, "summarize": false, "max_usd": 50}),
        )
        .await
        .unwrap();
    let result = rig.finished(&run.unwrap().id).await;
    assert_eq!(result["status"], "completed", "{result}");
    assert!(result["summaryPath"].is_null());
    // The same model twice is refused.
    let e = rig
        .start(
            Tool::Debate,
            json!({"question": "x", "model_a": MODELS[0].1, "model_b": MODELS[0].1}),
        )
        .await
        .unwrap_err();
    assert_eq!(e.code, "INVALID_ARGUMENT");
}

#[tokio::test]
async fn roster_lists_models_prices_windows_vision_and_the_budget() {
    let rig = rig().await;
    let r = rig.backend.roster().await.unwrap();
    let models = r["models"].as_array().unwrap();
    let gemini = models.iter().find(|m| m["nick"] == "gemini").unwrap();
    assert_eq!(gemini["priced"], true);
    assert_eq!(gemini["contextTokens"], 1_000_000);
    assert_eq!(gemini["vision"], true);
    assert!((gemini["promptUsdPerMillion"].as_f64().unwrap() - 1.0).abs() < 1e-9);
    assert!(models.iter().any(|m| m["role"] == "leader"));
    assert_eq!(r["dailyBudget"]["capUsd"], 150.0);
    assert_eq!(r["dailyBudget"]["remainingUsd"], 150.0);
    assert!(r["allowedPaths"].as_array().unwrap().len() == 1);
    assert!(r["notYetBuilt"].as_array().unwrap().is_empty(), "{r}");
    assert!(
        r["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t == "squad_design_review")
    );
}

// ---- idempotency, receipts, cancel ----

#[tokio::test]
async fn a_request_id_makes_a_retry_idempotent() {
    let rig = rig().await;
    plan_server(&rig.server, 300);
    let args = json!({"idea": "A habit tracker", "max_usd": 100, "request_id": "retry-me-1"});
    let (first, run) = rig.start(Tool::PlanIdea, args.clone()).await.unwrap();
    let (second, again) = rig.start(Tool::PlanIdea, args.clone()).await.unwrap();
    assert_eq!(first["runId"], second["runId"]);
    assert_eq!(second["idempotentReplay"], true);
    assert_eq!(run.unwrap().id, again.unwrap().id);
    // The same id with other arguments is an error, not a second run.
    let e = rig
        .start(
            Tool::PlanIdea,
            json!({"idea": "Something else", "max_usd": 100, "request_id": "retry-me-1"}),
        )
        .await
        .unwrap_err();
    assert_eq!(e.code, "REQUEST_ID_REUSED");
    rig.finished(first["runId"].as_str().unwrap()).await;
    // One run, six writers: a replay sent nothing more.
    let live: Vec<_> = rig.backend.runs_list()["runs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["status"] != "saved")
        .cloned()
        .collect();
    assert_eq!(live.len(), 1);
    assert_eq!(
        rig.server.chat_requests(MODELS[0].1),
        2,
        "one writer call and one attack, never a second writer call"
    );
    // A malformed id is refused.
    let e = rig
        .start(
            Tool::PlanIdea,
            json!({"idea": "x", "request_id": "has spaces"}),
        )
        .await
        .unwrap_err();
    assert_eq!(e.code, "INVALID_ARGUMENT");
}

#[tokio::test]
async fn a_receipt_binds_to_its_arguments_and_works_once() {
    let rig = rig().await;
    plan_server(&rig.server, 0);
    let q = rig.quote("squad_plan_idea", json!({"idea": "A"})).await;
    let receipt = q["receiptId"].as_str().unwrap().to_owned();
    let other = rig
        .start(
            Tool::PlanIdea,
            json!({"idea": "B", "max_usd": 100, "receipt_id": receipt}),
        )
        .await
        .unwrap_err();
    assert_eq!(other.code, "RECEIPT_INVALID");
    assert!(other.message.contains("different arguments"));
    let unknown = rig
        .start(
            Tool::PlanIdea,
            json!({"idea": "A", "max_usd": 100, "receipt_id": "rc-nope"}),
        )
        .await
        .unwrap_err();
    assert_eq!(unknown.code, "RECEIPT_INVALID");
    let (_, run) = rig
        .start(
            Tool::PlanIdea,
            json!({"idea": "A", "max_usd": 100, "receipt_id": receipt}),
        )
        .await
        .unwrap();
    rig.finished(&run.unwrap().id).await;
    let reused = rig
        .start(
            Tool::PlanIdea,
            json!({"idea": "A", "max_usd": 100, "receipt_id": receipt}),
        )
        .await
        .unwrap_err();
    assert!(
        reused.message.contains("already used"),
        "{}",
        reused.message
    );
}

#[tokio::test]
async fn cancel_stops_the_writers_and_never_starts_the_combine() {
    let rig = rig().await;
    plan_server(&rig.server, 5000);
    let (_, run) = rig
        .start(Tool::PlanIdea, json!({"idea": "A", "max_usd": 100}))
        .await
        .unwrap();
    let run = run.unwrap();
    for _ in 0..100 {
        if rig.server.chat_bodies().len() == 6 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(
        rig.backend.run_result(&run.id).is_err(),
        "not ready while running"
    );
    let cancelled = rig.backend.run_cancel(&run.id).await.unwrap();
    assert_eq!(cancelled["status"], "cancelled", "{cancelled}");
    let result = rig.backend.run_result(&run.id).unwrap();
    assert_eq!(result["status"], "cancelled");
    assert!(
        rig.server
            .chat_bodies()
            .iter()
            .all(|b| b["model"] != LEADER),
        "no combine started"
    );
    // A second cancel is harmless; an unknown run is an error.
    assert_eq!(
        rig.backend.run_cancel(&run.id).await.unwrap()["status"],
        "cancelled"
    );
    assert_eq!(
        rig.backend.run_cancel("run-nope").await.unwrap_err().code,
        "NOT_FOUND"
    );
}

#[tokio::test]
async fn every_error_code_ends_with_a_next_step() {
    let rig = rig().await;
    let b = &rig.backend;
    // A missing repo_path (required field) and an empty one name the allowed folders.
    for args in [
        json!({}),
        json!({"repo_path": ""}),
        json!({"repo_path": "nope"}),
    ] {
        let e = b.parse(Tool::CodeReview, args).unwrap_err();
        assert!(
            e.message.contains("Next: pass repo_path: an absolute path"),
            "{e:?}"
        );
        assert!(
            e.message
                .contains(&rig.cwd.path().canonicalize().unwrap().display().to_string()),
            "{e:?}"
        );
    }
    // An unknown run id says how to list runs.
    for e in [
        b.run_status("run-nope").unwrap_err(),
        b.run_result("run-nope").unwrap_err(),
        b.run_cancel("run-nope").await.unwrap_err(),
        b.run_status("saved:prds/nope").unwrap_err(),
    ] {
        assert_eq!(e.code, "NOT_FOUND");
        assert!(e.message.contains("squad_runs_list"), "{e:?}");
    }
    // Every code carries a next step, whatever its message.
    for code in [
        "INVALID_ARGUMENT",
        "MISSING_ARGUMENT",
        "NOT_FOUND",
        "PATH_NOT_ALLOWED",
        "PRICING_FAILED",
        "FIT_PROBLEM",
        "OVER_MAX_USD",
        "NEEDS_SELF_CONFIRM",
        "DAILY_CAP",
        "RECEIPT_INVALID",
        "REQUEST_ID_REUSED",
        "REQUEST_IN_PROGRESS",
        "TOO_MANY_RUNS",
        "NOT_READY",
        "INTERNAL",
    ] {
        let e = squad::mcp::backend::McpError::new(code, "Something failed.");
        assert!(e.message.contains(" Next: "), "{code}: {}", e.message);
    }
}

// ---- protocol conformance: the real binary over stdio and HTTP ----

fn write_env(dir: &Path, server: &OfflineServer) -> PathBuf {
    let (file, env) = entries(server, &[]);
    let mut text = String::new();
    for (k, v) in file {
        text.push_str(&format!("{k}={v}\n"));
    }
    for k in [
        "OPENROUTER_API_KEY",
        "OPENROUTER_BASE_URL",
        "SQUAD_JUDGE_MODEL",
        "SQUAD_FORMAT_MODEL",
        "SQUAD_FALLBACK_MODELS",
    ] {
        text.push_str(&format!("{k}={}\n", env[k]));
    }
    text.push_str(&format!("SQUAD_DATA_DIR={}\n", dir.join("data").display()));
    let path = dir.join("squad.env");
    std::fs::write(&path, text).unwrap();
    path
}

fn squad(dir: &Path, env_file: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_squad"));
    command
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", dir)
        .current_dir(dir)
        .arg("--env-file")
        .arg(env_file)
        .arg("mcp")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    command
}

const PROTOCOL: &str = "2025-11-25";

fn rpc(id: u64, method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}
fn init_params() -> Value {
    json!({"protocolVersion": PROTOCOL, "capabilities": {}, "clientInfo": {"name": "squad mcp test", "version": "1"}})
}

struct Stdio_ {
    child: Child,
    lines: tokio::io::Lines<BufReader<tokio::process::ChildStdout>>,
    stdin: tokio::process::ChildStdin,
    progress: Vec<Value>,
}
impl Stdio_ {
    async fn start(dir: &Path, env_file: &Path) -> Self {
        let mut child = squad(dir, env_file, &["--allow-self-confirm"])
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let lines = BufReader::new(child.stdout.take().unwrap()).lines();
        Self {
            child,
            lines,
            stdin,
            progress: Vec::new(),
        }
    }
    async fn send(&mut self, value: Value) {
        self.stdin
            .write_all(format!("{value}\n").as_bytes())
            .await
            .unwrap();
        self.stdin.flush().await.unwrap();
    }
    async fn read(&mut self) -> Value {
        let line = tokio::time::timeout(Duration::from_secs(60), self.lines.next_line())
            .await
            .expect("a line in time")
            .unwrap()
            .expect("the server is alive");
        serde_json::from_str(&line).unwrap_or_else(|_| panic!("not JSON: {line}"))
    }
    /// The response with this id; progress notifications seen on the way are kept.
    async fn call(&mut self, id: u64, method: &str, params: Value) -> Value {
        self.send(rpc(id, method, params)).await;
        self.response(id).await
    }
    async fn response(&mut self, id: u64) -> Value {
        loop {
            let message = self.read().await;
            if message["method"] == "notifications/progress" {
                self.progress.push(message);
            } else if message["id"] == id {
                return message;
            }
        }
    }
    async fn open(&mut self) -> Value {
        let init = self.call(1, "initialize", init_params()).await;
        self.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
            .await;
        init
    }
}

const TOOLS: [&str; 11] = [
    "squad_code_review",
    "squad_debate",
    "squad_design_review",
    "squad_plan_feature",
    "squad_plan_idea",
    "squad_quote",
    "squad_roster",
    "squad_run_cancel",
    "squad_run_result",
    "squad_run_status",
    "squad_runs_list",
];

fn check_tools(list: &Value) {
    // Captured from main 19274acfe; both default stdio and HTTP must match.
    let expected: Value =
        serde_json::from_str(include_str!("fixtures/mcp-default-tools.json")).unwrap();
    assert_eq!(list["result"], expected);
    let tools = list["result"]["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("{list}"));
    let mut names: Vec<_> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    names.sort_unstable();
    assert_eq!(names, TOOLS);
    for tool in tools {
        assert_eq!(tool["inputSchema"]["type"], "object", "{tool}");
        assert!(tool["description"].as_str().unwrap().len() > 40);
    }
    // Every property of every tool is described, and the shared start parameters read the same everywhere.
    for tool in tools {
        let empty = serde_json::Map::new();
        let props = tool["inputSchema"]["properties"]
            .as_object()
            .unwrap_or(&empty);
        for (field, schema) in props {
            assert!(
                schema["description"].as_str().is_some_and(|d| d.len() > 10),
                "{} property {field} has no description: {schema}",
                tool["name"]
            );
        }
        if tool["name"].as_str().unwrap().starts_with("squad_") {
            for (name, text) in squad::mcp::SHARED_PARAMS {
                if let Some(p) = props.get(*name) {
                    assert_eq!(p["description"], *text, "{} {name}", tool["name"]);
                }
            }
        }
    }
    let by = |n: &str| tools.iter().find(|t| t["name"] == n).unwrap();
    for (name, fields) in [
        (
            "squad_plan_idea",
            vec!["idea", "blow_it_up", "max_usd", "request_id"],
        ),
        (
            "squad_plan_feature",
            vec![
                "repo_path",
                "feature",
                "focus",
                "include_review",
                "fit",
                "max_usd",
            ],
        ),
        (
            "squad_code_review",
            vec!["repo_path", "focus", "fit", "max_usd"],
        ),
        (
            "squad_design_review",
            vec!["url", "repo_path", "blow_it_up", "fit", "max_usd"],
        ),
        (
            "squad_debate",
            vec![
                "question",
                "model_a",
                "model_b",
                "judge",
                "rounds",
                "summarize",
                "max_usd",
            ],
        ),
        ("squad_quote", vec!["tool", "args"]),
        ("squad_run_status", vec!["run_id"]),
    ] {
        for field in fields {
            assert!(
                by(name)["inputSchema"]["properties"][field].is_object(),
                "{name}.{field}"
            );
        }
    }
    // Required fields stay in the schema even though serde treats them as optional.
    for (name, field) in [
        ("squad_plan_idea", "idea"),
        ("squad_plan_feature", "repo_path"),
        ("squad_plan_feature", "feature"),
        ("squad_code_review", "repo_path"),
        ("squad_design_review", "url"),
        ("squad_debate", "question"),
    ] {
        let required = by(name)["inputSchema"]["required"].to_string();
        assert!(
            required.contains(field),
            "{name} requires {field}: {required}"
        );
    }
    assert!(
        by("squad_roster")["annotations"]["readOnlyHint"]
            .as_bool()
            .unwrap()
    );
}

#[tokio::test]
async fn stdio_conformance_initialize_list_call_progress_and_cancel() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    plan_server(&server, 0);
    let dir = tempfile::tempdir().unwrap();
    let env_file = write_env(dir.path(), &server);
    let mut c = Stdio_::start(dir.path(), &env_file).await;
    let init = c.open().await;
    assert_eq!(init["result"]["serverInfo"]["name"], "squad");
    assert!(init["result"]["capabilities"]["tools"].is_object());
    assert!(
        init["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("squad_quote")
    );
    check_tools(&c.call(2, "tools/list", json!({})).await);

    // A call: the roster.
    let roster = c
        .call(
            3,
            "tools/call",
            json!({"name": "squad_roster", "arguments": {}}),
        )
        .await;
    assert_ne!(roster["result"]["isError"], true, "{roster}");
    assert!(
        roster["result"]["structuredContent"]["models"]
            .as_array()
            .unwrap()
            .len()
            >= 6,
        "{roster}"
    );

    // A quote is read-only.
    let quote = c
        .call(4, "tools/call", json!({"name": "squad_quote", "arguments": {"tool": "squad_plan_idea", "args": {"idea": "A habit tracker"}}}))
        .await;
    assert!(
        quote["result"]["structuredContent"]["worstCaseUsd"]
            .as_f64()
            .unwrap()
            > 0.0,
        "{quote}"
    );
    assert!(server.chat_bodies().is_empty());

    // A refused start is a tool error with a code, not a protocol error.
    let refused = c
        .call(
            5,
            "tools/call",
            json!({"name": "squad_plan_idea", "arguments": {"idea": "x", "max_usd": 0.01}}),
        )
        .await;
    assert_eq!(refused["result"]["isError"], true, "{refused}");
    assert_eq!(
        refused["result"]["structuredContent"]["code"],
        "OVER_MAX_USD"
    );

    // A bad argument.
    let bad = c
        .call(
            6,
            "tools/call",
            json!({"name": "squad_plan_idea", "arguments": {"nope": 1}}),
        )
        .await;
    assert!(
        bad["error"].is_object() || bad["result"]["isError"] == true,
        "{bad}"
    );

    // A run with wait and a progress token: one notification per phase step, then the result.
    let done = c
        .call(
            7,
            "tools/call",
            json!({"name": "squad_plan_idea", "arguments": {"idea": "A habit tracker", "max_usd": 100, "wait": true}, "_meta": {"progressToken": "p1"}}),
        )
        .await;
    let result = &done["result"]["structuredContent"];
    assert_eq!(result["status"], "completed", "{done}");
    let phases: Vec<String> = c
        .progress
        .iter()
        .map(|m| m["params"]["message"].as_str().unwrap().to_owned())
        .collect();
    assert!(
        c.progress
            .iter()
            .all(|m| m["params"]["progressToken"] == "p1")
    );
    for expected in [
        "[writers] Writer landed",
        "[combine] The Squad Leader is combining",
        "[blow-it-up] Every writer is attacking",
        "[ruling]",
    ] {
        assert!(
            phases.iter().any(|p| p.starts_with(expected)),
            "no `{expected}` in {phases:#?}"
        );
    }
    let numbers: Vec<f64> = c
        .progress
        .iter()
        .map(|m| m["params"]["progress"].as_f64().unwrap())
        .collect();
    assert!(
        numbers.windows(2).all(|w| w[0] < w[1]),
        "progress only goes up: {numbers:?}"
    );

    // Cancel: start a slow run with wait, then cancel the request.
    server.behave(
        MODELS[0].1,
        Reply::Text(full_prd("slow", 100)),
        20_000,
        Some(0.01),
    );
    c.progress.clear();
    c.send(rpc(8, "tools/call", json!({"name": "squad_plan_idea", "arguments": {"idea": "Slow idea", "max_usd": 100, "wait": true}, "_meta": {"progressToken": "p2"}}))).await;
    loop {
        let message = c.read().await;
        if message["method"] == "notifications/progress"
            && message["params"]["message"]
                .as_str()
                .unwrap()
                .contains("Writers started")
        {
            break;
        }
    }
    c.send(json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 8, "reason": "test"}})).await;
    let mut cancelled = false;
    for n in 0..100 {
        let list = c
            .call(
                100 + n,
                "tools/call",
                json!({"name": "squad_runs_list", "arguments": {}}),
            )
            .await;
        let runs = list["result"]["structuredContent"]["runs"]
            .as_array()
            .unwrap()
            .clone();
        if runs.iter().any(|r| r["status"] == "cancelled") {
            cancelled = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(cancelled, "cancelling the request cancels the run");
    // The first run's combine and ruling are the leader's only two calls; the cancelled run never combined.
    assert_eq!(
        server
            .chat_bodies()
            .iter()
            .filter(|b| b["model"] == LEADER)
            .count(),
        2,
        "only the first run reached the leader"
    );
    drop(c.stdin);
    let status = tokio::time::timeout(Duration::from_secs(10), c.child.wait())
        .await
        .expect("exits when stdin closes")
        .unwrap();
    assert!(status.success(), "{status:?}");
}

/// A stdio server on an offline provider whose writers take `delay_ms`, ready for calls.
async fn waiting_rig(delay_ms: u64) -> (OfflineServer, tempfile::TempDir, PathBuf, Stdio_) {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    plan_server(&server, delay_ms);
    let dir = tempfile::tempdir().unwrap();
    let env_file = write_env(dir.path(), &server);
    let mut c = Stdio_::start(dir.path(), &env_file).await;
    c.open().await;
    (server, dir, env_file, c)
}

fn tool_call(id: u64, name: &str, arguments: Value) -> Value {
    rpc(
        id,
        "tools/call",
        json!({"name": name, "arguments": arguments, "_meta": {"progressToken": format!("t{id}")}}),
    )
}

impl Stdio_ {
    /// A tool call that must answer within 20 seconds; its structured content.
    async fn tool(&mut self, id: u64, name: &str, arguments: Value) -> Value {
        self.send(tool_call(id, name, arguments)).await;
        self.answer(id).await
    }
    async fn answer(&mut self, id: u64) -> Value {
        let message = tokio::time::timeout(Duration::from_secs(20), self.response(id))
            .await
            .unwrap_or_else(|_| panic!("no answer to request {id}"));
        message["result"]["structuredContent"].clone()
    }
    async fn start_idea(&mut self, id: u64) -> String {
        let started = self
            .tool(
                id,
                "squad_plan_idea",
                json!({"idea": "A habit tracker", "max_usd": 100}),
            )
            .await;
        let next = started["next"].as_str().unwrap();
        assert!(next.contains("wait_seconds"), "{started}");
        started["runId"].as_str().unwrap().to_owned()
    }
}

#[tokio::test]
async fn a_status_wait_answers_as_soon_as_the_run_ends() {
    let (_server, dir, env_file, mut c) = waiting_rig(1500).await;
    let run = c.start_idea(2).await;
    let now = c.tool(3, "squad_run_status", json!({"run_id": run})).await;
    assert_eq!(now["status"], "running", "no wait_seconds answers at once");
    assert!(
        now["next"].as_str().unwrap().contains("wait_seconds"),
        "{now}"
    );
    assert!(now.get("waitNote").is_none(), "{now}");

    let done = c
        .tool(
            4,
            "squad_run_status",
            json!({"run_id": run, "wait_seconds": 600}),
        )
        .await;
    assert_eq!(done["status"], "completed", "{done}");
    assert_eq!(
        done["next"],
        format!("Call squad_run_result with run_id \"{run}\". (recommended)")
    );
    assert!(
        c.progress
            .iter()
            .any(|m| m["params"]["progressToken"] == "t4"),
        "the wait reports progress"
    );

    // An ended run answers at once, and a longer wait than allowed is cut and said.
    let again = c
        .tool(
            5,
            "squad_run_status",
            json!({"run_id": run, "wait_seconds": 6000}),
        )
        .await;
    assert_eq!(again["status"], "completed", "{again}");
    assert!(
        again["waitNote"].as_str().unwrap().contains("cut to 600"),
        "{again}"
    );

    // So does a run saved by an earlier server.
    let mut later = Stdio_::start(dir.path(), &env_file).await;
    later.open().await;
    let folder = PathBuf::from(done["folder"].as_str().unwrap());
    let id = format!(
        "saved:prds/{}",
        folder.file_name().unwrap().to_string_lossy()
    );
    let saved = later
        .tool(
            2,
            "squad_run_status",
            json!({"run_id": id, "wait_seconds": 600}),
        )
        .await;
    assert_eq!(saved["status"], "saved", "{saved}");
    assert!(
        saved["next"].as_str().unwrap().contains("squad_run_result"),
        "{saved}"
    );
}

#[tokio::test]
async fn a_cancelled_status_wait_stops_sending_progress() {
    let (_server, _dir, _env_file, mut c) = waiting_rig(1500).await;
    let run = c.start_idea(2).await;
    c.send(tool_call(
        3,
        "squad_run_status",
        json!({"run_id": run, "wait_seconds": 600}),
    ))
    .await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    c.send(json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 3, "reason": "test"}})).await;
    let done = c
        .tool(
            4,
            "squad_run_status",
            json!({"run_id": run, "wait_seconds": 600}),
        )
        .await;
    assert_eq!(done["status"], "completed", "{done}");
    let tokens: Vec<&str> = c
        .progress
        .iter()
        .filter_map(|m| m["params"]["progressToken"].as_str())
        .collect();
    assert!(tokens.contains(&"t4"), "{tokens:?}");
    assert!(!tokens.contains(&"t3"), "{tokens:?}");
}

#[tokio::test]
async fn a_status_wait_ends_on_time_and_cancelling_it_leaves_the_run_alone() {
    let (_server, _dir, _env_file, mut c) = waiting_rig(120_000).await;
    let run = c.start_idea(2).await;
    let began = std::time::Instant::now();
    let held = c
        .tool(
            3,
            "squad_run_status",
            json!({"run_id": run, "wait_seconds": 1}),
        )
        .await;
    let waited = began.elapsed();
    assert!(waited >= Duration::from_secs(1), "{held}");
    // Room for a slow machine, but well short of a wait ten times as long.
    assert!(waited < Duration::from_secs(6), "{waited:?} {held}");
    assert_eq!(held["status"], "running", "{held}");

    c.send(tool_call(
        4,
        "squad_run_status",
        json!({"run_id": run, "wait_seconds": 600}),
    ))
    .await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    c.send(json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 4, "reason": "test"}})).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let after = c.tool(5, "squad_run_status", json!({"run_id": run})).await;
    assert_eq!(after["status"], "running", "{after}");

    let not_ready = c.tool(6, "squad_run_result", json!({"run_id": run})).await;
    assert_eq!(not_ready["code"], "NOT_READY", "{not_ready}");
    assert!(
        not_ready["message"]
            .as_str()
            .unwrap()
            .contains("wait_seconds"),
        "{not_ready}"
    );

    // Many waits at once do not block other calls, and one cancel of the run answers them all.
    for id in 100..140 {
        c.send(tool_call(
            id,
            "squad_run_status",
            json!({"run_id": run, "wait_seconds": 600}),
        ))
        .await;
    }
    c.send(tool_call(7, "squad_run_cancel", json!({"run_id": run})))
        .await;
    let mut waits = 0;
    tokio::time::timeout(Duration::from_secs(30), async {
        while waits < 40 {
            let message = c.read().await;
            if message["id"].as_u64().is_some_and(|id| id >= 100) {
                let status = &message["result"]["structuredContent"];
                assert_eq!(status["status"], "cancelled", "{message}");
                waits += 1;
            }
        }
    })
    .await
    .expect("every wait answers");
}

/// Ask a process this test started to stop, and give it ten seconds.
async fn stops(child: &mut Child, how: &str) {
    let status = tokio::time::timeout(Duration::from_secs(10), child.wait())
        .await
        .unwrap_or_else(|_| panic!("the server did not stop: {how}"))
        .unwrap();
    assert!(status.success(), "{how}: {status:?}");
}

async fn terminate(child: &mut Child) {
    let pid = child.id().unwrap().to_string();
    let sent = tokio::process::Command::new("kill")
        .args(["-TERM", &pid])
        .status()
        .await
        .unwrap();
    assert!(sent.success());
    stops(child, "SIGTERM").await;
}

#[tokio::test]
async fn the_server_stops_while_status_calls_are_waiting() {
    for sigterm in [false, true] {
        let (_server, _dir, _env_file, mut c) = waiting_rig(120_000).await;
        let run = c.start_idea(2).await;
        for id in 100..110 {
            c.send(tool_call(
                id,
                "squad_run_status",
                json!({"run_id": run, "wait_seconds": 600}),
            ))
            .await;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
        if sigterm {
            terminate(&mut c.child).await;
        } else {
            drop(c.stdin);
            stops(&mut c.child, "stdin closed").await;
        }
    }

    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    plan_server(&server, 120_000);
    let dir = tempfile::tempdir().unwrap();
    let env_file = write_env(dir.path(), &server);
    let (mut child, url, _token) = http_server(dir.path(), &env_file, 0o600).await;
    let mut h = Http {
        client: reqwest::Client::new(),
        url,
        token: "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4".into(),
        session: None,
    };
    h.call(1, "initialize", init_params()).await;
    h.post(
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        true,
    )
    .await;
    let (started, _) = h
        .call(2, "tools/call", json!({"name": "squad_debate", "arguments": {"question": "Tabs or spaces?", "rounds": 1, "max_usd": 50}}))
        .await;
    let run = started["result"]["structuredContent"]["runId"]
        .as_str()
        .unwrap_or_else(|| panic!("{started}"))
        .to_owned();
    let request = h
        .client
        .post(&h.url)
        .bearer_auth(&h.token)
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .header("mcp-protocol-version", PROTOCOL)
        .header("mcp-session-id", h.session.clone().unwrap())
        .body(
            tool_call(
                3,
                "squad_run_status",
                json!({"run_id": run, "wait_seconds": 600}),
            )
            .to_string(),
        );
    // The answer's headers come at once and its body when the wait ends.
    let response = tokio::time::timeout(Duration::from_secs(10), request.send())
        .await
        .expect("the wait opens")
        .unwrap();
    assert!(response.status().is_success(), "{response:?}");
    let waiting = tokio::spawn(response.text());
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!waiting.is_finished(), "the wait ended before the stop");
    terminate(&mut child).await;
    // A cut connection is as good an end as an answer: the request just must not hang.
    let _ = tokio::time::timeout(Duration::from_secs(5), waiting)
        .await
        .expect("the waiting request ends")
        .unwrap();
}

/// Start an idea run whose leader goes quiet mid-answer and read the status until it counts.
async fn live_line(rig: &Rig) {
    let (view, _) = rig
        .start(
            Tool::PlanIdea,
            json!({"idea": "A habit tracker", "max_usd": 100}),
        )
        .await
        .unwrap();
    let run = view["runId"].as_str().unwrap();
    let mut status = Value::Null;
    for _ in 0..200 {
        status = rig.backend.run_status(run).unwrap();
        if status.get("live").is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(
        status["live"], "The Squad Leader has written about 4 words so far.",
        "{status}"
    );
    let progress = status["recentProgress"].to_string();
    assert!(!progress.contains("words so far"), "{progress}");
    rig.backend.run_cancel(run).await.unwrap();
}

#[tokio::test]
async fn the_combine_stage_says_how_many_words_are_written() {
    let rig = rig().await;
    plan_server(&rig.server, 0);
    rig.server
        .behave(LEADER, Reply::Stall("one two three fo".into()), 0, None);
    live_line(&rig).await;
}

#[tokio::test]
async fn the_ruling_stage_says_how_many_words_are_written() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    // Rules are matched in the order they were added, so this one goes before the plan's.
    server.answer_when(
        None,
        "followed by the findings that independent reviewers made",
        Reply::Stall("one two three fo".into()),
        None,
    );
    plan_server(&server, 0);
    live_line(&rig_on(server, &[], |_| {})).await;
}

#[tokio::test]
async fn the_status_of_a_full_run_stays_small() {
    let rig = rig().await;
    plan_server(&rig.server, 0);
    let (view, _) = rig
        .start(
            Tool::PlanIdea,
            json!({"idea": "A habit tracker", "max_usd": 100}),
        )
        .await
        .unwrap();
    let run = view["runId"].as_str().unwrap();
    rig.finished(run).await;
    let status = rig.backend.run_status(run).unwrap();
    let size = status.to_string().len();
    eprintln!(
        "status size {size}, {} lines: {status}",
        status["progressCount"]
    );
    assert!(size < 2200, "{size}: {status}");
}

struct Http {
    client: reqwest::Client,
    url: String,
    token: String,
    session: Option<String>,
}
impl Http {
    async fn post(&mut self, value: Value, auth: bool) -> (reqwest::StatusCode, Vec<Value>) {
        let mut request = self
            .client
            .post(&self.url)
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream")
            .header("mcp-protocol-version", PROTOCOL)
            .body(value.to_string());
        if auth {
            request = request.bearer_auth(&self.token);
        }
        if let Some(s) = &self.session {
            request = request.header("mcp-session-id", s);
        }
        let response = request.send().await.unwrap();
        let status = response.status();
        if let Some(s) = response.headers().get("mcp-session-id") {
            self.session = Some(s.to_str().unwrap().to_owned());
        }
        let is_sse = response
            .headers()
            .get("content-type")
            .is_some_and(|c| c.to_str().unwrap().starts_with("text/event-stream"));
        let body = response.text().await.unwrap();
        let messages = if is_sse {
            body.lines()
                .filter_map(|l| l.strip_prefix("data:"))
                .filter(|d| !d.trim().is_empty())
                .filter_map(|d| serde_json::from_str(d.trim()).ok())
                .collect()
        } else {
            serde_json::from_str(&body).into_iter().collect()
        };
        (status, messages)
    }
    async fn call(&mut self, id: u64, method: &str, params: Value) -> (Value, Vec<Value>) {
        let (status, messages) = self.post(rpc(id, method, params), true).await;
        assert!(status.is_success(), "{status}: {messages:?}");
        let progress: Vec<Value> = messages
            .iter()
            .filter(|m| m["method"] == "notifications/progress")
            .cloned()
            .collect();
        let answer = messages
            .into_iter()
            .find(|m| m["id"] == id)
            .unwrap_or_else(|| panic!("no answer to {method}"));
        (answer, progress)
    }
}

async fn http_server(dir: &Path, env_file: &Path, mode: u32) -> (Child, String, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let token = dir.join("mcp.token");
    std::fs::write(&token, "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4").unwrap();
    std::fs::set_permissions(&token, std::fs::Permissions::from_mode(mode)).unwrap();
    let addr = format!("127.0.0.1:{port}");
    let mut child = squad(
        dir,
        env_file,
        &["--http", &addr, "--token-file", token.to_str().unwrap()],
    )
    .spawn()
    .unwrap();
    let mut err = BufReader::new(child.stderr.take().unwrap()).lines();
    // Wait for it to listen, or to say why not.
    let listening = tokio::time::timeout(Duration::from_secs(30), async {
        while let Ok(Some(line)) = err.next_line().await {
            if line.contains("listening") {
                return true;
            }
        }
        false
    })
    .await
    .unwrap_or(false);
    if listening {
        tokio::spawn(async move { while let Ok(Some(_)) = err.next_line().await {} });
    }
    (child, format!("http://{addr}/mcp"), token)
}

#[tokio::test]
async fn http_conformance_auth_initialize_list_call_and_progress() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    plan_server(&server, 0);
    let dir = tempfile::tempdir().unwrap();
    let env_file = write_env(dir.path(), &server);
    let (_child, url, _token) = http_server(dir.path(), &env_file, 0o600).await;
    let mut h = Http {
        client: reqwest::Client::new(),
        url,
        token: "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4".into(),
        session: None,
    };
    // No token, a wrong token and a foreign Origin are refused.
    let (status, _) = h.post(rpc(1, "initialize", init_params()), false).await;
    assert_eq!(status, 401);
    let wrong = h
        .client
        .post(&h.url)
        .bearer_auth("0000000000000000000000000000000000000000")
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .body(rpc(1, "initialize", init_params()).to_string())
        .send()
        .await
        .unwrap();
    assert_eq!(wrong.status(), 401);
    let origin = h
        .client
        .post(&h.url)
        .bearer_auth(&h.token)
        .header("origin", "http://evil.example")
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .body(rpc(1, "initialize", init_params()).to_string())
        .send()
        .await
        .unwrap();
    assert_eq!(origin.status(), 403);

    let (init, _) = h.call(1, "initialize", init_params()).await;
    assert_eq!(init["result"]["serverInfo"]["name"], "squad");
    let (status, _) = h
        .post(
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            true,
        )
        .await;
    assert!(status.is_success());
    check_tools(&h.call(2, "tools/list", json!({})).await.0);
    let (roster, _) = h
        .call(
            3,
            "tools/call",
            json!({"name": "squad_roster", "arguments": {}}),
        )
        .await;
    assert!(roster["result"]["structuredContent"]["dailyBudget"]["capUsd"].is_number());
    let (quote, _) = h
        .call(4, "tools/call", json!({"name": "squad_quote", "arguments": {"tool": "squad_debate", "args": {"question": "Tabs or spaces?", "rounds": 1}}}))
        .await;
    assert!(
        quote["result"]["structuredContent"]["worstCaseUsd"]
            .as_f64()
            .unwrap()
            > 0.0,
        "{quote}"
    );
    debate_server(&server);
    let (done, progress) = h
        .call(
            5,
            "tools/call",
            json!({"name": "squad_debate", "arguments": {"question": "Tabs or spaces?", "rounds": 1, "max_usd": 50, "wait": true}, "_meta": {"progressToken": "h1"}}),
        )
        .await;
    assert_eq!(
        done["result"]["structuredContent"]["status"], "completed",
        "{done}"
    );
    let phases: Vec<String> = progress
        .iter()
        .map(|m| m["params"]["message"].as_str().unwrap().to_owned())
        .collect();
    for expected in [
        "[debate] Turn 1/2",
        "[debate] Turn 2/2",
        "[ruling] The judge ruled",
        "[summary]",
    ] {
        assert!(
            phases.iter().any(|p| p.starts_with(expected)),
            "no `{expected}` in {phases:#?}"
        );
    }
}

#[tokio::test]
async fn http_refuses_a_group_readable_token_file_and_a_public_listener() {
    use std::os::unix::fs::PermissionsExt;
    let server = OfflineServer::start(&ids()).await;
    let dir = tempfile::tempdir().unwrap();
    let env_file = write_env(dir.path(), &server);
    let loose = dir.path().join("loose");
    std::fs::write(&loose, "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4").unwrap();
    std::fs::set_permissions(&loose, std::fs::Permissions::from_mode(0o644)).unwrap();
    let out = squad(
        dir.path(),
        &env_file,
        &[
            "--http",
            "127.0.0.1:0",
            "--token-file",
            loose.to_str().unwrap(),
        ],
    )
    .output()
    .await
    .unwrap();
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("chmod 600"), "{text}");
    // A symbolic link is refused as well.
    let link = dir.path().join("link");
    std::os::unix::fs::symlink(&loose, &link).unwrap();
    std::fs::set_permissions(&loose, std::fs::Permissions::from_mode(0o600)).unwrap();
    let out = squad(
        dir.path(),
        &env_file,
        &[
            "--http",
            "127.0.0.1:0",
            "--token-file",
            link.to_str().unwrap(),
        ],
    )
    .output()
    .await
    .unwrap();
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("symbolic link"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    // A non-loopback listener needs --allow-remote (and then HTTPS).
    let token = dir.path().join("t2");
    std::fs::write(&token, "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4").unwrap();
    std::fs::set_permissions(&token, std::fs::Permissions::from_mode(0o600)).unwrap();
    let out = squad(
        dir.path(),
        &env_file,
        &[
            "--http",
            "0.0.0.0:0",
            "--token-file",
            token.to_str().unwrap(),
        ],
    )
    .output()
    .await
    .unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("loopback")
            || String::from_utf8_lossy(&out.stderr).contains("HTTPS"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn help_names_the_server_the_tools_and_the_money_rules() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_squad"))
        .args(["mcp", "--help"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    for needle in [
        "--allow-path",
        "--allow-self-confirm",
        "--http",
        "--token-file",
        "squad_quote",
        "squad_plan_idea",
        "SQUAD_CONFIRM_USD",
        "never use YOLO",
    ] {
        assert!(text.contains(needle), "`{needle}` missing from:\n{text}");
    }
}

// ---- money fix round ----

#[tokio::test]
async fn the_worst_case_covers_maximum_length_prds_and_a_run_of_them_stays_inside_it() {
    let rig = rig().await;
    plan_server(&rig.server, 0);
    let q = rig
        .quote("squad_plan_idea", json!({"idea": "A habit tracker"}))
        .await;
    // At $1/M in and $4/M out: six PRDs of 64,000 tokens go into the combine, which may write
    // 128,000 tokens back: 6 * 0.064 + 0.512 = $0.896. Every attacker reads a 128,000-token
    // Ultimate PRD and writes 64,000: 6 * (0.128 + 0.256) = $2.304.
    let combine = q["stages"]["combineWorstCaseUsd"].as_f64().unwrap();
    let blow = q["stages"]["blowItUpWorstCaseUsd"].as_f64().unwrap();
    assert!(combine >= 0.896, "combine bound {combine}");
    assert!(blow >= 2.304, "blow bound {blow}");
    let note = q["stages"]["note"].as_str().unwrap();
    assert!(note.contains("64,000"), "{note}");
    assert!(!note.contains("16,000"), "{note}");
    let worst = q["worstCaseUsd"].as_f64().unwrap();
    // A run whose writers all return a maximum-length PRD (about 190,000 characters) is priced
    // stage by stage from the real text, and none of its stages is stopped by the quoted ceiling.
    for (nick, model) in MODELS {
        rig.server
            .behave(model, Reply::Text(full_prd(nick, 38_000)), 0, Some(0.2));
    }
    let (_, run) = rig
        .start(
            Tool::PlanIdea,
            json!({"idea": "A habit tracker", "max_usd": worst}),
        )
        .await
        .unwrap();
    let result = rig.finished(&run.unwrap().id).await;
    assert_eq!(result["status"], "completed", "{result}");
    assert!(
        result["costUsd"].as_f64().unwrap_or(0.0) <= worst,
        "{result}"
    );
}

#[tokio::test]
async fn a_free_quote_without_max_usd_runs_with_a_zero_ceiling() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, entry| {
        entry["pricing"]["prompt"] = json!("0");
        entry["pricing"]["completion"] = json!("0");
        entry["pricing"]["input_cache_read"] = json!("0");
        entry["pricing"]["input_cache_write"] = json!("0");
    });
    let rig = rig_on(server, &[], |_| {});
    plan_server(&rig.server, 0);
    let (_, run) = rig
        .start(Tool::PlanIdea, json!({"idea": "free"}))
        .await
        .unwrap();
    let run = run.unwrap();
    let status = rig.backend.run_status(&run.id).unwrap();
    assert_eq!(
        status["maxUsd"], 0.0,
        "a $0 quote is a $0 ceiling: {status}"
    );
    rig.finished(&run.id).await;
}

#[tokio::test]
async fn without_self_confirm_the_ceiling_never_passes_the_confirm_threshold() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, entry| {
        entry["pricing"]["prompt"] = json!("0.0000001");
        entry["pricing"]["completion"] = json!("0.0000004");
    });
    let rig = rig_on(server, &[], |o| {
        o.allow_self_confirm = false;
        o.confirm_usd = 5.0;
    });
    plan_server(&rig.server, 0);
    let (_, run) = rig
        .start(Tool::PlanIdea, json!({"idea": "x", "max_usd": 100}))
        .await
        .unwrap();
    let run = run.unwrap();
    let status = rig.backend.run_status(&run.id).unwrap();
    assert_eq!(status["maxUsd"], 5.0, "min(max_usd, confirm): {status}");
    rig.finished(&run.id).await;
}

#[tokio::test]
async fn a_combine_that_does_not_fit_is_swapped_in_the_estimate() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |id, entry| {
        if id == LEADER {
            // Holds the pack and a writer's prompt, but not six 64,000-token PRDs.
            entry["context_length"] = json!(300_000);
            entry["top_provider"]["context_length"] = json!(300_000);
        }
    });
    code_server(&server, 0, false);
    let rig = rig_on(server, &[], |_| {});
    let repo = repo(rig.cwd.path(), "big", 160);
    // With fit "fail" the bound clamps the leader's prompt to its window: still priced, no error.
    let plain = rig
        .quote("squad_code_review", json!({"repo_path": repo}))
        .await;
    assert_eq!(plain["fit"]["ok"], true, "{plain}");
    // With "swap" the combine is priced with a model whose window holds the PRDs.
    let q = rig
        .quote(
            "squad_code_review",
            json!({"repo_path": repo, "fit": "swap"}),
        )
        .await;
    assert_eq!(q["fit"]["applied"], "swap", "{q}");
    assert_eq!(q["fit"]["swaps"][0]["from"], LEADER, "{q}");
    assert!(
        q["stages"]["combineWorstCaseUsd"].as_f64().unwrap()
            > plain["stages"]["combineWorstCaseUsd"].as_f64().unwrap(),
        "the bigger window can carry (and bill) more"
    );
    rig.nothing_sent();
}

#[tokio::test]
async fn one_receipt_starts_only_one_of_two_simultaneous_calls() {
    let rig = rig().await;
    plan_server(&rig.server, 0);
    let q = rig.quote("squad_plan_idea", json!({"idea": "A"})).await;
    let receipt = q["receiptId"].as_str().unwrap().to_owned();
    let args = json!({"idea": "A", "max_usd": 100, "receipt_id": receipt});
    let (a, b) = tokio::join!(
        rig.start(Tool::PlanIdea, args.clone()),
        rig.start(Tool::PlanIdea, args.clone())
    );
    assert_eq!(
        [a.is_ok(), b.is_ok()].iter().filter(|ok| **ok).count(),
        1,
        "exactly one start may use a one-use receipt"
    );
    let ok = a.or(b).unwrap();
    rig.finished(&ok.1.unwrap().id).await;
}

#[tokio::test]
async fn the_roster_shows_todays_spend_after_midnight() {
    let dir = tempfile::tempdir().unwrap();
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    // Yesterday's spend is on disk; a long-running server must read today as empty.
    std::fs::write(
        dir.path().join("spend.json"),
        json!({"day": "2001-01-01", "micros": 149_000_000}).to_string(),
    )
    .unwrap();
    let ledger: SharedLedger = Arc::new(Mutex::new(Ledger::open(dir.path())));
    assert_eq!(ledger.lock().unwrap().spent(), 0);
    let cwd = tempfile::tempdir().unwrap();
    let backend = Backend::new(
        config(&server, &[]),
        cwd.path().to_path_buf(),
        ledger,
        Options::default(),
    )
    .unwrap();
    let roster = backend.roster().await.unwrap();
    assert_eq!(roster["dailyBudget"]["remainingUsd"], 150.0, "{roster}");
}

// ---- Design Review ----

/// A browser that writes a PNG where `--screenshot=` says, so no real Chrome is needed.
#[cfg(unix)]
fn fake_chrome(dir: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join("fake-chrome");
    std::fs::write(
        &path,
        "#!/bin/bash\nfor a in \"$@\"; do case \"$a\" in --screenshot=*) f=\"${a#--screenshot=}\";; esac; done\nprintf '\\x89PNG\\r\\n\\x1a\\n' > \"$f\"; head -c 400 /dev/zero >> \"$f\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.display().to_string()
}

fn design_prd(tag: &str) -> String {
    let mut text = format!("# {tag}\n\n");
    for (i, (name, _)) in squad::prompts_design::DESIGN_SECTIONS.iter().enumerate() {
        text.push_str(&format!("## {}. {name}\n\n{tag} body {}. ", i + 1, i + 1));
        text.push_str(&"word ".repeat(200));
        text.push_str("\n\n");
    }
    text
}

fn design_server(server: &OfflineServer) {
    for (nick, model) in MODELS {
        server.behave(model, Reply::Text(design_prd(nick)), 0, Some(0.01));
    }
    server.answer_when(
        None,
        "ONE complete, extremely detailed ultimate design review",
        Reply::Text(combined(&design_prd("Ultimate"))),
        Some(0.05),
    );
    server.answer_when(
        None,
        "Below is a design-review PRD written for the page in the screenshots.",
        Reply::Text("### D1. Motion claimed\n- Type: NOT IN EVIDENCE\n- Section: 3\n- Quote: \"Ultimate body 3\"\n- Evidence: no screenshot shows motion\n- Problem: stated as fact\n- Fix: move it to section 4\n".into()),
        Some(0.01),
    );
    server.answer_when(
        None,
        "followed by the findings that independent reviewers made",
        Reply::Text(ruling(
            &kept_ids(),
            "## 3. Findings\n\nPatched findings section. fresh fresh\n",
        )),
        Some(0.05),
    );
}

#[cfg(unix)]
#[tokio::test]
async fn a_design_quote_counts_the_screenshots_and_the_money_gates_hold() {
    let bin = tempfile::tempdir().unwrap();
    let chrome = fake_chrome(bin.path());
    let args = json!({"url": "localhost:3000"});
    let plain = rig_with(&[("SQUAD_CHROME", chrome.as_str())], |_| {}).await;
    let base = plain.quote("squad_design_review", args.clone()).await;
    assert_eq!(base["pack"]["mode"], "design", "{base}");
    // The same catalogue with a price per image: the worst case rises by at least the three
    // screenshots on each of the six writers, the combine, the attackers and the ruling.
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, e| e["pricing"]["image"] = json!("0.01"));
    let rig = rig_on(server, &[("SQUAD_CHROME", chrome.as_str())], |_| {});
    let q = rig.quote("squad_design_review", args.clone()).await;
    let (with, without) = (
        q["worstCaseUsd"].as_f64().unwrap(),
        base["worstCaseUsd"].as_f64().unwrap(),
    );
    assert!(with - without >= 6.0 * 3.0 * 0.01, "{with} vs {without}");
    let writers = |v: &Value| v["stages"]["writers"]["totalUsd"].as_f64().unwrap();
    assert!(writers(&q) - writers(&base) >= 6.0 * 3.0 * 0.01 - 1e-9);
    let notes = q["notes"].to_string();
    assert!(notes.contains("Screenshots: 3 images"), "{notes}");
    assert!(notes.contains("Evidence pack"), "{notes}");
    // Gates: no ceiling is a quote only, a low ceiling refuses, a bad address and a
    // repo outside the allowed folders are refused before anything is priced.
    let (value, run) = rig.start(Tool::DesignReview, args.clone()).await.unwrap();
    assert!(run.is_none() && value["started"] == false, "{value}");
    assert!(value["receiptId"].is_string());
    let err = rig
        .start(
            Tool::DesignReview,
            json!({"url": "localhost:3000", "max_usd": with * 0.5}),
        )
        .await
        .unwrap_err();
    assert_eq!(err_code(&err), "OVER_MAX_USD", "{err:?}");
    for bad in [
        "file:///etc/passwd",
        "ftp://example.com",
        "",
        "https://u:p@a.com",
    ] {
        let err = rig
            .start(Tool::DesignReview, json!({"url": bad, "max_usd": 100}))
            .await
            .unwrap_err();
        assert_eq!(err_code(&err), "INVALID_ARGUMENT", "{bad}: {err:?}");
    }
    let outside = tempfile::tempdir().unwrap();
    let err = rig
        .start(
            Tool::DesignReview,
            json!({"url": "localhost:3000", "repo_path": outside.path(), "max_usd": 100}),
        )
        .await
        .unwrap_err();
    assert_eq!(err_code(&err), "PATH_NOT_ALLOWED", "{err:?}");
    rig.nothing_sent();
}

#[tokio::test]
async fn a_design_review_without_a_browser_stops_with_the_options() {
    let rig = rig_with(&[("SQUAD_CHROME", "/no/such/chrome")], |_| {}).await;
    let err = rig
        .backend
        .quote(
            serde_json::from_value(
                json!({"tool": "squad_design_review", "args": {"url": "https://example.com"}}),
            )
            .unwrap(),
        )
        .await
        .unwrap_err();
    assert_eq!(err_code(&err), "PRICING_FAILED", "{err:?}");
    assert!(
        err.message.contains("does not exist") && err.message.contains("(1)"),
        "{}",
        err.message
    );
    rig.nothing_sent();
}

#[cfg(unix)]
#[tokio::test]
async fn a_text_only_model_is_swapped_for_one_that_sees_images() {
    let bin = tempfile::tempdir().unwrap();
    let chrome = fake_chrome(bin.path());
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |id, e| {
        if id.contains("grok") {
            e["architecture"] = json!({"input_modalities": ["text"]});
        }
    });
    let rig = rig_on(server, &[("SQUAD_CHROME", chrome.as_str())], |_| {});
    let args = json!({"url": "localhost:3000"});
    // By default the problem is reported, in plain words, with no price to approve.
    let q = rig.quote("squad_design_review", args.clone()).await;
    assert_eq!(q["wouldStart"], false, "{q}");
    assert_eq!(q["blockers"][0]["code"], "FIT_PROBLEM", "{q}");
    assert!(q["fit"].to_string().contains("grok"), "{q}");
    // fit: swap puts a model that takes images in its place.
    let q = rig
        .quote(
            "squad_design_review",
            json!({"url": "localhost:3000", "fit": "swap"}),
        )
        .await;
    assert_eq!(q["fit"]["applied"], "swap", "{q}");
    let swaps = q["fit"]["swaps"].as_array().unwrap();
    assert!(
        swaps.len() == 1 && swaps[0]["from"].as_str().unwrap().contains("grok"),
        "{q}"
    );
    rig.nothing_sent();
}

#[cfg(unix)]
#[tokio::test]
async fn a_design_review_runs_end_to_end_with_screenshots_and_the_code() {
    let bin = tempfile::tempdir().unwrap();
    let chrome = fake_chrome(bin.path());
    let rig = rig_with(&[("SQUAD_CHROME", chrome.as_str())], |_| {}).await;
    design_server(&rig.server);
    let root = repo(rig.cwd.path(), "demo", 0);
    let (_, run) = rig
        .start(
            Tool::DesignReview,
            json!({"url": "localhost:3000", "repo_path": root, "max_usd": 100}),
        )
        .await
        .unwrap();
    let id = run.unwrap().id.clone();
    let result = rig.finished(&id).await;
    let status = rig.backend.run_status(&id).unwrap();
    assert_eq!(result["status"], "completed", "{status}");
    assert_eq!(result["mode"], "design");
    let final_path = result["finalPath"].as_str().unwrap();
    assert!(
        final_path.ends_with("localhost-3000-design-review/localhost-3000-design-review.prd.md"),
        "{final_path}"
    );
    assert!(
        result["finalText"]
            .as_str()
            .unwrap()
            .contains("Patched findings section")
    );
    let folder = Path::new(result["folder"].as_str().unwrap());
    for shot in [
        "desktop-first-screen.png",
        "mobile-first-screen.png",
        "desktop-tall.png",
    ] {
        assert!(
            folder.join("design-evidence").join(shot).is_file(),
            "{shot}"
        );
    }
    let pack = std::fs::read_to_string(folder.join("code-pack.md")).unwrap();
    assert!(
        pack.contains("=== DESIGN EVIDENCE for http://localhost:3000")
            && pack.contains("src/lib.rs"),
        "the evidence index and the code are both in the pack"
    );
    // Every writer's request carried the three screenshots as image parts, after its text.
    let bodies = rig.server.chat_bodies();
    let writer = bodies
        .iter()
        .find(|b| b["model"] == MODELS[0].1)
        .expect("a writer request");
    let parts = writer["messages"].as_array().unwrap().last().unwrap()["content"]
        .as_array()
        .expect("the user message is a list of parts");
    assert_eq!(parts[0]["type"], "text");
    let images: Vec<_> = parts.iter().filter(|p| p["type"] == "image_url").collect();
    assert_eq!(images.len(), 3);
    assert!(
        images[0]["image_url"]["url"]
            .as_str()
            .unwrap()
            .starts_with("data:image/png;base64,")
    );
    assert!(writer.to_string().contains("S1  desktop-first-screen.png"));
    assert!(
        writer.to_string().contains("Visual identity")
            && writer.to_string().contains("Responsive and performance"),
        "the eight criteria are in the writer prompt"
    );
}

// ---- round 3 fixes ----

#[tokio::test]
async fn every_start_tool_with_no_arguments_names_the_missing_field() {
    let rig = rig().await;
    for (tool, field) in [
        (Tool::PlanIdea, "idea"),
        (Tool::PlanFeature, "repo_path"),
        (Tool::CodeReview, "repo_path"),
        (Tool::DesignReview, "url"),
        (Tool::Debate, "question"),
    ] {
        let e = rig.backend.parse(tool, json!({})).unwrap_err();
        assert_eq!(e.code, "MISSING_ARGUMENT", "{e:?}");
        assert!(e.message.contains(field), "{e:?}");
        assert!(e.message.contains("Next: pass"), "{e:?}");
        assert!(!e.message.contains("deserialize"), "{e:?}");
        // The same through the start call.
        let e = rig.start(tool, json!({})).await.unwrap_err();
        assert_eq!(e.code, "MISSING_ARGUMENT", "{e:?}");
    }
    let e = rig.backend.parse(Tool::CodeReview, json!({})).unwrap_err();
    assert!(
        e.message
            .contains(&rig.cwd.path().canonicalize().unwrap().display().to_string()),
        "{e:?}"
    );
    rig.nothing_sent();
}

#[test]
fn self_confirm_advice_depends_on_the_numbers() {
    use squad::mcp::backend::self_confirm_advice;
    let under = self_confirm_advice(1_500_000, 2_000_000);
    assert!(under.contains("lower max_usd"), "{under}");
    let over = self_confirm_advice(11_390_000, 2_000_000);
    assert!(!over.contains("lower max_usd to"), "{over}");
    assert!(!over.contains("human confirmation"), "{over}");
    assert!(over.contains("A receipt_id"), "{over}");
    assert!(over.contains("--allow-self-confirm"), "{over}");
    assert!(over.contains("fewer members"), "{over}");
}

#[tokio::test]
async fn needs_self_confirm_advice_matches_the_quote() {
    let rig = rig_with(&[], |o| {
        o.allow_self_confirm = false;
        o.confirm_usd = 2.0;
    })
    .await;
    let err = rig
        .start(Tool::PlanIdea, json!({"idea": "x", "max_usd": 100}))
        .await
        .unwrap_err();
    assert_eq!(err_code(&err), "NEEDS_SELF_CONFIRM");
    assert!(
        !err.message.contains("human confirmation"),
        "{}",
        err.message
    );
    assert!(!err.message.contains("lower max_usd to"), "{}", err.message);
    assert_eq!(err.message.matches("Next:").count(), 1, "{}", err.message);
}

#[tokio::test]
async fn the_quote_labels_the_writers_typical_and_adds_the_total() {
    let rig = rig().await;
    let q = rig
        .quote("squad_plan_idea", json!({"idea": "A habit tracker"}))
        .await;
    let notes: Vec<String> = q["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_str().unwrap().to_owned())
        .collect();
    assert!(
        notes.iter().all(|n| !n.starts_with("Typical cost")),
        "{notes:?}"
    );
    assert!(
        notes
            .iter()
            .any(|n| n.starts_with("Writers: typical about $")),
        "{notes:?}"
    );
    assert!(
        notes.iter().any(|n| n.contains("worstCaseUsd is the most")),
        "{notes:?}"
    );
    assert!(notes.iter().all(|n| !n.contains("above")), "{notes:?}");
    let total = notes
        .iter()
        .find(|n| n.starts_with("Total typical for the whole run"))
        .unwrap_or_else(|| panic!("{notes:?}"));
    let typical = q["typicalUsd"].as_f64().unwrap();
    let shown: f64 = total
        .split("about $")
        .nth(1)
        .and_then(|rest| rest.split(|c: char| c != '.' && !c.is_ascii_digit()).next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("no amount in {total}"));
    assert!((shown - typical).abs() < 0.000_1, "{total} vs {typical}");
}

#[tokio::test]
async fn status_is_never_running_after_a_cancel() {
    let rig = rig().await;
    plan_server(&rig.server, 5000);
    let (_, run) = rig
        .start(Tool::PlanIdea, json!({"idea": "A", "max_usd": 100}))
        .await
        .unwrap();
    let run = run.unwrap();
    for _ in 0..100 {
        if rig.server.chat_bodies().len() == 6 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(
        rig.backend.run_status(&run.id).unwrap()["status"],
        "running"
    );
    run.request_cancel();
    let s = rig.backend.run_status(&run.id).unwrap();
    assert_ne!(s["status"], "running", "{s}");
    assert_ne!(s["phase"], "writers", "{s}");
    assert!(
        s["status"] == "cancelling" || s["status"] == "cancelled",
        "{s}"
    );
    let done = rig.backend.run_cancel(&run.id).await.unwrap();
    assert_eq!(done["status"], "cancelled", "{done}");
    assert_eq!(
        rig.backend.run_status(&run.id).unwrap()["status"],
        "cancelled"
    );
}

#[cfg(unix)]
#[tokio::test]
async fn no_seats_design_golden() {
    let bin = tempfile::tempdir().unwrap();
    let chrome = fake_chrome(bin.path());
    let r = rig_with(&[("SQUAD_CHROME", chrome.as_str())], |_| {}).await;
    design_server(&r.server);
    // Identical sources keep intentional anonymizing shuffle byte-stable.
    for (_, model) in MODELS {
        r.server
            .behave(model, Reply::Text(design_prd("Source")), 0, Some(0.01));
    }
    let args = json!({"url": "localhost:3000"});
    let q = r.quote("squad_design_review", args.clone()).await;
    // Receipt and temporary output paths vary; pricing, notes and model requests do not.
    let quote = json!({"stages": q["stages"], "notes": q["notes"], "worstCaseUsd": q["worstCaseUsd"], "typicalUsd": q["typicalUsd"]});
    let (_, run) = r
        .start(
            Tool::DesignReview,
            json!({"url":"localhost:3000", "max_usd":100}),
        )
        .await
        .unwrap();
    let run = run.unwrap();
    assert_eq!(r.finished(&run.id).await["status"], "completed");
    let mut bodies = r.server.chat_bodies();
    bodies.sort_by_key(|b| b["model"].to_string());
    support::golden("design", json!({"quote":quote,"requests":bodies}));
}

#[tokio::test]
async fn seats_forced_off_quote_omits_later_counterfactual_field() {
    let rig = rig_with(&[("SQUAD_LEADER_SEAT", "muse")], |_| {}).await;
    let q = rig
        .quote(
            "squad_plan_idea",
            json!({"idea":"off seats", "blow_it_up":true}),
        )
        .await;
    assert!(
        q["stages"].get("laterCounterfactualTypicalUsd").is_none(),
        "{q}"
    );
    assert!(rig.server.chat_bodies().is_empty());
}

#[tokio::test]
async fn default_mcp_wire_matches_main_baseline() {
    let rig = rig().await;
    plan_server(&rig.server, 0);
    let a = json!({"idea":"A habit tracker","blow_it_up":false});
    let quote = rig.quote("squad_plan_idea", a.clone()).await;
    let roster = rig.backend.roster().await.unwrap();
    let (quote_only, run) = rig.start(Tool::PlanIdea, a).await.unwrap();
    assert!(run.is_none());
    let (started, run) = rig
        .start(
            Tool::PlanIdea,
            json!({"idea":"A habit tracker","blow_it_up":false,"max_usd":100}),
        )
        .await
        .unwrap();
    let run = run.unwrap();
    rig.finished(&run.id).await;
    fn normalize(v: &mut Value) {
        match v {
            Value::Object(map) => {
                for (k, v) in map.iter_mut() {
                    if k == "receiptId" || k == "runId" {
                        *v = json!("<id>");
                    } else if k == "allowedPaths" {
                        *v = json!(["<cwd>"]);
                    } else {
                        normalize(v);
                    }
                }
            }
            Value::Array(values) => {
                for v in values {
                    normalize(v)
                }
            }
            _ => {}
        }
    }
    let mut actual =
        json!({"quote":quote,"roster":roster,"quoteOnlyStart":quote_only,"started":started});
    normalize(&mut actual);
    // Baseline captured with this fixture on main 19274acfec6879a6e17ac54888e9f82ca491a7ee.
    let expected: Value =
        serde_json::from_str(include_str!("fixtures/mcp-default-wire.json")).unwrap();
    assert_eq!(actual, expected);
}

#[cfg(unix)]
#[tokio::test]
async fn design_cli_consent_does_not_require_or_advertise_a_saved_leader() {
    let bin = tempfile::tempdir().unwrap();
    let chrome = fake_chrome(bin.path());
    let rig = rig_with(
        &[
            ("SQUAD_CHROME", chrome.as_str()),
            ("SQUAD_LEADER_SEAT", "muse"),
        ],
        |opts| opts.allow_cli = true,
    )
    .await;
    let mut a =
        json!({"url":"localhost:3000","blow_it_up":false,"max_usd":100,"use_cli_seats":false});
    let base = rig.quote("squad_design_review", a.clone()).await;
    a["use_cli_seats"] = json!(true);
    let q = rig
        .backend
        .quote(squad::mcp::types::QuoteArgs {
            tool: "squad_design_review".into(),
            args: a,
        })
        .await
        .expect("Design Review must ignore the unpinned saved CLI leader");
    assert_eq!(q["worstCaseUsd"], base["worstCaseUsd"]);
    assert_eq!(q["cliSeats"], json!([]));
    assert!(
        !q.to_string()
            .contains(squad::cli_seats::prove::MUSE_CONSENT)
    );
    assert_eq!(rig.server.chat_requests(LEADER), 0);
}

/// A rig that refuses runs above `line` dollars.
async fn rig_held_at(line: f64) -> Rig {
    rig_with(&[], |o| {
        o.allow_self_confirm = false;
        o.confirm_usd = line;
    })
    .await
}

async fn debate_worst(rounds: u32, summarize: bool) -> f64 {
    let rig = rig().await;
    let q = rig
        .quote(
            "squad_debate",
            json!({"question": "Tabs or spaces?", "rounds": rounds, "summarize": summarize}),
        )
        .await;
    q["worstCaseUsd"].as_f64().unwrap()
}

#[tokio::test]
async fn a_debate_over_the_line_names_the_largest_smaller_one_and_it_starts() {
    let args = json!({"question": "Tabs or spaces?", "rounds": 3, "summarize": true});
    for summary in [false, true] {
        let line = debate_worst(2, summary).await;
        let next_up = if summary { 3 } else { 2 };
        assert!(line < debate_worst(next_up, true).await);
        let rig = rig_held_at(line).await;
        debate_server(&rig.server);
        let q = rig.quote("squad_debate", args.clone()).await;
        assert!(q.get("receiptId").is_none(), "{q}");
        assert!(q["receiptNote"].as_str().unwrap().starts_with("No receipt"));
        let smaller = &q["smallerThatStarts"];
        assert_eq!(
            smaller["args"],
            json!({"rounds": 2, "summarize": summary, "max_usd": smaller["worstCaseUsd"]}),
            "{q}"
        );
        assert!(smaller["worstCaseUsd"].as_f64().unwrap() <= line, "{q}");
        assert!(q["blockers"].to_string().contains("rounds: 2"), "{q}");

        // Without a ceiling a start must not answer "pass max_usd" to a run it would refuse.
        let err = rig.start(Tool::Debate, args.clone()).await.unwrap_err();
        assert_eq!(err_code(&err), "NEEDS_SELF_CONFIRM");
        assert!(err.message.contains("rounds: 2"), "{}", err.message);

        let mut small = args.clone();
        small["rounds"] = json!(2);
        small["summarize"] = json!(summary);
        small["max_usd"] = smaller["max_usd"].clone();
        let (_, run) = rig.start(Tool::Debate, small).await.unwrap();
        rig.finished(&run.unwrap().id).await;
    }
}

#[tokio::test]
async fn a_plan_over_the_line_offers_it_without_blow_it_up_or_says_nothing_fits() {
    let idea = json!({"idea": "A habit tracker"});
    let small = rig()
        .await
        .quote(
            "squad_plan_idea",
            json!({"idea": "A habit tracker", "blow_it_up": false}),
        )
        .await["worstCaseUsd"]
        .as_f64()
        .unwrap();
    let q = rig_held_at(small)
        .await
        .quote("squad_plan_idea", idea.clone())
        .await;
    assert_eq!(
        q["smallerThatStarts"]["args"],
        json!({"blow_it_up": false, "max_usd": small}),
        "{q}"
    );
    let q = rig_held_at(0.01).await.quote("squad_plan_idea", idea).await;
    assert!(q["smallerThatStarts"].is_null(), "{q}");
    assert!(q.to_string().contains("smallerThatStarts"), "{q}");
}

#[tokio::test]
async fn a_long_result_puts_the_facts_first_and_cuts_the_text() {
    let rig = rig().await;
    plan_server(&rig.server, 0);
    rig.server.behave(
        LEADER,
        Reply::Text(combined(&full_prd("Ultimate", 9_000))),
        0,
        Some(0.05),
    );
    let (_, run) = rig
        .start(
            Tool::PlanIdea,
            json!({"idea": "A", "blow_it_up": false, "max_usd": 100}),
        )
        .await
        .unwrap();
    let id = run.unwrap().id.clone();
    rig.finished(&id).await;

    let whole = rig.backend.run_result_with(&id, true).unwrap();
    let short = rig.backend.run_result(&id).unwrap();
    let text = |v: &Value| v["finalText"].as_str().unwrap().to_owned();
    assert!(text(&whole).chars().count() > 40_000);
    assert!(text(&short).chars().count() < 40_500);
    assert_eq!(short["textCut"], true);
    let path = short["finalPath"].as_str().unwrap();
    assert!(
        text(&short).contains(&format!("cut here, the rest is in {path}")),
        "{short}"
    );
    assert!(whole.get("textCut").is_none());
    assert!(
        short.to_string().starts_with(r#"{"atAGlance":{"#),
        "the facts come first"
    );
    let glance = &short["atAGlance"];
    assert_eq!(glance["status"], "completed");
    assert_eq!(glance["finalPath"], short["finalPath"]);
    assert_eq!(glance["costUsd"], short["costUsd"]);
    assert_eq!(glance["finished"].as_array().unwrap().len(), MODELS.len());
    assert_eq!(glance["satOut"], json!([]));
}
