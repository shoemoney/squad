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

/// Every event of one member, in order, until it settles.
fn member_events(events: &[Ev], index: usize) -> Vec<MemberEv> {
    events
        .iter()
        .filter_map(|e| match e {
            Ev::Member(i, ev) if *i == index => Some(ev.clone()),
            _ => None,
        })
        .collect()
}
impl Rig {
    /// Approve and keep every event until `count` members have settled.
    async fn run_members_events(&mut self, count: usize) -> Vec<Ev> {
        self.cmd.send(Cmd::Approve).unwrap();
        let mut seen = Vec::new();
        let mut settled = 0;
        while settled < count {
            let ev = self.next().await;
            if matches!(
                ev,
                Ev::Member(_, MemberEv::Done { .. } | MemberEv::Failed { .. })
            ) {
                settled += 1;
            }
            seen.push(ev);
        }
        seen
    }
}
fn joined(events: &[MemberEv], pick: fn(&MemberEv) -> Option<&str>) -> String {
    events.iter().filter_map(pick).collect()
}
fn text_of(e: &MemberEv) -> Option<&str> {
    match e {
        MemberEv::Text(t) => Some(t),
        _ => None,
    }
}
fn think_of(e: &MemberEv) -> Option<&str> {
    match e {
        MemberEv::Think(t) => Some(t),
        _ => None,
    }
}

#[tokio::test]
async fn the_screen_gets_the_exact_prompt_then_the_streamed_text_and_reasoning() {
    let server = OfflineServer::start(&ids()).await;
    let reasoning = "first I weigh the habit loop then the night owl angle".to_owned();
    let answer = full_prd("Streamed", 260);
    server.behave(
        "~anthropic/claude-opus-latest",
        Reply::Thinking(reasoning.clone(), answer.clone()),
        0,
        Some(0.01),
    );
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    let events = rig.run_members_events(6).await;
    let opus = member_events(&events, 1);
    let MemberEv::Prompt {
        label,
        model,
        system,
        user,
    } = opus
        .iter()
        .find(|e| matches!(e, MemberEv::Prompt { .. }))
        .unwrap()
    else {
        unreachable!()
    };
    assert_eq!(label, "Writing the PRD");
    assert_eq!(model, "~anthropic/claude-opus-latest");
    assert_eq!(system.as_deref(), Some(prompts::system_message().as_str()));
    assert_eq!(user, &prompts::member_user_message(IDEA));
    // The prompt comes before any text, and the text is the whole answer, untrimmed.
    let first_prompt = opus
        .iter()
        .position(|e| matches!(e, MemberEv::Prompt { .. }))
        .unwrap();
    let first_text = opus
        .iter()
        .position(|e| matches!(e, MemberEv::Text(_)))
        .unwrap();
    assert!(first_prompt < first_text);
    assert_eq!(joined(&opus, text_of), answer);
    assert_eq!(joined(&opus, think_of), reasoning);
    // Reasoning is not mixed into the answer, and the saved file is the PRD only.
    assert!(!joined(&opus, text_of).contains("night owl angle"));
    let saved = std::fs::read_to_string(rig.cwd.path().join(
        "squad-prds/a-tiny-habit-tracker-for-night-owls/a-tiny-habit-tracker-for-night-owls-opus.prd.md",
    ))
    .unwrap();
    assert_eq!(saved.trim(), answer.trim());
    assert!(!saved.contains("USER IDEA") && !saved.contains("night owl angle"));
    // Members that never reasoned streamed no reasoning.
    assert_eq!(joined(&member_events(&events, 0), think_of), "");
}

#[tokio::test]
async fn a_format_repair_shows_its_own_prompt_and_streamed_output() {
    let server = OfflineServer::start(&ids()).await;
    server.behave(
        "~anthropic/claude-opus-latest",
        Reply::Text(short_prd("opus", 520)),
        0,
        Some(0.01),
    );
    let repaired = full_prd("Repaired", 1300);
    server.repair_with(Reply::Text(repaired.clone()));
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    let events = rig.run_members_events(6).await;
    let opus = member_events(&events, 1);
    let prompts_seen: Vec<_> = opus
        .iter()
        .filter_map(|e| match e {
            MemberEv::Prompt {
                label,
                model,
                system,
                user,
            } => Some((label.clone(), model.clone(), system.clone(), user.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(prompts_seen.len(), 2, "the write, then the repair");
    let (label, model, system, user) = &prompts_seen[1];
    assert_eq!(label, "Format repair");
    assert_eq!(model, FORMAT);
    assert!(system.is_none());
    assert!(user.starts_with("The PRD below must use exactly"));
    assert!(user.contains("opus section 1 body"));
    let repair_at = opus
        .iter()
        .rposition(|e| matches!(e, MemberEv::Prompt { .. }))
        .unwrap();
    assert!(matches!(opus[repair_at - 1], MemberEv::Repairing));
    assert_eq!(joined(&opus[repair_at..], text_of), repaired);
}

#[tokio::test]
async fn the_combine_shows_the_full_leader_prompt_then_its_output() {
    let server = OfflineServer::start(&ids()).await;
    let ultimate = full_prd("Ultimate", 130);
    server.behave(LEADER, Reply::Text(ultimate.clone()), 0, Some(0.05));
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    rig.run_members(6).await;
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    loop {
        if matches!(
            rig.next().await,
            Ev::Quote {
                kind: Kind::Combine,
                ..
            }
        ) {
            break;
        }
    }
    rig.cmd.send(Cmd::Approve).unwrap();
    let mut seen = Vec::new();
    loop {
        if let Ev::Combine(ev) = rig.next().await {
            let last = matches!(ev, CombineEv::Done { .. } | CombineEv::Failed { .. });
            seen.push(ev);
            if last {
                break;
            }
        }
    }
    let CombineEv::Prompt {
        model,
        system,
        user,
        ..
    } = seen
        .iter()
        .find(|e| matches!(e, CombineEv::Prompt { .. }))
        .unwrap()
    else {
        unreachable!()
    };
    assert_eq!(model, LEADER);
    assert_eq!(system.as_deref(), Some(prompts::system_message().as_str()));
    for label in ["Plan A", "Plan B", "Plan C", "Plan D", "Plan E", "Plan F"] {
        assert!(user.contains(&format!("=== {label} ===")), "{label}");
    }
    // The prompt on screen is byte for byte the one the server received.
    let sent = server
        .chat_bodies()
        .into_iter()
        .find(|b| b["model"] == LEADER)
        .unwrap();
    assert_eq!(sent["messages"][1]["content"].as_str().unwrap(), user);
    let streamed: String = seen
        .iter()
        .filter_map(|e| match e {
            CombineEv::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(streamed, ultimate);
}

#[tokio::test]
async fn a_provider_error_shows_its_real_status_and_message() {
    let server = OfflineServer::start(&ids()).await;
    let error = serde_json::json!({
        "code": 502,
        "message": "Provider returned error",
        "metadata": {"provider_name": "DeepSeek", "raw": "upstream connect error: reset before headers"}
    });
    server.behave(
        "~deepseek/deepseek-flash-latest",
        Reply::MidError("The beginning of a PRD".into(), error.clone()),
        0,
        None,
    );
    server.behave(
        "~x-ai/grok-latest",
        Reply::Http(429, serde_json::json!({"code": 429, "message": "slow down", "metadata": {"provider_name": "xAI"}})),
        0,
        None,
    );
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    let done = rig.run_members(6).await;
    let MemberEv::Failed { reason, .. } = &done[&4] else {
        panic!("{:?}", done[&4])
    };
    for part in [
        "HTTP 502",
        "Provider returned error",
        "DeepSeek",
        "upstream connect error: reset before headers",
    ] {
        assert!(reason.contains(part), "{part} missing from: {reason}");
    }
    let MemberEv::Failed { reason, .. } = &done[&3] else {
        panic!("{:?}", done[&3])
    };
    assert!(
        reason.contains("HTTP 429") && reason.contains("slow down") && reason.contains("xAI"),
        "{reason}"
    );
}

#[tokio::test]
async fn a_failed_member_is_retried_only_when_asked_priced_and_approved() {
    let server = OfflineServer::start(&ids()).await;
    let error = serde_json::json!({"code": 502, "message": "Provider returned error"});
    let deepseek = "~deepseek/deepseek-flash-latest";
    server.behave(deepseek, Reply::MidError("partial".into(), error), 0, None);
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    let done = rig.run_members(6).await;
    assert!(matches!(done[&4], MemberEv::Failed { .. }));
    // Never automatic: the failure is not resent on its own.
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(server.chat_requests(deepseek), 1);
    // Asking for the price sends nothing and shows that one model's worst case.
    rig.cmd.send(Cmd::PrepareRetry(4)).unwrap();
    let quote = loop {
        match rig.next().await {
            Ev::Quote {
                kind: Kind::Retry(4),
                quote,
                ..
            } => break quote,
            Ev::Failed { message, .. } => panic!("{message}"),
            _ => {}
        }
    };
    assert_eq!(quote.lines.len(), 1);
    assert_eq!(quote.lines[0].label, "deepseek");
    assert_eq!(quote.lines[0].model, deepseek);
    assert!(quote.lines[0].micros > 0);
    assert_eq!(server.chat_requests(deepseek), 1, "pricing sent nothing");
    // Declining sends nothing, and a stray Approve afterwards sends nothing either.
    rig.cmd.send(Cmd::Decline).unwrap();
    rig.cmd.send(Cmd::Approve).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(server.chat_requests(deepseek), 1);
    // Price again, approve: exactly one more call, and the PRD lands and is saved.
    server.behave(
        deepseek,
        Reply::Text(full_prd("Second try", 260)),
        0,
        Some(0.01),
    );
    rig.cmd.send(Cmd::PrepareRetry(4)).unwrap();
    loop {
        if matches!(
            rig.next().await,
            Ev::Quote {
                kind: Kind::Retry(4),
                ..
            }
        ) {
            break;
        }
    }
    rig.cmd.send(Cmd::Approve).unwrap();
    let mut events = Vec::new();
    loop {
        let ev = rig.next().await;
        let end = matches!(
            ev,
            Ev::Member(4, MemberEv::Done { .. } | MemberEv::Failed { .. })
        );
        events.push(ev);
        if end {
            break;
        }
    }
    let member = member_events(&events, 4);
    assert!(matches!(member.last(), Some(MemberEv::Done { .. })));
    let MemberEv::Prompt { label, .. } = member
        .iter()
        .find(|e| matches!(e, MemberEv::Prompt { .. }))
        .unwrap()
    else {
        unreachable!()
    };
    assert_eq!(label, "Retry");
    assert_eq!(server.chat_requests(deepseek), 2);
    assert!(rig.cwd.path().join(
        "squad-prds/a-tiny-habit-tracker-for-night-owls/a-tiny-habit-tracker-for-night-owls-deepseek.prd.md"
    ).exists());
}

#[tokio::test]
async fn a_retry_above_the_daily_cap_is_refused_before_any_request() {
    let server = OfflineServer::start(&ids()).await;
    let grok = "~x-ai/grok-latest";
    server.behave(grok, Reply::Status(500), 0, None);
    let mut rig = new_rig(config(&server, &[("SQUAD_DAILY_MAX_USD", "5")]));
    rig.quote().await;
    rig.run_members(6).await;
    // Use up the rest of the day, so one more call cannot fit.
    let spent = rig.ledger.lock().unwrap().spent();
    rig.ledger
        .lock()
        .unwrap()
        .reserve(5_000_000 - spent, 5_000_000)
        .unwrap();
    rig.cmd.send(Cmd::PrepareRetry(3)).unwrap();
    loop {
        if matches!(
            rig.next().await,
            Ev::Quote {
                kind: Kind::Retry(3),
                ..
            }
        ) {
            break;
        }
    }
    rig.cmd.send(Cmd::Approve).unwrap();
    loop {
        if let Ev::Failed { kind, message } = rig.next().await {
            assert_eq!(kind, Kind::Retry(3));
            assert!(message.contains("daily cap"), "{message}");
            break;
        }
    }
    assert_eq!(server.chat_requests(grok), 1);
}
