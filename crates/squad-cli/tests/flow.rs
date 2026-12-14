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
    config_n(server, 6, extra)
}

fn config_n(server: &OfflineServer, members: usize, extra: &[(&str, &str)]) -> Config {
    let mut env: BTreeMap<String, String> = BTreeMap::new();
    env.insert("OPENROUTER_API_KEY".into(), "sk-or-test-key-123456".into());
    env.insert("OPENROUTER_BASE_URL".into(), server.base_url.clone());
    env.insert("HOME".into(), "/tmp/squad-test-home".into());
    env.insert("SQUAD_DATA_DIR".into(), "/tmp/squad-test-data".into());
    // The members come from the "file" so their order is the order written.
    let file: Vec<(String, String)> = MODELS
        .iter()
        .take(members)
        .map(|(nick, model)| {
            (
                format!("SQUAD_MODEL_{}", nick.to_uppercase()),
                (*model).to_owned(),
            )
        })
        .collect();
    env.insert("SQUAD_JUDGE_MODEL".into(), LEADER.into());
    env.insert("SQUAD_FORMAT_MODEL".into(), FORMAT.into());
    // Most tests run without fallbacks; the fallback tests name them.
    env.insert("SQUAD_FALLBACK_MODELS".into(), String::new());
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
    // Retries wait 10 ms here instead of 5 s.
    let tuning = engine::Tuning {
        retry_wait: Duration::from_millis(10),
    };
    let (cmd, ev) = engine::spawn_tuned(cfg, path, ledger.clone(), tuning).unwrap();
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
        ..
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
        assert_eq!(body["reasoning"]["effort"], "low");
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
    // The idea as typed is saved beside the PRDs, so a saved plan reopens with its exact words.
    let saved = std::fs::read_to_string(
        rig.cwd
            .path()
            .join("squad-prds/a-tiny-habit-tracker-for-night-owls/idea.txt"),
    )
    .unwrap();
    assert_eq!(saved.trim(), IDEA);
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
    // Any failure is tried 3 times in all, with no fallback configured here.
    assert_eq!(server.chat_requests("~x-ai/grok-latest"), 3);
    assert!(reason.contains("3 attempts failed"), "{reason}");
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
    assert_eq!(
        leader["reasoning"]["effort"], "low",
        "the leader combines at low effort"
    );
    let user = leader["messages"][1]["content"].as_str().unwrap();
    assert!(user.starts_with(&format!(
        "USER IDEA:\n{IDEA}\n\nYou are a principal product manager"
    )));
    assert!(user.contains("The 6 source PRDs"));
    assert!(
        user.contains("plan-a.prd, plan-b.prd, plan-c.prd, plan-d.prd, plan-e.prd, plan-f.prd.")
    );
    for label in [
        "plan-a.prd",
        "plan-b.prd",
        "plan-c.prd",
        "plan-d.prd",
        "plan-e.prd",
        "plan-f.prd",
    ] {
        assert_eq!(
            user.matches(&format!("=== {label} ===")).count(),
            1,
            "{label}"
        );
    }
    assert!(!user.contains("plan-g.prd"));
    for (nick, model) in MODELS {
        assert!(!user.contains(model), "model id leaked: {model}");
        // The PRDs carry a unique marker; each appears once, but the nick as a bare name never.
        assert_eq!(
            user.matches(&format!("UNIQUE-{nick} section 1 body"))
                .count(),
            1
        );
    }
    assert!(user.contains("`# Analysis`, `# Master PRD`, `# Audit`"));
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
    server.repair_with(Reply::Text("## 1. Product summary\nshort".into()));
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
async fn a_cut_connection_is_tried_three_times_and_every_attempt_stays_counted() {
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
    assert_eq!(server.chat_requests("~google/gemini-neon-latest"), 3);
    // Three unknown attempts count three worst cases, not one.
    let one = {
        let mut rig = new_rig(config(&server, &[]));
        let Ev::Quote { quote, .. } = rig.quote().await else {
            panic!()
        };
        quote.lines[0].micros
    };
    assert!(cost.micros >= one * 3 - 3, "{} vs {}", cost.micros, one * 3);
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
    for label in [
        "plan-a.prd",
        "plan-b.prd",
        "plan-c.prd",
        "plan-d.prd",
        "plan-e.prd",
        "plan-f.prd",
    ] {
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
    // After its 3 automatic tries a failed member is not resent on its own.
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(server.chat_requests(deepseek), 3);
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
    assert_eq!(server.chat_requests(deepseek), 3, "pricing sent nothing");
    // Declining sends nothing, and a stray Approve afterwards sends nothing either.
    rig.cmd.send(Cmd::Decline).unwrap();
    rig.cmd.send(Cmd::Approve).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(server.chat_requests(deepseek), 3);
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
    assert_eq!(server.chat_requests(deepseek), 4);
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
    assert_eq!(
        server.chat_requests(grok),
        3,
        "no new request after the cap refusal"
    );
}

#[tokio::test]
async fn the_price_title_counts_the_real_members() {
    let server = OfflineServer::start(&ids()).await;
    let mut rig = new_rig(config_n(&server, 4, &[]));
    let Ev::Quote { quote, .. } = rig.quote().await else {
        panic!("quote")
    };
    assert_eq!(quote.title, "Four PRDs written at the same time");
    assert_eq!(quote.lines.len(), 4);
    let server = OfflineServer::start(&ids()).await;
    let mut rig = new_rig(config(&server, &[]));
    let Ev::Quote { quote, .. } = rig.quote().await else {
        panic!("quote")
    };
    assert_eq!(quote.title, "Six PRDs written at the same time");
}

const FALLBACKS: &str = "minimax/minimax-m4,meta/muse-ember";
const FB1: &str = "minimax/minimax-m4";
const FB2: &str = "meta/muse-ember";

fn ids_fb() -> Vec<&'static str> {
    ids().into_iter().chain([FB1, FB2]).collect()
}

fn rate_limit() -> serde_json::Value {
    serde_json::json!({"code": 429, "message": "slow down", "metadata": {"provider_name": "DeepSeek"}})
}

/// Approve and keep every event until member `index` settles.
async fn until_member_settles(rig: &mut Rig, index: usize) -> Vec<MemberEv> {
    rig.cmd.send(Cmd::Approve).unwrap();
    let mut events = Vec::new();
    loop {
        let ev = rig.next().await;
        let end = matches!(
            ev,
            Ev::Member(i, MemberEv::Done { .. } | MemberEv::Failed { .. }) if i == index
        );
        events.push(ev);
        if end {
            break;
        }
    }
    member_events(&events, index)
}

fn notes(events: &[MemberEv]) -> Vec<String> {
    events
        .iter()
        .filter_map(|e| match e {
            MemberEv::Retrying(n) => Some(n.clone()),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn a_400_goes_straight_to_the_fallback_without_retrying() {
    let server = OfflineServer::start(&ids_fb()).await;
    let deepseek = "~deepseek/deepseek-flash-latest";
    server.behave(
        deepseek,
        Reply::Http(
            400,
            serde_json::json!({"code": 400, "message": "invalid argument"}),
        ),
        0,
        Some(0.01),
    );
    server.behave(FB1, Reply::Text(full_prd("fallback", 260)), 0, Some(0.01));
    let mut rig = new_rig(config(&server, &[("SQUAD_FALLBACK_MODELS", FALLBACKS)]));
    rig.quote().await;
    let member = until_member_settles(&mut rig, 4).await;
    let notes = notes(&member);
    assert_eq!(server.chat_requests(deepseek), 1, "a 400 is not retried");
    assert_eq!(server.chat_requests(FB1), 1);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("HTTP 400:") && notes[0].contains("invalid argument"),
        "{}",
        notes[0]
    );
    assert!(
        notes[0].contains("which retrying will not fix, so the fallback model takes over"),
        "{}",
        notes[0]
    );
}

#[tokio::test]
async fn a_429_is_retried_on_the_same_model_and_the_member_says_so() {
    let server = OfflineServer::start(&ids_fb()).await;
    let deepseek = "~deepseek/deepseek-flash-latest";
    server.behave(
        deepseek,
        Reply::FailThen(
            Box::new(Reply::Http(429, rate_limit())),
            2,
            Box::new(Reply::Text(full_prd("deepseek", 260))),
        ),
        0,
        Some(0.01),
    );
    let mut rig = new_rig(config(&server, &[("SQUAD_FALLBACK_MODELS", FALLBACKS)]));
    rig.quote().await;
    let member = until_member_settles(&mut rig, 4).await;
    let notes = notes(&member);
    assert_eq!(notes.len(), 2, "{notes:?}");
    for (n, note) in notes.iter().enumerate() {
        assert!(note.contains("OpenRouter returned HTTP 429"), "{note}");
        assert!(note.contains("slow down"), "{note}");
        assert!(note.contains("retrying in"), "{note}");
        assert!(note.contains(&format!("attempt {} of 3", n + 2)), "{note}");
        assert!(
            note.contains("falls back to minimax/minimax-m4 after 3 failures"),
            "{note}"
        );
    }
    let MemberEv::Done { cost, .. } = member.last().unwrap() else {
        panic!("{:?}", member.last())
    };
    assert!(!cost.unknown);
    assert_eq!(server.chat_requests(deepseek), 3);
    assert_eq!(server.chat_requests(FB1), 0, "the fallback was not needed");
    // Each attempt shows its own prompt segment.
    let labels: Vec<&str> = member
        .iter()
        .filter_map(|e| match e {
            MemberEv::Prompt { label, .. } => Some(label.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        labels,
        [
            "Writing the PRD",
            "Writing the PRD · attempt 2 of 3",
            "Writing the PRD · attempt 3 of 3"
        ]
    );
}

#[tokio::test]
async fn a_provider_retry_after_longer_than_the_flat_wait_is_honoured() {
    let server = OfflineServer::start(&ids()).await;
    let grok = "~x-ai/grok-latest";
    server.behave(
        grok,
        Reply::FailThen(
            Box::new(Reply::HttpAfter(429, rate_limit(), 1)),
            1,
            Box::new(Reply::Text(full_prd("grok", 260))),
        ),
        0,
        Some(0.01),
    );
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    let started = std::time::Instant::now();
    let done = rig.run_members(6).await;
    assert!(
        started.elapsed() >= Duration::from_secs(1),
        "waited the 1 s asked for"
    );
    assert!(matches!(done[&3], MemberEv::Done { .. }));
    assert_eq!(server.chat_requests(grok), 2);
}

#[tokio::test]
async fn any_failure_is_retried_but_every_attempt_is_counted() {
    let server = OfflineServer::start(&ids()).await;
    let deepseek = "~deepseek/deepseek-flash-latest";
    let error = serde_json::json!({"code": 502, "message": "Provider returned error"});
    server.behave(
        deepseek,
        Reply::FailThen(
            Box::new(Reply::MidError("partial".into(), error)),
            1,
            Box::new(Reply::Text(full_prd("deepseek", 260))),
        ),
        0,
        Some(0.01),
    );
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    let member = until_member_settles(&mut rig, 4).await;
    let notes = notes(&member);
    assert_eq!(notes.len(), 1);
    assert!(
        notes[0].contains("OpenRouter returned HTTP 502: "),
        "{}",
        notes[0]
    );
    assert!(notes[0].contains("Provider returned error"), "{}", notes[0]);
    let MemberEv::Done { cost, .. } = member.last().unwrap() else {
        panic!()
    };
    assert!(
        cost.unknown,
        "the cut attempt may have been billed and stays counted"
    );
    assert_eq!(server.chat_requests(deepseek), 2);
}

#[tokio::test]
async fn after_three_failures_the_fallbacks_are_tried_in_order_and_named() {
    let server = OfflineServer::start(&ids_fb()).await;
    let grok = "~x-ai/grok-latest";
    server.behave(grok, Reply::Status(500), 0, None);
    server.behave(FB1, Reply::Status(503), 0, None);
    server.behave(FB2, Reply::Text(full_prd("muse", 260)), 0, Some(0.01));
    let mut rig = new_rig(config(&server, &[("SQUAD_FALLBACK_MODELS", FALLBACKS)]));
    let Ev::Quote { quote, .. } = rig.quote().await else {
        panic!()
    };
    let extra = quote
        .extra
        .clone()
        .expect("the price shows the retry and fallback worst case");
    assert!(
        extra
            .label
            .contains("up to 3 tries, then the fallback models minimax-m4, then muse-ember (each also up to 3 tries)"),
        "{}",
        extra.label
    );
    assert!(extra.micros > 0 && quote.total() == quote.base_total() + extra.micros);
    let member = until_member_settles(&mut rig, 3).await;
    assert_eq!(server.chat_requests(grok), 3);
    assert_eq!(server.chat_requests(FB1), 3);
    assert_eq!(server.chat_requests(FB2), 1);
    let fallbacks: Vec<&String> = member
        .iter()
        .filter_map(|e| match e {
            MemberEv::Fallback(m) => Some(m),
            _ => None,
        })
        .collect();
    assert_eq!(fallbacks, ["minimax-m4", "muse-ember"]);
    let labels: Vec<&str> = member
        .iter()
        .filter_map(|e| match e {
            MemberEv::Prompt { label, .. } => Some(label.as_str()),
            _ => None,
        })
        .collect();
    assert!(
        labels.contains(&"Fallback 1 of 2: minimax/minimax-m4, attempt 1 of 3"),
        "{labels:?}"
    );
    assert!(
        labels.contains(&"Fallback 2 of 2: meta/muse-ember, attempt 1 of 3"),
        "{labels:?}"
    );
    assert!(
        notes(&member)
            .iter()
            .any(|n| n.contains("switching to fallback 1 of 2: minimax/minimax-m4"))
    );
    assert!(matches!(member.last(), Some(MemberEv::Done { .. })));
    let dir = rig
        .cwd
        .path()
        .join("squad-prds/a-tiny-habit-tracker-for-night-owls");
    let name = "a-tiny-habit-tracker-for-night-owls-grok-via-muse-ember.prd.md";
    assert!(dir.join(name).exists(), "saved as {name}");
    assert!(
        !dir.join("a-tiny-habit-tracker-for-night-owls-grok.prd.md")
            .exists()
    );
}

#[tokio::test]
async fn a_member_fails_only_after_every_attempt_of_every_fallback() {
    let server = OfflineServer::start(&ids_fb()).await;
    let grok = "~x-ai/grok-latest";
    server.behave(grok, Reply::Http(429, rate_limit()), 0, None);
    server.behave(FB1, Reply::Status(500), 0, None);
    server.behave(FB2, Reply::Status(500), 0, None);
    let mut rig = new_rig(config(&server, &[("SQUAD_FALLBACK_MODELS", FALLBACKS)]));
    rig.quote().await;
    let member = until_member_settles(&mut rig, 3).await;
    let MemberEv::Failed { reason, cost } = member.last().unwrap() else {
        panic!("{:?}", member.last())
    };
    assert!(reason.contains("9 attempts failed"), "{reason}");
    assert!(
        reason.contains("HTTP 429") && reason.contains("HTTP 5xx"),
        "{reason}"
    );
    for model in [grok, FB1, FB2] {
        assert_eq!(server.chat_requests(model), 3, "{model}");
        assert_eq!(
            reason.matches(&format!("{model} attempt")).count(),
            3,
            "{reason}"
        );
    }
    assert_eq!(cost.micros, 0, "refusals are free");
    assert!(!cost.unknown);
}

#[tokio::test]
async fn retrying_stops_when_the_daily_cap_would_be_passed() {
    // First find what the up-front hold is, then allow exactly that and nothing more.
    let server = OfflineServer::start(&ids()).await;
    let mut probe = new_rig(config(&server, &[]));
    let Ev::Quote { quote, .. } = probe.quote().await else {
        panic!()
    };
    let base = quote.base_total();
    let server = OfflineServer::start(&ids()).await;
    let grok = "~x-ai/grok-latest";
    for (_, model) in MODELS {
        server.behave(model, Reply::Cut("partial".into()), 0, None);
    }
    let mut cfg = config(&server, &[]);
    cfg.daily_max_usd = base as f64 / 1e6;
    let mut rig = new_rig(cfg);
    rig.quote().await;
    // Holds freed by one member that gives up let another try again, so the count is a race;
    // what must hold is that some member was stopped by the cap, and not every try happened.
    let done = rig.run_members(6).await;
    let stopped: Vec<&String> = done
        .values()
        .filter_map(|e| match e {
            MemberEv::Failed { reason, .. } if reason.contains("Retrying stopped") => Some(reason),
            _ => None,
        })
        .collect();
    assert!(!stopped.is_empty(), "{done:?}");
    assert!(
        stopped.iter().all(|r| r.contains("daily cap")),
        "{stopped:?}"
    );
    assert!(
        server.chat_bodies().len() < 18,
        "not every member got all three tries"
    );
    let _ = grok;
}

#[tokio::test]
async fn the_leader_is_tried_three_times_on_the_same_model_and_never_falls_back() {
    let server = OfflineServer::start(&ids_fb()).await;
    for (_, model) in MODELS {
        server.behave(model, Reply::Text(full_prd("plan", 130)), 0, Some(0.01));
    }
    server.behave(
        LEADER,
        Reply::FailThen(
            Box::new(Reply::Status(500)),
            2,
            Box::new(Reply::Text(full_prd("Ultimate", 130))),
        ),
        0,
        Some(0.05),
    );
    let mut rig = new_rig(config(&server, &[("SQUAD_FALLBACK_MODELS", FALLBACKS)]));
    rig.quote().await;
    rig.run_members(6).await;
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    let quote = loop {
        if let Ev::Quote {
            quote,
            kind: Kind::Combine,
            ..
        } = rig.next().await
        {
            break quote;
        }
    };
    assert!(quote.extra.unwrap().label.contains("Squad Leader"));
    rig.cmd.send(Cmd::Approve).unwrap();
    let mut retries = 0;
    loop {
        match rig.next().await {
            Ev::Combine(CombineEv::Retrying(note)) => {
                assert!(note.contains("OpenRouter returned HTTP 500"), "{note}");
                retries += 1;
            }
            Ev::Combine(CombineEv::Done { .. }) => break,
            Ev::Combine(CombineEv::Failed { reason, .. }) => panic!("{reason}"),
            _ => {}
        }
    }
    assert_eq!(retries, 2);
    assert_eq!(server.chat_requests(LEADER), 3);
    // A leader that never answers fails after three tries, with no fallback model called.
    let server = OfflineServer::start(&ids_fb()).await;
    server.behave(LEADER, Reply::Status(500), 0, None);
    let mut rig = new_rig(config(&server, &[("SQUAD_FALLBACK_MODELS", FALLBACKS)]));
    rig.quote().await;
    rig.run_members(6).await;
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    loop {
        if let Ev::Quote {
            kind: Kind::Combine,
            ..
        } = rig.next().await
        {
            break;
        }
    }
    rig.cmd.send(Cmd::Approve).unwrap();
    loop {
        if let Ev::Combine(CombineEv::Failed { reason, .. }) = rig.next().await {
            assert!(reason.contains("3 attempts failed"), "{reason}");
            break;
        }
    }
    assert_eq!(server.chat_requests(LEADER), 3);
    assert_eq!(server.chat_requests(FB1) + server.chat_requests(FB2), 0);
}

// ---- step 2: Blow it up ----

use squad::{
    engine::{Restore, RuleEv},
    files::OutputDir,
};

const SLUG: &str = "a-tiny-habit-tracker-for-night-owls";

fn defects_of(nick: &str) -> String {
    format!(
        "### D1. First problem from {nick}\n- Type: CLARIFY\n- Section: 5\n- Quote: \"Ultimate v1 section 5 body\"\n- Problem: vague\n- Fix: make it testable\n\n### D2. Second problem from {nick}\n- Type: EXPAND\n- Section: 9\n- Quote: \"**Ultimate v1**   section 9 body\"\n- Problem: no metric\n- Fix: add a metric\n\n### D3. Invented problem from {nick}\n- Type: WRONG\n- Section: 4\n- Quote: \"this sentence is nowhere in the PRD\"\n- Problem: bogus\n- Fix: none\n"
    )
}

/// Two changed sections, as the leader writes them under `# Changed sections`.
fn patch(words: usize) -> String {
    [3, 8]
        .iter()
        .map(|n| {
            format!(
                "## {n}. {}\n\nPatched section {n} body. {}\n\n",
                support::NAMES[n - 1],
                "fresh ".repeat(words)
            )
        })
        .collect()
}

/// What the leader answers when it rules on every ID and writes `changed`.
fn ruling(ids: &[String], changed: &str) -> String {
    let rows: String = ids
        .iter()
        .map(|id| format!("| {id} | ACCEPT | real and material |\n"))
        .collect();
    format!(
        "# Rulings\n| ID | Verdict | Reason |\n|---|---|---|\n{rows}\n# Changed sections\n{changed}"
    )
}

fn all_ids() -> Vec<String> {
    "ABCDEF"
        .chars()
        .flat_map(|l| [format!("{l}-D1"), format!("{l}-D2")])
        .collect()
}

/// Hand the engine a finished step 1 folder (no model is called) and return v1.
fn restore(rig: &mut Rig, with_ultimate: bool) -> String {
    let v1 = full_prd("Ultimate v1", 1300);
    let dir = OutputDir::create(rig.cwd.path(), SLUG).unwrap();
    if with_ultimate {
        dir.save(&dir.ultimate_file(), &v1).unwrap();
    }
    let plans = MODELS.iter().map(|(n, _)| Some(full_prd(n, 260))).collect();
    rig.cmd
        .send(Cmd::Restore(Box::new(Restore {
            idea: IDEA.into(),
            dir,
            plans,
            ultimate: with_ultimate.then(|| v1.clone()),
        })))
        .unwrap();
    v1
}

impl Rig {
    async fn blow_quote(&mut self) -> Ev {
        self.cmd.send(Cmd::PrepareBlow).unwrap();
        loop {
            let ev = self.next().await;
            if matches!(
                ev,
                Ev::Quote {
                    kind: Kind::Blow,
                    ..
                } | Ev::Failed {
                    kind: Kind::Blow,
                    ..
                }
            ) {
                return ev;
            }
        }
    }
    /// Approve the round and keep every event until the leader is done or failed.
    async fn blow_round(&mut self) -> Vec<Ev> {
        self.cmd.send(Cmd::Approve).unwrap();
        let mut events = Vec::new();
        loop {
            let ev = self.next().await;
            let end = matches!(ev, Ev::Rule(RuleEv::Done { .. } | RuleEv::Failed { .. }));
            events.push(ev);
            if end {
                return events;
            }
        }
    }
}

fn rule_end(events: &[Ev]) -> &RuleEv {
    match events.last() {
        Some(Ev::Rule(ev)) => ev,
        other => panic!("{other:?}"),
    }
}

fn blow_server_all_answer(server: &OfflineServer, leader_reply: String) {
    for (nick, model) in MODELS {
        server.behave(model, Reply::Text(defects_of(nick)), 300, Some(0.01));
    }
    server.behave(LEADER, Reply::Text(leader_reply), 0, Some(0.05));
}

#[tokio::test]
async fn blow_it_up_is_locked_until_the_ultimate_prd_exists_and_sends_nothing() {
    let server = OfflineServer::start(&ids()).await;
    let mut rig = new_rig(config(&server, &[]));
    restore(&mut rig, false);
    let Ev::Failed { kind, message } = rig.blow_quote().await else {
        panic!("a locked round has no price")
    };
    assert_eq!(kind, Kind::Blow);
    assert!(message.contains("Ultimate PRD"), "{message}");
    // Nothing was run before any Restore at all, either.
    let mut bare = new_rig(config(&server, &[]));
    assert!(matches!(bare.blow_quote().await, Ev::Failed { .. }));
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn the_round_is_priced_first_and_declining_sends_nothing() {
    let server = OfflineServer::start(&ids()).await;
    let mut rig = new_rig(config(&server, &[]));
    restore(&mut rig, true);
    let Ev::Quote { quote, skipped, .. } = rig.blow_quote().await else {
        panic!()
    };
    assert!(skipped.is_empty());
    assert_eq!(quote.lines.len(), 7, "six attacks and the leader");
    assert!(quote.lines[0].label.ends_with("attack"));
    assert_eq!(quote.lines[6].model, LEADER);
    assert!(quote.total() > quote.lines.iter().map(|l| l.micros).sum::<u64>() - 1);
    rig.cmd.send(Cmd::Decline).unwrap();
    rig.cmd.send(Cmd::Approve).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(server.chat_bodies().is_empty(), "Esc sends nothing");
}

#[tokio::test]
async fn every_member_attacks_at_once_with_the_exact_prompt_and_it_streams() {
    let server = OfflineServer::start(&ids()).await;
    blow_server_all_answer(&server, ruling(&all_ids(), &patch(100)));
    let mut rig = new_rig(config(&server, &[]));
    let v1 = restore(&mut rig, true);
    rig.blow_quote().await;
    let events = rig.blow_round().await;
    let bodies = server.chat_bodies();
    let attacks: Vec<_> = bodies.iter().filter(|b| b["model"] != LEADER).collect();
    assert_eq!(attacks.len(), 6);
    assert_eq!(
        server.peak_concurrency(),
        6,
        "all six attack at the same time"
    );
    for body in &attacks {
        assert_eq!(body["max_tokens"], 64000);
        assert_eq!(body["reasoning"]["effort"], "low");
        assert_eq!(body["messages"][0]["content"], prompts::reviewer_system());
        assert!(
            body["messages"][0]["content"]
                .as_str()
                .unwrap()
                .starts_with("You are an adversarial technical reviewer.")
        );
        let user = body["messages"][1]["content"].as_str().unwrap();
        assert_eq!(user, prompts::attack_user_message(IDEA, &v1));
        assert!(user.starts_with(&format!(
            "USER IDEA:\n{IDEA}\n\nBelow is a PRD written for this idea. Review it"
        )));
        assert!(user.contains("List at most 10, most serious first. Only real problems: fewer is fine. No praise, no summary, no questions."));
        assert!(user.contains("### D{n}. {short title}\n- Type: WRONG | EXPAND | CLARIFY\n- Section: {section number}\n- Quote: \"{exact text copied from the PRD}\"\n- Problem: {what is wrong, missing or ambiguous}\n- Fix: {the exact change to make}\n\n"));
        assert!(user.contains("\n\n=== PRD ===\n"));
        assert!(user.ends_with(v1.trim_end()));
    }
    // Streamed and visible: every member shows its prompt, then its text.
    for index in 0..6 {
        let seen: Vec<&MemberEv> = events
            .iter()
            .filter_map(|e| match e {
                Ev::Attack(i, ev) if *i == index => Some(ev),
                _ => None,
            })
            .collect();
        assert!(matches!(seen[0], MemberEv::Running));
        assert!(
            matches!(seen[1], MemberEv::Prompt { label, .. } if label == "Attack on the Ultimate PRD")
        );
        assert!(seen.iter().any(|e| matches!(e, MemberEv::Text(_))));
        assert!(matches!(seen.last(), Some(MemberEv::Done { .. })));
    }
    let rule: Vec<&RuleEv> = events
        .iter()
        .filter_map(|e| match e {
            Ev::Rule(ev) => Some(ev),
            _ => None,
        })
        .collect();
    assert!(matches!(rule[0], RuleEv::Running));
    assert!(matches!(rule[1], RuleEv::Prompt { model, .. } if model == LEADER));
    assert!(rule.iter().any(|e| matches!(e, RuleEv::Text(_))));
}

#[tokio::test]
async fn the_leader_gets_anonymised_reviewers_in_random_order_with_every_defect() {
    let mut orders = std::collections::BTreeSet::new();
    for _ in 0..6 {
        let server = OfflineServer::start(&ids()).await;
        blow_server_all_answer(&server, ruling(&all_ids(), &patch(100)));
        let mut rig = new_rig(config(&server, &[]));
        let v1 = restore(&mut rig, true);
        rig.blow_quote().await;
        rig.blow_round().await;
        let bodies = server.chat_bodies();
        let leader = bodies.iter().find(|b| b["model"] == LEADER).unwrap();
        assert_eq!(
            leader["reasoning"]["effort"], "low",
            "the leader rules at low effort"
        );
        assert_eq!(leader["messages"][0]["content"], prompts::system_message());
        let user = leader["messages"][1]["content"].as_str().unwrap();
        assert!(user.starts_with(&format!(
            "USER IDEA:\n{IDEA}\n\nBelow is a PRD, followed by the findings that independent reviewers made about it. Reviewers are labelled A to F in random order; a finding's ID is its reviewer letter and number, for example B-D3."
        )));
        assert!(user.contains("Output exactly two parts and nothing else:\n# Rulings\n| ID | Verdict | Reason |\n...\n# Changed sections\n## {N}. {section name}\n{the complete new text of that section}\n\n"));
        assert!(user.contains("\n\n=== PRD ===\n"));
        assert!(
            !user.contains("bogus") && !user.contains("Invented problem"),
            "dropped findings never reach the leader"
        );
        assert!(user.contains(&format!(
            "=== PRD ===\n{}\n\n=== DEFECTS ===\n--- Reviewer A ---\n",
            v1.trim_end()
        )));
        let mut order = Vec::new();
        for letter in "ABCDEF".chars() {
            assert_eq!(
                user.matches(&format!("--- Reviewer {letter} ---")).count(),
                1
            );
        }
        for (nick, model) in MODELS {
            assert!(!user.contains(model), "model id leaked: {model}");
            // Both of this member's defects arrive, once each.
            assert_eq!(
                user.matches(&format!("First problem from {nick}")).count(),
                1
            );
            assert_eq!(
                user.matches(&format!("Second problem from {nick}")).count(),
                1
            );
            order.push((
                user.find(&format!("First problem from {nick}")).unwrap(),
                nick,
            ));
        }
        order.sort();
        orders.insert(order.iter().map(|(_, n)| *n).collect::<Vec<_>>().join(","));
    }
    assert!(orders.len() > 1, "the reviewer order is random: {orders:?}");
}

#[tokio::test]
async fn a_good_round_saves_v2_and_the_findings_and_never_touches_v1() {
    let server = OfflineServer::start(&ids()).await;
    blow_server_all_answer(&server, ruling(&all_ids(), &patch(100)));
    let mut rig = new_rig(config(&server, &[]));
    let v1 = restore(&mut rig, true);
    rig.blow_quote().await;
    let events = rig.blow_round().await;
    let RuleEv::Done {
        v2: saved,
        kept_v1,
        warning,
        cost,
        findings,
        rulings,
    } = rule_end(&events)
    else {
        panic!("{:?}", rule_end(&events))
    };
    assert!(
        kept_v1.is_none() && warning.is_none(),
        "{kept_v1:?} {warning:?}"
    );
    assert!(cost.micros > 0);
    assert!(rulings.contains("| A-D1 | ACCEPT |"));
    let dir = rig.cwd.path().join("squad-prds").join(SLUG);
    let (text, path) = saved.as_ref().unwrap();
    assert_eq!(path, &dir.join(format!("{SLUG}-ultimate-v2.prd.md")));
    assert_eq!(
        std::fs::read_to_string(path).unwrap().trim_end(),
        text.trim_end()
    );
    // v2 is v1 with sections 3 and 8 patched, and every other byte unchanged.
    assert_eq!(text, &prompts::splice_sections(&v1, &patch(100)).text);
    assert!(text.contains("Patched section 3 body.") && text.contains("Patched section 8 body."));
    assert!(
        !text.contains("Ultimate v1 section 3 body")
            && !text.contains("Ultimate v1 section 8 body")
    );
    let head = &v1[..v1.find("## 3.").unwrap()];
    assert!(text.starts_with(head));
    let between = &v1[v1.find("## 4.").unwrap()..v1.find("## 8.").unwrap()];
    assert!(text.contains(between));
    let after = &v1[v1.find("## 9.").unwrap()..];
    assert!(text.ends_with(after));
    // v1 is exactly as it was.
    let v1_now = std::fs::read_to_string(dir.join(format!("{SLUG}-ultimate.prd.md"))).unwrap();
    assert_eq!(v1_now.trim(), v1.trim());
    // The findings: every member's defects, then the rulings table.
    let file = std::fs::read_to_string(dir.join(format!("{SLUG}-blow-it-up.md"))).unwrap();
    assert_eq!(file.trim(), findings.text.trim());
    assert_eq!(
        findings.path.as_ref().unwrap(),
        &dir.join(format!("{SLUG}-blow-it-up.md"))
    );
    for (nick, model) in MODELS {
        assert!(
            file.contains(&format!("({nick}, {model})")),
            "{nick} named in the findings"
        );
        assert!(file.contains(&format!("First problem from {nick}")));
    }
    assert!(file.find("### Reviewer A").unwrap() < file.find("## The leader's rulings").unwrap());
    assert!(file.contains("| F-D2 | ACCEPT |"));
    assert!(file.contains("Ultimate v2 saved as"));
    assert!(file.contains("## Dropped: quote not found in the PRD"));
    assert_eq!(
        file.matches("quote not found in the PRD: \"this sentence is nowhere in the PRD\"")
            .count(),
        6
    );
    assert!(file.contains("## Sections replaced in v1"));
    assert!(file.contains("- Section 3 replaced:") && file.contains("- Section 8 replaced:"));
}

#[tokio::test]
async fn a_failed_member_never_blocks_the_round_and_is_left_out_of_the_letters() {
    let server = OfflineServer::start(&ids()).await;
    let ids5: Vec<String> = "ABCDE"
        .chars()
        .flat_map(|l| [format!("{l}-D1"), format!("{l}-D2")])
        .collect();
    blow_server_all_answer(&server, ruling(&ids5, &patch(100)));
    server.behave("~x-ai/grok-latest", Reply::Status(500), 0, None);
    let mut rig = new_rig(config(&server, &[]));
    restore(&mut rig, true);
    rig.blow_quote().await;
    let events = rig.blow_round().await;
    assert!(matches!(
        rule_end(&events),
        RuleEv::Done { v2: Some(_), .. }
    ));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Ev::Attack(3, MemberEv::Failed { .. })))
    );
    let bodies = server.chat_bodies();
    let leader = bodies.iter().find(|b| b["model"] == LEADER).unwrap();
    let user = leader["messages"][1]["content"].as_str().unwrap();
    assert!(user.contains("labelled A to E in random order"));
    assert!(!user.contains("Reviewer F"));
    let file = std::fs::read_to_string(
        rig.cwd
            .path()
            .join("squad-prds")
            .join(SLUG)
            .join(format!("{SLUG}-blow-it-up.md")),
    )
    .unwrap();
    assert!(file.contains("### grok: did not answer"), "{file}");
}

#[tokio::test]
async fn fewer_than_two_answers_never_reach_the_leader() {
    let server = OfflineServer::start(&ids()).await;
    for (_, model) in MODELS {
        server.behave(model, Reply::Status(500), 0, None);
    }
    server.behave(
        "~google/gemini-neon-latest",
        Reply::Text(defects_of("gemini")),
        0,
        Some(0.01),
    );
    let mut rig = new_rig(config(&server, &[]));
    restore(&mut rig, true);
    rig.blow_quote().await;
    let events = rig.blow_round().await;
    let RuleEv::Failed {
        reason, findings, ..
    } = rule_end(&events)
    else {
        panic!()
    };
    assert!(reason.contains("at least 2"), "{reason}");
    assert!(findings.is_some());
    assert_eq!(server.chat_requests(LEADER), 0);
    // The leader's held worst case came back.
    assert!(rig.ledger.lock().unwrap().spent() < 100_000);
}

#[tokio::test]
async fn malformed_leader_output_keeps_v1_and_says_why() {
    for (answer, why) in [
        (
            "Sure! Here is the new PRD with everything fixed.".to_owned(),
            "no '# Rulings'",
        ),
        (
            "# Rulings\n| ID | Verdict | Reason |\n| A-D1 | ACCEPT | ok |\n".to_owned(),
            "no '# Changed sections'",
        ),
        ("# Rulings\n\n# Changed sections\n".to_owned(), "empty"),
    ] {
        let server = OfflineServer::start(&ids()).await;
        blow_server_all_answer(&server, answer.clone());
        let mut rig = new_rig(config(&server, &[]));
        restore(&mut rig, true);
        rig.blow_quote().await;
        let events = rig.blow_round().await;
        let RuleEv::Done {
            v2,
            kept_v1,
            findings,
            ..
        } = rule_end(&events)
        else {
            panic!("{:?}", rule_end(&events))
        };
        assert!(v2.is_none());
        assert!(kept_v1.as_deref().unwrap().contains(why), "{kept_v1:?}");
        let dir = rig.cwd.path().join("squad-prds").join(SLUG);
        assert!(!dir.join(format!("{SLUG}-ultimate-v2.prd.md")).exists());
        assert!(findings.text.contains("Ultimate v1 stays the Ultimate PRD"));
        assert!(
            findings
                .text
                .contains("could not be read as rulings plus changed sections")
                || answer.starts_with("# Rulings")
        );
    }
}

#[tokio::test]
async fn the_guard_keeps_v1_when_nothing_applies_or_under_eighty_percent() {
    // A section number v1 does not have: nothing to splice.
    let server = OfflineServer::start(&ids()).await;
    blow_server_all_answer(&server, ruling(&all_ids(), "## 17. Extra\n\njunk\n"));
    let mut rig = new_rig(config(&server, &[]));
    let v1 = restore(&mut rig, true);
    rig.blow_quote().await;
    let events = rig.blow_round().await;
    let RuleEv::Done {
        v2,
        kept_v1,
        findings,
        ..
    } = rule_end(&events)
    else {
        panic!()
    };
    assert!(v2.is_none());
    assert!(
        kept_v1.as_deref().unwrap().contains("No changed section"),
        "{kept_v1:?}"
    );
    assert!(findings.text.contains("Section 17 is not a section of v1"));
    // All 13 sections but far fewer words.
    let server = OfflineServer::start(&ids()).await;
    blow_server_all_answer(
        &server,
        ruling(
            &all_ids(),
            &(1..=13)
                .map(|n| format!("## {n}. {}\n\ntiny\n\n", NAMES[n - 1]))
                .collect::<String>(),
        ),
    );
    let mut rig = new_rig(config(&server, &[]));
    restore(&mut rig, true);
    rig.blow_quote().await;
    let events = rig.blow_round().await;
    let RuleEv::Done { v2, kept_v1, .. } = rule_end(&events) else {
        panic!()
    };
    assert!(v2.is_none());
    assert!(
        kept_v1
            .as_deref()
            .unwrap()
            .contains("at least 80% is required"),
        "{kept_v1:?}"
    );
    let dir = rig.cwd.path().join("squad-prds").join(SLUG);
    let v1_now = std::fs::read_to_string(dir.join(format!("{SLUG}-ultimate.prd.md"))).unwrap();
    assert_eq!(v1_now.trim(), v1.trim(), "v1 is never overwritten");
    assert!(
        dir.join(format!("{SLUG}-blow-it-up.md")).exists(),
        "the findings are still saved"
    );
}

#[tokio::test]
async fn rulings_that_skip_a_defect_id_are_flagged() {
    let server = OfflineServer::start(&ids()).await;
    let mut ids = all_ids();
    ids.retain(|i| i != "C-D2");
    blow_server_all_answer(&server, ruling(&ids, &patch(100)));
    let mut rig = new_rig(config(&server, &[]));
    restore(&mut rig, true);
    rig.blow_quote().await;
    let events = rig.blow_round().await;
    let RuleEv::Done { warning, v2, .. } = rule_end(&events) else {
        panic!()
    };
    assert!(v2.is_some(), "a missing ruling is a warning, not a lost v2");
    assert!(warning.as_deref().unwrap().contains("C-D2"), "{warning:?}");
}

#[tokio::test]
async fn the_daily_cap_refuses_the_round_before_any_request() {
    let server = OfflineServer::start(&ids()).await;
    let mut rig = new_rig(config(&server, &[("SQUAD_DAILY_MAX_USD", "0.5")]));
    restore(&mut rig, true);
    rig.blow_quote().await;
    rig.cmd.send(Cmd::Approve).unwrap();
    loop {
        if let Ev::Failed { kind, message } = rig.next().await {
            assert_eq!(kind, Kind::Blow);
            assert!(message.contains("daily cap"), "{message}");
            break;
        }
    }
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn the_leader_ruling_is_tried_three_times_without_a_fallback() {
    let server = OfflineServer::start(&ids_fb()).await;
    blow_server_all_answer(&server, String::new());
    server.behave(LEADER, Reply::Status(500), 0, None);
    let mut rig = new_rig(config(&server, &[("SQUAD_FALLBACK_MODELS", FALLBACKS)]));
    restore(&mut rig, true);
    rig.blow_quote().await;
    let events = rig.blow_round().await;
    let RuleEv::Failed {
        reason, findings, ..
    } = rule_end(&events)
    else {
        panic!()
    };
    assert!(reason.contains("3 attempts failed"), "{reason}");
    assert_eq!(server.chat_requests(LEADER), 3);
    assert_eq!(server.chat_requests(FB1) + server.chat_requests(FB2), 0);
    assert!(
        findings
            .as_ref()
            .unwrap()
            .text
            .contains("Findings that quote the PRD, by reviewer")
    );
}

#[tokio::test]
async fn a_fallback_repeating_the_writers_own_model_is_skipped_and_the_winner_is_named() {
    let server = OfflineServer::start(&ids_fb()).await;
    let grok = "~x-ai/grok-latest";
    server.behave(grok, Reply::Status(500), 0, None);
    server.behave(
        FB1,
        Reply::Text(full_prd("grok-via-fb", 260)),
        0,
        Some(0.01),
    );
    let list = format!("{grok},{FB1}");
    let mut rig = new_rig(config(&server, &[("SQUAD_FALLBACK_MODELS", list.as_str())]));
    rig.quote().await;
    let member = until_member_settles(&mut rig, 3).await;
    assert!(matches!(member.last(), Some(MemberEv::Done { .. })));
    assert_eq!(
        server.chat_requests(grok),
        3,
        "the repeat is not tried again"
    );
    let dir = rig
        .cwd
        .path()
        .join("squad-prds/a-tiny-habit-tracker-for-night-owls");
    let name = "a-tiny-habit-tracker-for-night-owls-grok-via-minimax-m4.prd.md";
    assert!(dir.join(name).exists(), "saved as {name}");
}

#[tokio::test]
async fn blow_it_up_attacks_with_the_fallback_model_that_actually_wrote_the_prd() {
    let server = OfflineServer::start(&ids_fb()).await;
    let grok = "~x-ai/grok-latest";
    for (nick, model) in MODELS {
        server.behave(model, Reply::Text(full_prd(nick, 130)), 0, Some(0.01));
    }
    // grok never answers; its PRD comes from the first fallback.
    server.behave(grok, Reply::Status(500), 0, None);
    server.behave(
        FB1,
        Reply::Text(full_prd("grok-via-fb", 130)),
        0,
        Some(0.01),
    );
    server.behave(
        LEADER,
        Reply::Text(full_prd("Ultimate", 130)),
        0,
        Some(0.05),
    );
    let mut rig = new_rig(config(&server, &[("SQUAD_FALLBACK_MODELS", FALLBACKS)]));
    rig.quote().await;
    rig.run_members(6).await;
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    loop {
        if let Ev::Quote {
            kind: Kind::Combine,
            ..
        } = rig.next().await
        {
            break;
        }
    }
    rig.cmd.send(Cmd::Approve).unwrap();
    loop {
        if let Ev::Combine(CombineEv::Done { .. }) = rig.next().await {
            break;
        }
    }
    let Ev::Quote { quote, .. } = rig.blow_quote().await else {
        panic!("a blow quote")
    };
    let line = quote
        .lines
        .iter()
        .find(|l| l.label.starts_with("grok"))
        .expect("grok attack is priced");
    assert_eq!(line.model, FB1, "priced with the model that worked");
    assert!(
        !quote.lines.iter().any(|l| l.model == grok),
        "the dead original is not quoted"
    );
}

#[tokio::test]
async fn the_blow_it_up_extra_has_no_format_repair_chain() {
    let server = OfflineServer::start(&ids()).await;
    for (nick, model) in MODELS {
        server.behave(model, Reply::Text(full_prd(nick, 130)), 0, Some(0.01));
    }
    server.behave(
        LEADER,
        Reply::Text(full_prd("Ultimate", 130)),
        0,
        Some(0.05),
    );
    let mut rig = new_rig(config(&server, &[("SQUAD_FALLBACK_MODELS", "")]));
    rig.quote().await;
    rig.run_members(6).await;
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    loop {
        if let Ev::Quote {
            kind: Kind::Combine,
            ..
        } = rig.next().await
        {
            break;
        }
    }
    rig.cmd.send(Cmd::Approve).unwrap();
    loop {
        if let Ev::Combine(CombineEv::Done { .. }) = rig.next().await {
            break;
        }
    }
    let Ev::Quote { quote, .. } = rig.blow_quote().await else {
        panic!("a blow quote")
    };
    let leader = quote
        .lines
        .iter()
        .find(|l| l.label.starts_with("Squad Leader ruling"))
        .expect("the ruling line")
        .micros;
    let attackers: u64 = quote
        .lines
        .iter()
        .filter(|l| !l.label.starts_with("Squad Leader ruling"))
        .map(|l| l.micros)
        .sum();
    let extra = quote.extra.expect("retries are quoted").micros;
    // Two more tries of every attacker and of the ruling; attacks never repair their format.
    assert_eq!(extra, attackers * 2 + leader * 2);
}

#[tokio::test]
async fn skipping_a_running_writer_cancels_it_and_counts_only_what_it_spent() {
    let server = OfflineServer::start(&ids()).await;
    let deepseek = "~deepseek/deepseek-flash-latest";
    // Too slow to ever finish inside the test: only the skip can end it.
    server.behave(
        deepseek,
        Reply::Text(full_prd("deepseek", 260)),
        60_000,
        Some(0.01),
    );
    let mut rig = new_rig(config(&server, &[]));
    rig.quote().await;
    rig.cmd.send(Cmd::Approve).unwrap();
    // Wait until that writer is really running, then skip it.
    loop {
        if let Ev::Member(4, MemberEv::Running) = rig.next().await {
            break;
        }
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    rig.cmd.send(Cmd::SkipMember(4)).unwrap();
    let mut settled: BTreeMap<usize, MemberEv> = BTreeMap::new();
    while settled.len() < 6 {
        if let Ev::Member(i, ev @ (MemberEv::Done { .. } | MemberEv::Failed { .. })) =
            rig.next().await
        {
            settled.insert(i, ev);
        }
    }
    let MemberEv::Failed { reason, cost } = &settled[&4] else {
        panic!("the skipped writer is not done: {:?}", settled[&4])
    };
    assert_eq!(reason, "Skipped by you.");
    // The request was already out, so its worst case still counts (it may have been billed).
    assert!(
        cost.micros > 0 && cost.unknown,
        "a dispatched skip still counts"
    );
    assert_eq!(
        settled
            .values()
            .filter(|e| matches!(e, MemberEv::Done { .. }))
            .count(),
        5,
        "the others carry on"
    );
    let counted: u64 = settled
        .values()
        .map(|e| match e {
            MemberEv::Done { cost, .. } | MemberEv::Failed { cost, .. } => cost.micros,
            _ => 0,
        })
        .sum();
    let held = rig.ledger.lock().unwrap().spent();
    assert_eq!(
        held, counted,
        "no hold is left behind by the skipped writer"
    );
}

#[tokio::test]
async fn the_blow_worst_case_covers_every_attack_retry_and_the_leaders_retries() {
    let server = OfflineServer::start(&ids()).await;
    let mut rig = new_rig(config(&server, &[]));
    restore(&mut rig, true);
    let Ev::Quote { quote, .. } = rig.blow_quote().await else {
        panic!()
    };
    let attacks: u64 = quote.lines[..6].iter().map(|l| l.micros).sum();
    let leader = quote.lines[6].micros;
    // The most the engine can hold: three tries of each attack and three of the leader.
    let most_held = attacks * 3 + leader * 3;
    assert!(
        quote.total() >= most_held,
        "worst case {} is below what retries can hold {most_held}",
        quote.total()
    );
    let extra = quote.extra.expect("retries are priced");
    assert!(extra.micros >= attacks * 2 + leader * 2, "{extra:?}");
}

#[tokio::test]
async fn the_dispatch_flag_is_set_only_once_the_request_is_polled() {
    use squad::openrouter::{ChatRequest, Sent, http_client, stream_chat_flagged};
    use std::sync::atomic::{AtomicBool, Ordering};
    // A server that accepts connections and never answers.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let mut held = Vec::new();
        while let Ok((socket, _)) = listener.accept().await {
            held.push(socket);
        }
    });
    let server = OfflineServer::start(&ids()).await;
    let mut cfg = config(&server, &[]);
    cfg.base_url = format!("http://{addr}/");
    let http = http_client().unwrap();
    let request = ChatRequest {
        model: "openai/gpt-6.1".into(),
        system: None,
        user: "hi".into(),
        prefix: None,
        max_tokens: 1024,
        reasoning: None,
        max_price: None,
        image_price: 0.0,
        images: None,
    };
    let flag = AtomicBool::new(false);
    // A skip that wins before the call is first polled: nothing was sent, so nothing is billed.
    {
        let call = stream_chat_flagged(
            &http,
            &cfg,
            &request,
            Duration::from_secs(5),
            Some(&flag),
            |_| {},
        );
        tokio::select! {
            biased;
            () = std::future::ready(()) => {}
            _ = call => panic!("the call must not run"),
        }
    }
    assert!(
        !flag.load(Ordering::SeqCst),
        "an unstarted skip costs nothing"
    );
    // A call that went out and waits for headers may be billed: the flag is set.
    let result = stream_chat_flagged(
        &http,
        &cfg,
        &request,
        Duration::from_millis(300),
        Some(&flag),
        |_| {},
    )
    .await;
    assert!(flag.load(Ordering::SeqCst));
    assert!(matches!(result, Err(e) if e.sent == Sent::Unknown));
}

#[tokio::test]
async fn a_corrupt_spend_file_shows_the_storage_message_not_a_nonsense_cap() {
    let server = OfflineServer::start(&ids()).await;
    let data = tempfile::tempdir().unwrap();
    let (cwd, path) = temp_cwd();
    let ledger: SharedLedger = Arc::new(Mutex::new(Ledger::open(data.path())));
    let (cmd, mut ev) = engine::spawn_tuned(
        config(&server, &[]),
        path,
        ledger,
        engine::Tuning {
            retry_wait: Duration::from_millis(10),
        },
    )
    .unwrap();
    cmd.send(Cmd::Submit(IDEA.into())).unwrap();
    loop {
        let e = tokio::time::timeout(Duration::from_secs(20), ev.recv())
            .await
            .unwrap()
            .unwrap();
        if matches!(e, Ev::Quote { .. }) {
            break;
        }
    }
    std::fs::write(data.path().join("spend.json"), "not json").unwrap();
    cmd.send(Cmd::Approve).unwrap();
    let message = loop {
        let e = tokio::time::timeout(Duration::from_secs(20), ev.recv())
            .await
            .unwrap()
            .unwrap();
        if let Ev::Failed { message, .. } = e {
            break message;
        }
    };
    assert!(
        message.contains("cannot save its daily spending record"),
        "{message}"
    );
    assert!(!message.contains("already counted"), "{message}");
    assert!(server.chat_bodies().is_empty());
    drop(cwd);
}

#[tokio::test]
async fn the_estimate_bounds_the_real_combine_quote_for_full_length_prds() {
    let server = OfflineServer::start(&ids()).await;
    // 256,000 characters is a 64,000-token PRD at four characters per token.
    let big = full_prd("Big", 245_000 / 5);
    for (_, model) in MODELS {
        server.behave(model, Reply::Text(big.clone()), 0, Some(0.01));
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
    rig.cmd
        .send(Cmd::Estimate {
            blow: false,
            swap: false,
        })
        .unwrap();
    let estimate = loop {
        match rig.next().await {
            Ev::Estimate { combine, .. } => break combine,
            Ev::Failed { message, .. } => panic!("{message}"),
            _ => {}
        }
    };
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    let real = loop {
        if let Ev::Quote {
            kind: Kind::Combine,
            quote,
            ..
        } = rig.next().await
        {
            break quote.total();
        }
    };
    assert!(
        real <= estimate,
        "real worst case {real} passed the estimate {estimate}"
    );
}

/// Baseline captured on 051b66ba1 before CLI-seat engine changes.
#[tokio::test]
async fn no_seats_idea_golden() {
    let server = OfflineServer::start(&ids()).await;
    for (_, model) in MODELS {
        server.behave(model, Reply::Text(full_prd(model, 260)), 0, Some(0.01));
    }
    let mut rig = new_rig(config(&server, &[]));
    let quote = rig.quote().await;
    let Ev::Quote { quote, .. } = quote else {
        panic!("quote")
    };
    rig.run_members(6).await;
    let mut bodies = server.chat_bodies();
    bodies.sort_by_key(|b| b["model"].to_string());
    let actual = serde_json::to_string_pretty(
        &serde_json::json!({"quote": format!("{quote:?}"), "requests": bodies}),
    )
    .unwrap()
        + "\n";
    assert_eq!(actual, include_str!("fixtures/golden/idea.json"));
}

/// Captured by this harness against unmodified origin/main 051b66ba1.
#[tokio::test]
async fn no_seats_idea_notes_and_combine_golden() {
    let server = OfflineServer::start(&ids()).await;
    for (_, model) in MODELS {
        server.behave(model, Reply::Text(full_prd("Source", 130)), 0, Some(0.01));
    }
    server.behave(
        LEADER,
        Reply::Text(full_prd("Ultimate", 130)),
        0,
        Some(0.05),
    );
    let mut rig = new_rig(config(&server, &[]));
    rig.cmd.send(Cmd::Submit(IDEA.into())).unwrap();
    let mut notes = Vec::new();
    loop {
        match rig.next().await {
            Ev::Quote { .. } => break,
            Ev::QuoteNote(note) => notes.extend(note),
            _ => {}
        }
    }
    support::golden("idea-notes", serde_json::json!(notes));
    rig.run_members(6).await;
    rig.cmd.send(Cmd::PrepareCombine).unwrap();
    let quote = loop {
        if let Ev::Quote {
            kind: Kind::Combine,
            quote,
            ..
        } = rig.next().await
        {
            break quote;
        }
    };
    rig.cmd.send(Cmd::Approve).unwrap();
    loop {
        match rig.next().await {
            Ev::Combine(CombineEv::Done { .. }) => break,
            Ev::Combine(CombineEv::Failed { reason, .. }) => panic!("{reason}"),
            _ => {}
        }
    }
    let bodies = server.chat_bodies();
    let leader = bodies.iter().find(|b| b["model"] == LEADER).unwrap();
    support::golden(
        "combine",
        serde_json::json!({"quote": format!("{quote:?}"), "request": leader}),
    );
}
