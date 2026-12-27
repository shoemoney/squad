//! Code Review and Plan a New Feature, end to end against the offline OpenRouter: the pack, the
//! price (pack tokens times every reader), prompt caching, the fit check, NOT IN CODE, the files.
mod support;
use serde_json::{Value, json};
use squad::{
    codepack::{self, PackOptions},
    config::{self, Config},
    engine::{self, Cmd, CodeJob, CombineEv, Ev, FitReport, Kind, MemberEv, PackInfo, RuleEv},
    files::{self, CodeInfo, RunCosts},
    modes::Mode,
    money::{Ledger, SharedLedger},
    prompts,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
use support::*;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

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

fn ids() -> Vec<&'static str> {
    MODELS.iter().map(|m| m.1).chain([LEADER]).collect()
}

fn config(server: &OfflineServer) -> Config {
    let mut env: BTreeMap<String, String> = BTreeMap::new();
    env.insert("OPENROUTER_API_KEY".into(), "sk-or-test-key-123456".into());
    env.insert("OPENROUTER_BASE_URL".into(), server.base_url.clone());
    env.insert("HOME".into(), "/tmp/squad-test-home".into());
    env.insert("SQUAD_DATA_DIR".into(), "/tmp/squad-test-data".into());
    env.insert("SQUAD_JUDGE_MODEL".into(), LEADER.into());
    env.insert("SQUAD_FORMAT_MODEL".into(), FORMAT.into());
    env.insert("SQUAD_FALLBACK_MODELS".into(), String::new());
    let file: Vec<(String, String)> = MODELS
        .iter()
        .map(|(nick, model)| {
            (
                format!("SQUAD_MODEL_{}", nick.to_uppercase()),
                (*model).to_owned(),
            )
        })
        .collect();
    config::from_entries(&file, &env, None).expect("config")
}

struct Rig {
    cmd: UnboundedSender<Cmd>,
    ev: UnboundedReceiver<Ev>,
    _cwd: tempfile::TempDir,
}
fn new_rig(server: &OfflineServer) -> Rig {
    let (cwd, path) = temp_cwd();
    let ledger: SharedLedger = Arc::new(Mutex::new(Ledger::in_memory()));
    let tuning = engine::Tuning {
        retry_wait: Duration::from_millis(10),
    };
    let (cmd, ev) = engine::spawn_tuned(config(server), path, ledger, tuning).unwrap();
    Rig { cmd, ev, _cwd: cwd }
}
impl Rig {
    async fn next(&mut self) -> Ev {
        tokio::time::timeout(Duration::from_secs(30), self.ev.recv())
            .await
            .expect("engine event in time")
            .expect("engine alive")
    }
    /// Every event up to and including the first that `stop` accepts.
    async fn until(&mut self, stop: impl Fn(&Ev) -> bool) -> Vec<Ev> {
        let mut events = Vec::new();
        loop {
            let ev = self.next().await;
            let done = stop(&ev);
            events.push(ev);
            if done {
                return events;
            }
        }
    }
    async fn priced(&mut self, kind: Kind) -> Vec<Ev> {
        self.until(|e| {
            matches!(e, Ev::Quote { kind: k, .. } | Ev::Failed { kind: k, .. } if *k == kind)
                || matches!(e, Ev::Fit(_))
        })
        .await
    }
    async fn writers(&mut self, count: usize) -> PathBuf {
        self.cmd.send(Cmd::Approve).unwrap();
        let (mut done, mut folder) = (0, PathBuf::new());
        while done < count {
            match self.next().await {
                Ev::Started { folder: f } => folder = f,
                Ev::Member(_, MemberEv::Done { .. } | MemberEv::Failed { .. }) => done += 1,
                _ => {}
            }
        }
        folder
    }
    async fn combine(&mut self) -> String {
        self.cmd.send(Cmd::PrepareCombine).unwrap();
        self.priced(Kind::Combine).await;
        self.cmd.send(Cmd::Approve).unwrap();
        loop {
            match self.next().await {
                Ev::Combine(CombineEv::Done { text, .. }) => return text,
                Ev::Combine(CombineEv::Failed { reason, .. }) => panic!("{reason}"),
                _ => {}
            }
        }
    }
}

const FILLER: usize = 200;

/// A review PRD with all nine sections; section 3 makes the claim NOT IN CODE will catch.
fn review_prd(tag: &str) -> String {
    let mut text = format!("# {tag}\n\n");
    for (i, (name, _)) in prompts::REVIEW_SECTIONS.iter().enumerate() {
        text.push_str(&format!("## {}. {name}\n\n{tag} body {}. ", i + 1, i + 1));
        if i == 2 {
            text.push_str("The exclusive root lock serialises every writer. ");
        }
        text.push_str(&"word ".repeat(FILLER));
        text.push_str("\n\n");
    }
    text
}

fn feature_prd(tag: &str) -> String {
    let mut text = format!("# {tag}\n\n");
    for (i, (name, _)) in prompts::FEATURE_SECTIONS.iter().enumerate() {
        text.push_str(&format!("## {}. {name}\n\n{tag} body {}. ", i + 1, i + 1));
        text.push_str(&"word ".repeat(FILLER));
        text.push_str("\n\n");
    }
    text
}

fn combined(prd: &str) -> String {
    format!("# Analysis\nread them all\n# Master PRD\n{prd}\n# Audit\nPASS")
}

/// A small repository under `<tmp>/demo`; `big_kb` of padding goes into `tests/` or `src/`.
fn repo(big_tests_kb: usize, big_src_kb: usize) -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("demo");
    let write = |path: &str, text: &str| {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    };
    write("README.md", "# Demo\nA demo repository.\n");
    write("Cargo.toml", "[package]\nname = \"demo\"\n");
    write("Cargo.lock", "# generated\n");
    write("src/lib.rs", "pub fn run() {}\n");
    write("src/main.rs", "fn main() {\n    demo::run();\n}\n");
    write("tests/it.rs", "#[test]\nfn works() {}\n");
    if big_tests_kb > 0 {
        write(
            "tests/big.rs",
            &"// padding for the tests\n".repeat(big_tests_kb * 1024 / 25),
        );
    }
    if big_src_kb > 0 {
        write(
            "src/big.rs",
            &"// padding for the source\n".repeat(big_src_kb * 1024 / 26),
        );
    }
    (tmp, root)
}

fn review_job(root: &Path) -> CodeJob {
    CodeJob {
        mode: Mode::Review,
        repo: root.to_path_buf(),
        opts: PackOptions::default(),
        feature: String::new(),
        context: None,
    }
}

fn pack_of(events: &[Ev]) -> PackInfo {
    events
        .iter()
        .rev()
        .find_map(|e| match e {
            Ev::Pack(p) => Some(p.clone()),
            _ => None,
        })
        .expect("a pack event")
}

fn quote_of(events: &[Ev]) -> (&squad::money::Quote, Vec<String>) {
    let quote = events
        .iter()
        .find_map(|e| match e {
            Ev::Quote { quote, .. } => Some(quote),
            _ => None,
        })
        .expect("a quote");
    let notes = events
        .iter()
        .filter_map(|e| match e {
            Ev::QuoteNote(n) => Some(n.clone()),
            _ => None,
        })
        .next_back()
        .unwrap_or_default();
    (quote, notes)
}

fn fit_of(events: &[Ev]) -> &FitReport {
    events
        .iter()
        .find_map(|e| match e {
            Ev::Fit(r) => Some(r),
            _ => None,
        })
        .expect("a fit report")
}

/// A listing that prices every id and lists a cache price, with a per-id tweak.
fn priced_listing(server: &OfflineServer, tweak: impl Fn(&str, &mut Value)) {
    let data: Vec<Value> = ids()
        .iter()
        .map(|id| {
            let mut entry = price_entry(id, "0.000001", "0.000004");
            entry["pricing"]["input_cache_read"] = json!("0.0000001");
            entry["pricing"]["input_cache_write"] = json!("0.00000125");
            tweak(id, &mut entry);
            entry
        })
        .collect();
    server.set_listing(json!({ "data": data }));
}

fn attack_reply() -> String {
    "### D1. The lock does not exist\n- Type: NOT IN CODE\n- Section: 3\n- Quote: \"The exclusive root lock serialises every writer.\"\n- Missing: `acquire_root_lock`\n- Problem: no such lock in the code\n- Fix: relabel it NEW\n\n\
### D2. A false alarm\n- Type: NOT IN CODE\n- Section: 3\n- Quote: \"Ultimate body 3\"\n- Missing: `pub fn run()`\n- Problem: claims run is absent\n- Fix: none\n\n\
### D3. A code quote that is not in the pack\n- Type: WRONG\n- Section: 3\n- Quote: \"Ultimate body 3\"\n- Code: \"fn this_is_not_in_the_pack() {}\"\n- Problem: bogus\n- Fix: none\n\n\
### D4. A real one\n- Type: CLARIFY\n- Section: 5\n- Quote: \"Ultimate body 5\"\n- Code: \"pub fn run() {}\"\n- Problem: unclear what run does\n- Fix: say what it does\n"
        .to_owned()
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

fn patch_section_3() -> String {
    format!(
        "## 3. Bugs\n\nPatched bugs section: there is no lock; run is a plain function. {}\n",
        "fresh ".repeat(FILLER)
    )
}

/// Answers for a whole Code Review run: reviews, merge, attacks and ruling.
fn review_server(server: &OfflineServer) {
    for (nick, model) in MODELS {
        server.behave(model, Reply::Text(review_prd(nick)), 0, Some(0.01));
    }
    server.answer_when(
        None,
        "ONE complete ultimate code review",
        Reply::Text(combined(&review_prd("Ultimate"))),
        Some(0.05),
    );
    server.answer_when(
        None,
        "Below is a PRD written for this repository.",
        Reply::Text(attack_reply()),
        Some(0.01),
    );
    let kept: Vec<String> = "ABCDEF"
        .chars()
        .flat_map(|l| [format!("{l}-D1"), format!("{l}-D4")])
        .collect();
    server.answer_when(
        None,
        "followed by the findings that independent reviewers made",
        Reply::Text(ruling(&kept, &patch_section_3())),
        Some(0.05),
    );
}

fn system_blocks(body: &Value) -> Vec<Value> {
    body["messages"][0]["content"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

#[tokio::test]
async fn a_code_review_reads_the_pack_everywhere_and_prices_it_for_every_reader() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    review_server(&server);
    let (_tmp, root) = repo(0, 0);
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    let events = rig.priced(Kind::Members).await;
    let info = pack_of(&events);
    assert_eq!((info.mode, info.name.as_str()), (Mode::Review, "demo"));
    assert_eq!(info.files, 5, "README, manifest, two sources, one test");
    assert_eq!(info.skipped, 1, "Cargo.lock");
    let (quote, notes) = quote_of(&events);
    assert_eq!(quote.lines.len(), 6);
    // Every writer reads the whole pack, so every line is at least the pack plus the output ceiling.
    let floor = info.tokens + 64_000 * 4;
    assert!(quote.lines.iter().all(|l| l.micros >= floor), "{quote:?}");
    assert!(quote.total() >= 6 * floor, "pack tokens times six readers");
    assert!(notes[0].contains("read by 6 calls"), "{notes:?}");
    assert!(
        notes.iter().any(|n| n.contains("Typical cost: about")),
        "{notes:?}"
    );
    // The typical figure is display only: above zero, well below the worst case, never above it.
    let typical = notes
        .iter()
        .find_map(|n| n.split("Typical cost: about $").nth(1))
        .and_then(|r| {
            r.chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect::<String>()
                .parse::<f64>()
                .ok()
        })
        .expect("a typical cost note");
    let worst = quote.total() as f64 / 1e6;
    assert!(typical > 0.0, "{notes:?}");
    assert!(typical <= worst, "typical {typical} vs worst {worst}");
    assert!(typical < worst / 2.0, "typical {typical} vs worst {worst}");
    assert!(server.chat_bodies().is_empty(), "pricing sends nothing");

    let folder = rig.writers(6).await;
    assert!(
        folder.ends_with("squad-prds/demo-code-review"),
        "{folder:?}"
    );
    // The pack and its hash are saved, and the hash is the file's SHA-256.
    let saved = std::fs::read_to_string(folder.join("code-pack.md")).unwrap();
    let hash_line = std::fs::read_to_string(folder.join("code-pack.sha256")).unwrap();
    assert_eq!(
        hash_line.trim(),
        format!("{}  code-pack.md", codepack::sha_hex(&saved))
    );
    assert_eq!(codepack::sha_hex(&saved), info.hash);
    assert!(
        std::fs::read_to_string(folder.join("code-pack-skipped.md"))
            .unwrap()
            .contains("Cargo.lock: lockfile")
    );
    assert!(folder.join("idea.txt").exists());

    // The pack is the cached first block of every writer call, ahead of the system prompt.
    let bodies = server.chat_bodies();
    assert_eq!(bodies.len(), 6);
    for body in &bodies {
        let blocks = system_blocks(body);
        assert_eq!(blocks.len(), 2, "pack block, then the system prompt");
        assert_eq!(blocks[0]["type"], "text");
        // Anthropic models ask for the one-hour cache; every other model keeps the default.
        let want = if body["model"].as_str().unwrap().contains("anthropic/") {
            json!({"type": "ephemeral", "ttl": "1h"})
        } else {
            json!({"type": "ephemeral"})
        };
        assert_eq!(blocks[0]["cache_control"], want, "{}", body["model"]);
        assert_eq!(blocks[0]["text"].as_str().unwrap(), saved);
        assert_eq!(blocks[1]["text"], prompts::system_message_for(Mode::Review));
        let user = body["messages"][1]["content"].as_str().unwrap();
        assert!(
            user.starts_with("TASK:\nCode review of the repository `demo`"),
            "{user}"
        );
        assert!(user.contains("WASTED tests"));
        assert!(
            user.contains("MISSED tests"),
            "the win groups are in the prompt"
        );
    }
}

#[tokio::test]
async fn combine_and_blow_it_up_carry_the_pack_and_not_in_code_is_checked_against_it() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    review_server(&server);
    let (_tmp, root) = repo(0, 0);
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    rig.priced(Kind::Members).await;
    let folder = rig.writers(6).await;
    let ultimate = rig.combine().await;
    assert!(ultimate.contains("exclusive root lock"));
    // The final file exists from the first Ultimate on.
    let name = folder.file_name().unwrap().to_string_lossy().into_owned();
    let final_file = folder.join(format!("{name}.prd.md"));
    assert_eq!(
        std::fs::read_to_string(&final_file).unwrap().trim(),
        ultimate.trim()
    );
    let leader = server
        .chat_bodies()
        .into_iter()
        .find(|b| b["model"] == LEADER)
        .unwrap();
    let blocks = system_blocks(&leader);
    assert!(
        blocks[0]["text"]
            .as_str()
            .unwrap()
            .starts_with("CODE PACK:")
    );
    assert_eq!(blocks[0]["cache_control"]["type"], "ephemeral");
    assert!(
        leader["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains("plan-a.prd")
    );

    rig.cmd.send(Cmd::PrepareBlow).unwrap();
    let events = rig.priced(Kind::Blow).await;
    let (quote, notes) = quote_of(&events);
    assert_eq!(quote.lines.len(), 7, "six attacks and the leader");
    assert!(
        notes.iter().any(|n| n.contains("Typical cost: about")),
        "the Blow it up screen shows a typical cost: {notes:?}"
    );
    rig.cmd.send(Cmd::Approve).unwrap();
    let round = rig
        .until(|e| matches!(e, Ev::Rule(RuleEv::Done { .. } | RuleEv::Failed { .. })))
        .await;
    let Some(Ev::Rule(RuleEv::Done { v2, findings, .. })) = round.last() else {
        panic!("{:?}", round.last())
    };
    let (v2_text, _) = v2.clone().expect("v2 was kept");
    assert!(v2_text.contains("Patched bugs section"));
    // The final file now holds v2.
    assert_eq!(
        std::fs::read_to_string(&final_file).unwrap().trim(),
        v2_text.trim()
    );
    // NOT IN CODE: the absent symbol stays; the present one is dropped; a bogus code quote loses only its Code field.
    assert!(
        findings.text.contains("The lock does not exist"),
        "{}",
        findings.text
    );
    assert!(findings.text.contains("A real one"));
    let dropped = findings.text.split("## Dropped").nth(1).unwrap();
    assert!(
        dropped.contains("the code pack does contain: pub fn run()"),
        "{dropped}"
    );
    assert!(
        !dropped.contains("code quote not found in the pack"),
        "a bad Code field drops the field, not the finding: {dropped}"
    );
    // Attackers and the ruling both carry the pack, cached.
    let bodies = server.chat_bodies();
    let carriers = bodies
        .iter()
        .filter(|b| {
            b["messages"][1]["content"]
                .as_str()
                .is_some_and(|u| u.contains("Below is a PRD") && u.contains("=== PRD ==="))
        })
        .count();
    assert_eq!(carriers, 7, "six attacks and the ruling");
    for body in bodies.iter().skip(6 + 1) {
        let blocks = system_blocks(body);
        assert!(
            blocks[0]["text"]
                .as_str()
                .unwrap()
                .starts_with("CODE PACK:")
        );
        assert_eq!(blocks[0]["cache_control"]["type"], "ephemeral");
    }
    let attack = bodies
        .iter()
        .find(|b| {
            b["messages"][1]["content"]
                .as_str()
                .is_some_and(|u| u.contains("Below is a PRD written"))
        })
        .unwrap();
    assert_eq!(
        attack["messages"][0]["content"][1]["text"],
        prompts::reviewer_system_for(Mode::Review)
    );
}

#[tokio::test]
async fn a_reopened_code_run_blows_up_against_the_saved_pack_and_refuses_a_changed_one() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    review_server(&server);
    let (_tmp, root) = repo(0, 0);
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    let events = rig.priced(Kind::Members).await;
    let info = pack_of(&events);
    let folder = rig.writers(6).await;
    let ultimate = rig.combine().await;
    // What the app records in run.json.
    files::write_costs(
        &folder,
        &RunCosts {
            code: Some(CodeInfo {
                mode: info.mode.key().into(),
                repo: info.repo.display().to_string(),
                name: info.name.clone(),
                pack_sha256: info.hash.clone(),
                files: info.files,
                skipped: info.skipped,
                tokens: info.tokens,
            }),
            ..RunCosts::default()
        },
    );
    assert_eq!(files::read_code_info(&folder).unwrap().mode, "review");

    let reopen = |server: &OfflineServer, dir: &Path| {
        let rig = new_rig(server);
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        rig.cmd
            .send(Cmd::Restore(Box::new(engine::Restore {
                idea: "Code review of the repository `demo`".into(),
                dir: files::OutputDir {
                    path: dir.to_path_buf(),
                    name,
                },
                plans: MODELS.iter().map(|(n, _)| Some(review_prd(n))).collect(),
                ultimate: Some(ultimate.clone()),
            })))
            .unwrap();
        rig
    };
    let before = server.chat_bodies().len();
    let mut again = reopen(&server, &folder);
    again.cmd.send(Cmd::PrepareBlow).unwrap();
    let events = again.priced(Kind::Blow).await;
    assert!(
        matches!(events.last(), Some(Ev::Quote { .. })),
        "{events:?}"
    );
    again.cmd.send(Cmd::Approve).unwrap();
    again
        .until(|e| matches!(e, Ev::Rule(RuleEv::Done { .. } | RuleEv::Failed { .. })))
        .await;
    let bodies = server.chat_bodies();
    let first_attack = &bodies[before];
    assert!(
        system_blocks(first_attack)[0]["text"]
            .as_str()
            .unwrap()
            .starts_with("CODE PACK:"),
        "the saved pack is read again"
    );
    // A pack that no longer matches its hash is never used.
    std::fs::write(folder.join("code-pack.md"), "tampered").unwrap();
    let mut tampered = reopen(&server, &folder);
    tampered.cmd.send(Cmd::PrepareBlow).unwrap();
    let Ev::Failed { message, .. } = tampered.priced(Kind::Blow).await.pop().unwrap() else {
        panic!("a changed pack must refuse")
    };
    assert!(message.contains("missing or was changed"), "{message}");
}

#[tokio::test]
async fn plan_a_new_feature_labels_new_and_names_the_final_file_after_the_feature() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    for (nick, model) in MODELS {
        server.behave(model, Reply::Text(feature_prd(nick)), 0, Some(0.01));
    }
    server.answer_when(
        None,
        "ONE complete, extremely detailed ultimate feature PRD",
        Reply::Text(combined(&feature_prd("Ultimate"))),
        Some(0.05),
    );
    let (_tmp, root) = repo(0, 0);
    let mut rig = new_rig(&server);
    rig.cmd
        .send(Cmd::SubmitCode(CodeJob {
            mode: Mode::Feature,
            repo: root,
            opts: PackOptions::default(),
            feature: "  Add a web front end for the demo  ".into(),
            context: Some("EARLIER-REVIEW-MARKER finding F1".into()),
        }))
        .unwrap();
    let events = rig.priced(Kind::Members).await;
    assert_eq!(pack_of(&events).mode, Mode::Feature);
    let folder = rig.writers(6).await;
    assert!(
        folder.ends_with("squad-prds/add-a-web-front-end-for-the-demo-newfeature"),
        "{folder:?}"
    );
    let bodies = server.chat_bodies();
    for body in &bodies {
        let user = body["messages"][1]["content"].as_str().unwrap();
        assert!(
            user.starts_with("FEATURE REQUEST (exactly as the user typed it):\nAdd a web front end for the demo\n"),
            "{user}"
        );
        assert!(user.contains("EARLIER CODE REVIEW") && user.contains("EARLIER-REVIEW-MARKER"));
        assert!(user.contains("labelled NEW") || user.contains("NEW components"));
        assert_eq!(
            body["messages"][0]["content"][1]["text"],
            prompts::system_message_for(Mode::Feature)
        );
    }
    let ultimate = rig.combine().await;
    let name = folder.file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(name, "add-a-web-front-end-for-the-demo-newfeature");
    assert_eq!(
        std::fs::read_to_string(folder.join(format!("{name}.prd.md")))
            .unwrap()
            .trim(),
        ultimate.trim()
    );
    // The leader's prompt carries the feature, the context and the plans.
    let leader = server
        .chat_bodies()
        .into_iter()
        .find(|b| b["model"] == LEADER)
        .unwrap();
    let user = leader["messages"][1]["content"].as_str().unwrap();
    assert!(user.contains("Add a web front end for the demo") && user.contains("plan-f.prd"));
    // Without the feature text nothing is read or sent.
    let mut empty = new_rig(&server);
    empty
        .cmd
        .send(Cmd::SubmitCode(CodeJob {
            mode: Mode::Feature,
            repo: PathBuf::from("/nowhere"),
            opts: PackOptions::default(),
            feature: "   ".into(),
            context: None,
        }))
        .unwrap();
    let Ev::Failed { message, .. } = empty.priced(Kind::Members).await.pop().unwrap() else {
        panic!()
    };
    assert!(message.contains("Describe the feature"), "{message}");
}

#[tokio::test]
async fn a_model_that_cannot_hold_the_pack_gets_a_choice_not_a_silent_skip() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |id, entry| {
        if id == MODELS[0].1 {
            entry["context_length"] = json!(40_000);
            entry["top_provider"]["context_length"] = json!(40_000);
        }
    });
    review_server(&server);
    server.behave(LEADER, Reply::Text(review_prd("fable")), 0, Some(0.01));
    // About 55,000 tokens of source: more than the small model can hold with room to answer.
    let (_tmp, root) = repo(0, 160);
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    let events = rig.priced(Kind::Members).await;
    let report = fit_of(&events);
    assert_eq!(report.kind, Kind::Members);
    assert_eq!(report.too_small.len(), 1);
    assert_eq!(report.too_small[0].who, "gemini");
    assert_eq!(report.too_small[0].context, 40_000);
    assert!(report.needed > 40_000 && report.can_trim);
    let (from, to) = &report.swap_to[0];
    assert_eq!(from, MODELS[0].1);
    assert_ne!(to, from);
    assert!(
        !events.iter().any(|e| matches!(e, Ev::Quote { .. })),
        "no quote until the user chooses"
    );
    assert!(server.chat_bodies().is_empty());

    // The recommended choice: swap in a model that fits, and price again.
    rig.cmd.send(Cmd::FitSwap).unwrap();
    let events = rig.priced(Kind::Members).await;
    let (quote, _) = quote_of(&events);
    assert_eq!(quote.lines.len(), 6);
    assert_eq!(
        quote.lines[0].model, *to,
        "gemini's seat now uses the model that fits"
    );
    rig.writers(6).await;
    assert_eq!(server.chat_requests(MODELS[0].1), 0);
    assert!(server.chat_requests(to) >= 1);
}

#[tokio::test]
async fn leaving_out_tests_or_limiting_paths_shrinks_the_pack_and_prices_again() {
    for choice in ["tests", "paths"] {
        let server = OfflineServer::start(&ids()).await;
        priced_listing(&server, |id, entry| {
            if id == MODELS[0].1 {
                entry["context_length"] = json!(70_000);
                entry["top_provider"]["context_length"] = json!(70_000);
            }
        });
        review_server(&server);
        let (_tmp, root) = repo(150, 0);
        let mut rig = new_rig(&server);
        rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
        let events = rig.priced(Kind::Members).await;
        let report = fit_of(&events);
        assert!(report.has_tests && report.can_trim);
        let before = pack_of(&events);
        rig.cmd
            .send(match choice {
                "tests" => Cmd::FitNoTests,
                _ => Cmd::FitPaths(vec!["src".into(), "README.md".into()]),
            })
            .unwrap();
        let events = rig.priced(Kind::Members).await;
        let after = pack_of(&events);
        assert!(
            after.tokens < before.tokens / 2,
            "{choice}: {} vs {}",
            after.tokens,
            before.tokens
        );
        let (quote, _) = quote_of(&events);
        assert_eq!(quote.lines.len(), 6, "{choice}");
        let folder = rig.writers(6).await;
        let pack = std::fs::read_to_string(folder.join("code-pack.md")).unwrap();
        // Left-out tests are only listed by name, never sent.
        assert!(!pack.contains("=== tests/big.rs"), "{choice}");
        assert!(pack.contains("tests/it.rs: works"), "{choice}");
        assert!(pack.contains("src/lib.rs"));
        assert!(
            !pack.contains("=== tests/it.rs"),
            "{choice}: tests are out in both"
        );
    }
}

#[tokio::test]
async fn the_fit_check_can_be_cancelled_and_nothing_is_sent() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, entry| {
        entry["context_length"] = json!(30_000);
        entry["top_provider"]["context_length"] = json!(30_000);
    });
    let (_tmp, root) = repo(0, 160);
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    let events = rig.priced(Kind::Members).await;
    let report = fit_of(&events);
    assert_eq!(report.too_small.len(), 6, "every model is too small");
    assert!(report.swap_to.is_empty(), "no listed model is big enough");
    // A swap with nowhere to go says so instead of sending anything.
    rig.cmd.send(Cmd::FitSwap).unwrap();
    let Ev::Failed { message, .. } = rig.priced(Kind::Members).await.pop().unwrap() else {
        panic!()
    };
    assert!(message.contains("Nothing was sent"), "{message}");
    rig.cmd.send(Cmd::Decline).unwrap();
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn a_replacement_model_must_be_able_to_write_the_whole_stage() {
    let server = OfflineServer::start(&ids()).await;
    // Every model is too small to hold the pack; the leader is the only one with room, but its
    // output cap is 4k, so it cannot be proposed as a replacement.
    priced_listing(&server, |id, entry| {
        entry["context_length"] = json!(40_000);
        entry["top_provider"]["context_length"] = json!(40_000);
        if id == LEADER {
            entry["context_length"] = json!(400_000);
            entry["top_provider"]["context_length"] = json!(400_000);
            entry["top_provider"]["max_completion_tokens"] = json!(4_000);
        }
    });
    let (_tmp, root) = repo(0, 160);
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    let events = rig.priced(Kind::Members).await;
    let report = fit_of(&events);
    assert!(
        report.swap_to.is_empty(),
        "a 4k-output model is no replacement: {:?}",
        report.swap_to
    );
}

#[tokio::test]
async fn plan_my_idea_never_carries_a_pack_even_after_a_code_run() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    review_server(&server);
    let (_tmp, root) = repo(0, 0);
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    rig.priced(Kind::Members).await;
    rig.cmd.send(Cmd::Decline).unwrap();
    rig.cmd
        .send(Cmd::Submit("A tiny habit tracker".into()))
        .unwrap();
    let events = rig.priced(Kind::Members).await;
    let (_, notes) = quote_of(&events);
    assert!(
        notes.iter().all(|n| n.starts_with("Typical cost")),
        "no pack, no cache note: {notes:?}"
    );
    assert_eq!(
        notes.len(),
        1,
        "plan mode still gets its typical: {notes:?}"
    );
    rig.writers(6).await;
    // A format repair call has no system message; the writers do.
    for body in server
        .chat_bodies()
        .into_iter()
        .filter(|b| b["messages"].as_array().is_some_and(|m| m.len() == 2))
    {
        assert!(
            body["messages"][0]["content"].is_string(),
            "a plain system message"
        );
        assert_eq!(body["messages"][0]["content"], prompts::system_message());
    }
}

#[tokio::test]
async fn an_estimate_with_swap_never_changes_the_models_the_real_run_uses() {
    let server = OfflineServer::start(&ids()).await;
    // The leader's window is too small for six imaginary 64k-token PRDs, big enough for real ones.
    priced_listing(&server, |id, entry| {
        if id == LEADER {
            entry["context_length"] = json!(450_000);
            entry["top_provider"]["context_length"] = json!(450_000);
        }
    });
    review_server(&server);
    let (_tmp, root) = repo(0, 0);
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    rig.priced(Kind::Members).await;
    rig.cmd
        .send(Cmd::Estimate {
            blow: true,
            swap: true,
        })
        .unwrap();
    let events = rig
        .until(|e| matches!(e, Ev::Estimate { .. } | Ev::Failed { .. }))
        .await;
    let Some(Ev::Estimate { swapped, .. }) = events.last() else {
        panic!("estimate failed: {:?}", events.last().map(|_| "failed"));
    };
    assert!(
        !swapped.is_empty(),
        "the estimate proposes a swap for the leader"
    );
    rig.writers(6).await;
    rig.combine().await;
    assert!(
        server.chat_requests(LEADER) >= 1,
        "the real combine kept the leader the real PRDs fit"
    );
}

#[tokio::test]
async fn a_claude_model_is_fit_checked_with_the_dense_count_and_others_keep_the_estimate() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |id, entry| {
        if id == MODELS[1].1 {
            // Holds the estimate (about 66k tokens plus an answer) but not Claude's dense count.
            entry["context_length"] = json!(130_000);
            entry["top_provider"]["context_length"] = json!(130_000);
        } else if id == MODELS[0].1 {
            // A non-Claude model with the same window still fits by the estimate.
            entry["context_length"] = json!(130_000);
            entry["top_provider"]["context_length"] = json!(130_000);
        }
    });
    review_server(&server);
    let (_tmp, root) = repo(0, 160);
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    let events = rig.priced(Kind::Members).await;
    let report = fit_of(&events);
    let who: Vec<&str> = report.too_small.iter().map(|r| r.model.as_str()).collect();
    assert_eq!(who, [MODELS[1].1], "only the Claude seat is too small");
    assert!(!report.swap_to.is_empty());
    assert!(server.chat_bodies().is_empty(), "caught before any call");
}

#[tokio::test]
async fn a_combine_for_a_claude_leader_that_cannot_hold_the_dense_count_offers_a_swap() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |id, entry| {
        if id == LEADER {
            // Fits the writers' estimate of the pack, not the dense count plus six PRDs.
            entry["context_length"] = json!(140_000);
            entry["top_provider"]["context_length"] = json!(140_000);
        }
    });
    review_server(&server);
    let (_tmp, root) = repo(0, 160);
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    rig.priced(Kind::Members).await;
    rig.writers(6).await;
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    let events = rig.priced(Kind::Combine).await;
    let report = fit_of(&events);
    assert_eq!(report.kind, Kind::Combine);
    assert_eq!(report.too_small[0].model, LEADER);
    assert_ne!(report.swap_to[0].1, LEADER);
    assert_eq!(server.chat_requests(LEADER), 0);
}

#[tokio::test]
async fn a_too_long_prompt_400_is_never_retried_and_leads_to_the_fit_choices() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    for (nick, model) in MODELS {
        server.behave(model, Reply::Text(review_prd(nick)), 0, Some(0.01));
    }
    server.answer_when(
        Some(LEADER),
        "ONE complete ultimate code review",
        Reply::Http(
            400,
            json!({"code": 400, "message": "prompt is too long: 1089427 tokens > 1000000 maximum"}),
        ),
        None,
    );
    let (_tmp, root) = repo(0, 0);
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    rig.priced(Kind::Members).await;
    rig.writers(6).await;
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    rig.priced(Kind::Combine).await;
    rig.cmd.send(Cmd::Approve).unwrap();
    let events = rig
        .until(|e| matches!(e, Ev::Combine(CombineEv::Failed { .. })))
        .await;
    let Some(Ev::Combine(CombineEv::Failed { reason, .. })) = events.last() else {
        panic!()
    };
    assert!(engine::is_prompt_too_big(reason), "{reason}");
    assert!(reason.contains("Trying again cannot help"), "{reason}");
    assert_eq!(server.chat_requests(LEADER), 1, "a 400 is sent once");
    // Pricing again no longer treats that model as fitting: the fit screen offers a swap.
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    let events = rig.priced(Kind::Combine).await;
    let report = fit_of(&events);
    assert_eq!(report.kind, Kind::Combine);
    assert_eq!(report.too_small[0].model, LEADER);
    assert_ne!(report.swap_to[0].1, LEADER);
}

#[tokio::test]
async fn an_overflow_is_forgotten_when_a_new_pack_replaces_it() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    for (nick, model) in MODELS {
        server.behave(model, Reply::Text(review_prd(nick)), 0, Some(0.01));
    }
    server.answer_when(
        Some(LEADER),
        "ONE complete ultimate code review",
        Reply::Http(
            400,
            json!({"code": 400, "message": "prompt is too long: 1089427 tokens > 1000000 maximum"}),
        ),
        None,
    );
    let (_tmp, root) = repo(0, 0);
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    rig.priced(Kind::Members).await;
    rig.writers(6).await;
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    rig.priced(Kind::Combine).await;
    rig.cmd.send(Cmd::Approve).unwrap();
    rig.until(|e| matches!(e, Ev::Combine(CombineEv::Failed { .. })))
        .await;
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    let events = rig.priced(Kind::Combine).await;
    assert!(events.iter().any(|e| matches!(e, Ev::Fit(_))));
    // A new code run (the pack was read again) gives the model a fresh chance.
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    rig.priced(Kind::Members).await;
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    let events = rig.priced(Kind::Combine).await;
    assert!(
        events.iter().any(|e| matches!(e, Ev::Quote { .. })),
        "the old overflow no longer blocks the model"
    );
}

#[tokio::test]
async fn pricing_a_retry_runs_the_fit_check_and_sends_nothing() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    for (nick, model) in MODELS {
        server.behave(model, Reply::Text(review_prd(nick)), 0, Some(0.01));
    }
    server.behave(
        MODELS[0].1,
        Reply::Http(
            400,
            json!({"code": 400, "message": "prompt is too long: 1089427 tokens > 1000000 maximum"}),
        ),
        0,
        None,
    );
    let (_tmp, root) = repo(0, 0);
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    rig.priced(Kind::Members).await;
    rig.writers(6).await;
    assert_eq!(server.chat_requests(MODELS[0].1), 1);
    rig.cmd.send(Cmd::PrepareRetry(0)).unwrap();
    let events = rig
        .until(|e| matches!(e, Ev::Quote { .. } | Ev::Failed { .. }))
        .await;
    assert!(
        matches!(events.last(), Some(Ev::Failed { .. })),
        "no quote for a member that cannot hold the pack"
    );
    assert_eq!(
        server.chat_requests(MODELS[0].1),
        1,
        "nothing was sent again"
    );
}

#[tokio::test]
async fn bare_citations_get_their_full_path_when_the_pack_has_one_such_file_and_ambiguous_ones_stay()
 {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server, |_, _| {});
    let cited = |tag: &str| format!("{}See storage.py:12 and util.py:3.\n", review_prd(tag));
    for (nick, model) in MODELS {
        server.behave(model, Reply::Text(cited(nick)), 0, Some(0.01));
    }
    server.answer_when(
        None,
        "ONE complete ultimate code review",
        Reply::Text(combined(&cited("Ultimate"))),
        Some(0.05),
    );
    let (tmp, root) = repo(0, 0);
    let _keep = tmp;
    for path in ["pkg/storage.py", "pkg/util.py", "other/util.py"] {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, "def f():\n    return 1\n").unwrap();
    }
    let mut rig = new_rig(&server);
    rig.cmd.send(Cmd::SubmitCode(review_job(&root))).unwrap();
    rig.priced(Kind::Members).await;
    let folder = rig.writers(6).await;
    let ultimate = rig.combine().await;
    assert!(
        ultimate.contains("pkg/storage.py:12") && ultimate.contains(" util.py:3"),
        "{ultimate}"
    );
    assert!(!ultimate.contains("pkg/util.py:3") && !ultimate.contains("other/util.py:3"));
    let mut writers = 0;
    for entry in std::fs::read_dir(&folder).unwrap().flatten() {
        let name = entry
            .path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        if name.ends_with(".prd.md")
            && MODELS
                .iter()
                .any(|m| name.ends_with(&format!("-{}.prd.md", m.0)))
        {
            let text = std::fs::read_to_string(entry.path()).unwrap();
            assert!(text.contains("pkg/storage.py:12"), "{name}: {text}");
            assert!(text.contains(" util.py:3"), "{name}");
            writers += 1;
        }
    }
    assert!(writers == 6, "{writers} writer files checked");
    let audit = std::fs::read_dir(&folder)
        .unwrap()
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.ends_with("-combine-analysis.md")
        })
        .map(|e| std::fs::read_to_string(e.path()).unwrap())
        .next()
        .expect("an analysis file");
    assert!(
        audit.contains("## Citation fixer")
            && audit.contains("Ultimate PRD: 1 citation(s) given a full path, 1 ambiguous")
            && audit.contains("util.py"),
        "{audit}"
    );
}

/// Baseline captured on 051b66ba1; only the temporary repository path is normalized.
#[tokio::test]
async fn no_seats_code_modes_golden() {
    for mode in [Mode::Review, Mode::Feature] {
        let server = OfflineServer::start(&ids()).await;
        for (_, model) in MODELS {
            let prd = if mode == Mode::Review {
                review_prd(model)
            } else {
                feature_prd(model)
            };
            server.behave(model, Reply::Text(prd), 0, Some(0.01));
        }
        let (_repo, root) = repo(0, 0);
        let mut rig = new_rig(&server);
        rig.cmd
            .send(Cmd::SubmitCode(CodeJob {
                mode,
                repo: root.clone(),
                opts: PackOptions::default(),
                feature: "Add dark mode".into(),
                context: None,
            }))
            .unwrap();
        let events = rig.priced(Kind::Members).await;
        let (quote, notes) = quote_of(&events);
        let quote = format!("{quote:?}");
        rig.writers(6).await;
        let mut bodies = server.chat_bodies();
        bodies.sort_by_key(|b| b["model"].to_string());
        let actual = (serde_json::to_string_pretty(
            &json!({"quote": quote, "notes": notes, "requests": bodies}),
        )
        .unwrap()
            + "\n")
            .replace(root.to_str().unwrap(), "<REPO>");
        let name = if mode == Mode::Review {
            "review"
        } else {
            "feature"
        };
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("tests/fixtures/golden/{name}.json"));
        assert_eq!(actual, std::fs::read_to_string(path).unwrap());
    }
}
