mod support;
use squad::{
    config::{self, Config},
    engine::{self, Cmd, CombineEv, Ev, Kind, MemberEv},
    money::{Ledger, SharedLedger},
    prompts,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use support::*;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

const IDEA: &str = "A tiny habit tracker for night owls";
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

fn config(server: &OfflineServer, extra: &[(&str, &str)]) -> Config {
    let mut env: BTreeMap<String, String> = BTreeMap::new();
    env.insert("OPENROUTER_API_KEY".into(), "sk-or-test-key-123456".into());
    env.insert("OPENROUTER_BASE_URL".into(), server.base_url.clone());
    env.insert("HOME".into(), "/tmp/squad-test-home".into());
    env.insert("SQUAD_DATA_DIR".into(), "/tmp/squad-test-data".into());
    // The members come from the "file" so their order is the order written.
    let file: Vec<(String, String)> = MODELS
        .iter()
        .map(|(nick, model)| {
            (
                format!("SQUAD_MODEL_{}", nick.to_uppercase()),
                (*model).to_owned(),
            )
        })
        .collect();
    env.insert("SQUAD_JUDGE_MODEL".into(), LEADER.into());
    env.insert("SQUAD_FORMAT_MODEL".into(), FORMAT.into());
    for (k, v) in extra {
        env.insert((*k).into(), (*v).into());
    }
    config::from_entries(&file, &env, None).expect("config")
}

struct Rig {
    cmd: UnboundedSender<Cmd>,
    ev: UnboundedReceiver<Ev>,
    cwd: tempfile::TempDir,
    ledger: SharedLedger,
}
fn new_rig(cfg: Config) -> Rig {
    let (cwd, path) = temp_cwd();
    let ledger: SharedLedger = Arc::new(Mutex::new(Ledger::in_memory()));
    let (cmd, ev) = engine::spawn(cfg, path, ledger.clone()).unwrap();
    Rig {
        cmd,
        ev,
        cwd,
        ledger,
    }
}
impl Rig {
    async fn next(&mut self) -> Ev {
        tokio::time::timeout(Duration::from_secs(20), self.ev.recv())
            .await
            .expect("engine event in time")
            .expect("engine alive")
    }
    /// Submit the idea and wait for its quote.
    async fn quote(&mut self) -> Ev {
        self.cmd.send(Cmd::Submit(IDEA.into())).unwrap();
        loop {
            let ev = self.next().await;
            if matches!(ev, Ev::Quote { .. } | Ev::Failed { .. }) {
                return ev;
            }
        }
    }
    /// Approve and collect every member's final event.
    async fn run_members(&mut self, count: usize) -> BTreeMap<usize, MemberEv> {
        self.cmd.send(Cmd::Approve).unwrap();
        let mut done = BTreeMap::new();
        while done.len() < count {
            if let Ev::Member(i, ev @ (MemberEv::Done { .. } | MemberEv::Failed { .. })) =
                self.next().await
            {
                done.insert(i, ev);
            }
        }
        done
    }
}

#[tokio::test]
async fn six_parallel_requests_carry_the_exact_prompts() {
    let server = OfflineServer::start(&ids()).await;
    for (_, model) in MODELS {
        server.behave(model, Reply::Text(full_prd(model, 260)), 400, Some(0.01));
    }
    let mut rig = new_rig(config(&server, &[]));
    let Ev::Quote {
        kind,
        quote,
        skipped,
    } = rig.quote().await
    else {
        panic!("quote")
    };
    assert_eq!(kind, Kind::Members);
    assert!(skipped.is_empty());
    assert_eq!(quote.lines.len(), 6);
    assert!(quote.total() > 0, "worst case is priced before any call");
    // Nothing was sent while the price was only being shown.
    assert!(server.chat_bodies().is_empty());
    let done = rig.run_members(6).await;
    assert!(done.values().all(|e| matches!(e, MemberEv::Done { .. })));
    let bodies = server.chat_bodies();
    assert_eq!(bodies.len(), 6);
    assert_eq!(server.peak_concurrency(), 6, "all six calls overlap");
    for body in &bodies {
        assert_eq!(body["stream"], true);
        assert_eq!(body["max_tokens"], 64000);
        assert_eq!(body["reasoning"]["effort"], "medium");
        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0]["role"], "system");
        assert_eq!(messages[0]["content"], prompts::system_message());
        assert_eq!(messages[1]["role"], "user");
        assert_eq!(messages[1]["content"], prompts::member_user_message(IDEA));
        assert!(
            messages[1]["content"]
                .as_str()
                .unwrap()
                .starts_with("USER IDEA:\nA tiny habit tracker")
        );
    }
    // Every member's alias was requested exactly once, and each PRD was saved.
    for (nick, model) in MODELS {
        assert_eq!(server.chat_requests(model), 1, "{model}");
        let file = rig
            .cwd
            .path()
            .join(format!("squad-prds/a-tiny-habit-tracker-for-night-owls/a-tiny-habit-tracker-for-night-owls-{nick}.prd.md"));
        assert!(file.exists(), "{}", file.display());
    }
}

#[tokio::test]
async fn a_failed_member_does_not_block_the_others() {
    let server = OfflineServer::start(&ids()).await;
    server.behave("~x-ai/grok-latest", Reply::Status(500), 0, None);
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    let done = rig.run_members(6).await;
    let failed: Vec<_> = done
        .iter()
        .filter(|(_, e)| matches!(e, MemberEv::Failed { .. }))
        .collect();
    assert_eq!(failed.len(), 1);
    assert_eq!(*failed[0].0, 3, "grok is the fourth member");
    let MemberEv::Failed { reason, cost } = failed[0].1 else {
        unreachable!()
    };
    assert!(reason.contains("HTTP 5xx"), "{reason}");
    assert_eq!(cost.micros, 0, "a refused request is not billed");
    assert_eq!(
        done.values()
            .filter(|e| matches!(e, MemberEv::Done { .. }))
            .count(),
        5
    );
    // The refusal was not retried.
    assert_eq!(server.chat_requests("~x-ai/grok-latest"), 1);
}

#[tokio::test]
async fn combine_sends_anonymised_plans_with_the_idea() {
    let server = OfflineServer::start(&ids()).await;
    for (nick, model) in MODELS {
        server.behave(
            model,
            Reply::Text(full_prd(&format!("UNIQUE-{nick}"), 130)),
            0,
            Some(0.01),
        );
    }
    server.behave(
        LEADER,
        Reply::Text(full_prd("Ultimate", 130)),
        0,
        Some(0.05),
    );
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    rig.run_members(6).await;
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    let combine_quote = loop {
        if let Ev::Quote {
            kind: Kind::Combine,
            quote,
            ..
        } = rig.next().await
        {
            break quote;
        }
    };
    assert_eq!(combine_quote.lines.len(), 1);
    assert_eq!(
        server.chat_bodies().len(),
        6,
        "pricing the combine sends nothing"
    );
    rig.cmd.send(Cmd::Approve).unwrap();
    let path = loop {
        match rig.next().await {
            Ev::Combine(CombineEv::Done { path, text, .. }) => {
                assert!(text.contains("Ultimate"));
                break path;
            }
            Ev::Combine(CombineEv::Failed { reason, .. }) => panic!("{reason}"),
            _ => {}
        }
    };
    assert!(path.ends_with("a-tiny-habit-tracker-for-night-owls-ultimate.prd.md"));
    assert!(path.exists());
    let bodies = server.chat_bodies();
    assert_eq!(bodies.len(), 7);
    let leader = bodies.iter().find(|b| b["model"] == LEADER).unwrap();
    assert_eq!(leader["messages"][0]["content"], prompts::system_message());
    let user = leader["messages"][1]["content"].as_str().unwrap();
    assert!(user.starts_with(&format!(
        "USER IDEA:\n{IDEA}\n\nBelow are 6 complete PRDs for this idea"
    )));
    assert!(user.contains("Plan A to Plan F in random order"));
    for label in ["Plan A", "Plan B", "Plan C", "Plan D", "Plan E", "Plan F"] {
        assert_eq!(
            user.matches(&format!("=== {label} ===")).count(),
            1,
            "{label}"
        );
    }
    assert!(!user.contains("Plan G"));
    for (nick, model) in MODELS {
        assert!(!user.contains(model), "model id leaked: {model}");
        // The PRDs carry a unique marker; each appears once, but the nick as a bare name never.
        assert_eq!(
            user.matches(&format!("UNIQUE-{nick} section 1 body"))
                .count(),
            1
        );
    }
    assert!(user.contains("Output only the final PRD in Markdown."));
}

#[tokio::test]
async fn format_repair_runs_only_for_missing_sections_and_never_shrinks() {
    let server = OfflineServer::start(&ids()).await;
    // opus and kimi miss sections 12 and 13; everyone else is complete.
    server.behave(
        "~anthropic/claude-opus-latest",
        Reply::Text(short_prd("opus", 520)),
        0,
        Some(0.01),
    );
    server.behave(
        "~moonshotai/kimi-pro-latest",
        Reply::Text(short_prd("kimi", 520)),
        0,
        Some(0.01),
    );
    // The repair for the first call restores both sections; the rig is a shrunken summary.
    server.repair_with(Reply::Text(full_prd("Repaired", 1300)));
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    let done = rig.run_members(6).await;
    let repairs: Vec<_> = server
        .chat_bodies()
        .into_iter()
        .filter(|b| {
            b["messages"][0]["content"]
                .as_str()
                .is_some_and(|c| c.starts_with("The PRD below must use exactly"))
        })
        .collect();
    assert_eq!(
        repairs.len(),
        2,
        "one repair per incomplete PRD, none for complete ones"
    );
    assert!(repairs.iter().all(|b| b["model"] == FORMAT));
    assert!(repairs[0]["messages"].as_array().unwrap().len() == 1);
    let MemberEv::Done { text, warning, .. } = &done[&1] else {
        panic!()
    };
    assert!(text.contains("Repaired"), "complete repair is kept");
    assert!(warning.is_none(), "{warning:?}");
    // Now a repair that would shrink the PRD: the original stays and a warning shows.
    let server = OfflineServer::start(&ids()).await;
    server.behave(
        "~anthropic/claude-opus-latest",
        Reply::Text(short_prd("opus", 520)),
        0,
        Some(0.01),
    );
    server.repair_with(Reply::Text("## 1. Vision and concept\nshort".into()));
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    let done = rig.run_members(6).await;
    let MemberEv::Done { text, warning, .. } = &done[&1] else {
        panic!()
    };
    assert!(text.contains("opus section 1 body"), "original kept");
    let warning = warning.as_deref().expect("warning shown");
    assert!(warning.contains("shortened"), "{warning}");
    let saved = std::fs::read_to_string(
        rig.cwd.path().join("squad-prds/a-tiny-habit-tracker-for-night-owls/a-tiny-habit-tracker-for-night-owls-opus.prd.md"),
    )
    .unwrap();
    assert!(saved.contains("opus section 1 body"));
    assert_eq!(
        server
            .chat_bodies()
            .iter()
            .filter(|b| b["model"] == FORMAT && b["messages"].as_array().unwrap().len() == 1)
            .count(),
        1
    );
}

#[tokio::test]
async fn a_second_run_in_the_same_folder_gets_a_numbered_idea_folder() {
    let server = OfflineServer::start(&ids()).await;
    let mut rig = new_rig(config(&server, &[]));
    for _ in 0..2 {
        rig.quote().await;
        rig.cmd.send(Cmd::Approve).unwrap();
        // Wait for the folder, then let the six calls finish.
        let mut finished = 0;
        while finished < 6 {
            if let Ev::Member(_, MemberEv::Done { .. } | MemberEv::Failed { .. }) = rig.next().await
            {
                finished += 1;
            }
        }
    }
    let root = rig.cwd.path().join("squad-prds");
    assert!(
        root.join(
            "a-tiny-habit-tracker-for-night-owls/a-tiny-habit-tracker-for-night-owls-gemini.prd.md"
        )
        .exists()
    );
    assert!(root.join("a-tiny-habit-tracker-for-night-owls-2/a-tiny-habit-tracker-for-night-owls-2-gemini.prd.md").exists());
}

#[tokio::test]
async fn the_daily_cap_refuses_before_any_request() {
    let server = OfflineServer::start(&ids()).await;
    let mut rig = new_rig(config(&server, &[("SQUAD_DAILY_MAX_USD", "0.01")]));
    rig.quote().await;
    rig.cmd.send(Cmd::Approve).unwrap();
    let message = loop {
        if let Ev::Failed { message, .. } = rig.next().await {
            break message;
        }
    };
    assert!(message.contains("daily cap"), "{message}");
    assert!(server.chat_bodies().is_empty(), "nothing was sent");
    assert_eq!(rig.ledger.lock().unwrap().spent(), 0);
}

#[tokio::test]
async fn declining_the_price_sends_nothing() {
    let server = OfflineServer::start(&ids()).await;
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    rig.cmd.send(Cmd::Decline).unwrap();
    rig.cmd.send(Cmd::Approve).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn an_unlisted_alias_is_skipped_not_called() {
    let listed: Vec<&str> = ids()
        .into_iter()
        .filter(|id| *id != "~x-ai/grok-latest")
        .collect();
    let server = OfflineServer::start(&listed).await;
    let mut rig = new_rig(config(&server, &[]));
    let Ev::Quote { quote, skipped, .. } = rig.quote().await else {
        panic!()
    };
    assert_eq!(quote.lines.len(), 5);
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0].0, "grok");
    assert!(skipped[0].1.contains("price is unknown"));
    let done = rig.run_members(5).await;
    assert!(
        !done.contains_key(&3),
        "the skipped member was never started"
    );
    assert_eq!(server.chat_requests("~x-ai/grok-latest"), 0);
    assert_eq!(server.chat_bodies().len(), 5);
}

#[tokio::test]
async fn a_cut_connection_is_never_resent_and_stays_counted() {
    let server = OfflineServer::start(&ids()).await;
    server.behave(
        "~google/gemini-neon-latest",
        Reply::Cut(full_prd("cut", 260)),
        0,
        None,
    );
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    let done = rig.run_members(6).await;
    let MemberEv::Failed { reason, cost } = &done[&0] else {
        panic!("{:?}", done[&0])
    };
    assert!(reason.contains("may have been billed"), "{reason}");
    assert!(cost.unknown && cost.micros > 0, "held at the worst case");
    assert_eq!(server.chat_requests("~google/gemini-neon-latest"), 1);
}
