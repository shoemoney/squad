//! Ask me first: the question call before the combine, against the offline OpenRouter.
mod support;
use squad::{
    ask::{self, Answer, Question},
    codepack::PackOptions,
    config::{self, Config},
    engine::{self, AskEv, Cmd, CodeJob, CombineEv, Ev, Kind, MemberEv, RuleEv},
    files::OutputDir,
    modes::Mode,
    money::{self, Ledger, Micros, Quote, SharedLedger},
    prompts,
};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use support::*;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

const IDEA: &str = "A tiny habit tracker for night owls";
const MEMBERS: [(&str, &str); 3] = [
    ("gemini", "~google/gemini-neon-latest"),
    ("opus", "~anthropic/claude-opus-latest"),
    ("gpt", "~openai/gpt-sol-latest"),
];
const LEADER: &str = "~anthropic/claude-fable-latest";
const FORMAT: &str = "~deepseek/deepseek-flash-latest";
/// Only the question call's prompt says this.
const MARK: &str = "Pick the 3 to 5 most important disagreements";
const CANCELLED: &str = "Cancelled before the combine. Only the question call was charged.";
const QUESTIONS: &str = r#"{"questions":[
{"question":"Who is it for?","options":[{"label":"Night owls","means":"Built for late hours.","plans":["plan-a.prd","plan-b.prd"]},{"label":"Everyone","means":"Broader, blander.","plans":["plan-c.prd"]}],"why_first":"It is the idea."},
{"question":"Where does it run?","options":[{"label":"Phone","means":"Always at hand."},{"label":"Web","means":"One build."}],"why_first":"Habits are mobile."},
{"question":"Is it paid?","options":[{"label":"Free","means":"No revenue."},{"label":"Paid","means":"Fewer users."}],"why_first":"Start simple."}]}"#;
/// What the writers cost in every test: three calls at one cent.
const WRITERS: Micros = 30_000;
const ASK_COST: Micros = 2_000;
const COMBINE_COST: Micros = 50_000;

fn config(server: &OfflineServer, extra: &[(&str, &str)]) -> Config {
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
    let file: Vec<(String, String)> = MEMBERS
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

fn ids() -> Vec<&'static str> {
    MEMBERS
        .iter()
        .map(|m| m.1)
        .chain([LEADER, FORMAT])
        .collect()
}

fn ultimate() -> String {
    full_prd("Ultimate", 130)
}

/// The leader answers the question call with `reply` and every other call with the PRD.
async fn server(reply: Reply) -> OfflineServer {
    let server = OfflineServer::start(&ids()).await;
    server.answer_when(Some(LEADER), MARK, reply, Some(0.002));
    server.behave(LEADER, Reply::Text(ultimate()), 0, Some(0.05));
    server
}

fn questions() -> Vec<Question> {
    ask::parse(QUESTIONS).unwrap()
}

struct Rig {
    cmd: UnboundedSender<Cmd>,
    ev: UnboundedReceiver<Ev>,
    _cwd: tempfile::TempDir,
    ledger: SharedLedger,
    folder: PathBuf,
}

fn bare_rig(cfg: Config) -> Rig {
    let (cwd, path) = temp_cwd();
    let ledger: SharedLedger = Arc::new(Mutex::new(Ledger::in_memory()));
    let tuning = engine::Tuning {
        retry_wait: Duration::from_millis(10),
    };
    let (cmd, ev) = engine::spawn_tuned(cfg, path, ledger.clone(), tuning).unwrap();
    Rig {
        cmd,
        ev,
        _cwd: cwd,
        ledger,
        folder: PathBuf::new(),
    }
}

impl Rig {
    async fn next(&mut self) -> Ev {
        tokio::time::timeout(Duration::from_secs(20), self.ev.recv())
            .await
            .expect("engine event in time")
            .expect("engine alive")
    }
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
    /// Wait until the leader has been sent `count` requests.
    async fn leader_called(&mut self, server: &OfflineServer, count: usize) {
        let arrived = tokio::time::timeout(Duration::from_secs(20), async {
            while leader_bodies(server).len() < count {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await;
        if arrived.is_err() {
            let pending: Vec<Ev> = std::iter::from_fn(|| self.ev.try_recv().ok()).collect();
            panic!("leader request {count} never arrived: {pending:?}");
        }
    }
    fn send(&self, cmd: Cmd) {
        self.cmd.send(cmd).unwrap();
    }
    /// Run the writers for the request already submitted.
    async fn writers(&mut self) {
        self.until(|e| matches!(e, Ev::Quote { .. })).await;
        self.send(Cmd::Approve);
        let mut done = 0;
        while done < MEMBERS.len() {
            match self.next().await {
                Ev::Started { folder } => self.folder = folder,
                Ev::Member(_, MemberEv::Done { .. }) => done += 1,
                Ev::Member(_, MemberEv::Failed { reason, .. }) => panic!("{reason}"),
                _ => {}
            }
        }
    }
    async fn price(&mut self, cmd: Cmd) -> (Quote, Vec<String>) {
        self.send(cmd);
        let events = self
            .until(|e| matches!(e, Ev::Quote { .. } | Ev::Failed { .. }))
            .await;
        let notes = events
            .iter()
            .filter_map(|e| match e {
                Ev::QuoteNote(n) => Some(n.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        match events.into_iter().last() {
            Some(Ev::Quote { quote, .. }) => (quote, notes),
            other => panic!("{other:?}"),
        }
    }
    /// Approve and run until the questions arrive or the combine ends.
    async fn approve_to_questions(&mut self) -> Vec<Ev> {
        self.send(Cmd::Approve);
        self.until(|e| matches!(e, Ev::Ask(AskEv::Questions { .. })))
            .await
    }
    async fn combine_end(&mut self) -> Vec<Ev> {
        self.until(|e| {
            matches!(
                e,
                Ev::Combine(CombineEv::Done { .. } | CombineEv::Failed { .. })
            )
        })
        .await
    }
    fn assert_ledger(&self, spent: Micros) {
        let ledger = self.ledger.lock().unwrap();
        assert_eq!(ledger.held(), 0, "a hold was left behind");
        assert_eq!(ledger.spent(), spent);
    }
    fn output(&self) -> OutputDir {
        OutputDir {
            path: self.folder.clone(),
            name: self.folder.file_name().unwrap().to_string_lossy().into(),
        }
    }
    fn decisions_file(&self) -> Option<String> {
        std::fs::read_to_string(self.output().decisions_file()).ok()
    }
}

/// Writers done, the asking combine priced.
async fn priced(server: &OfflineServer) -> (Rig, Quote) {
    let mut rig = bare_rig(config(server, &[]));
    rig.send(Cmd::Submit(IDEA.into()));
    rig.writers().await;
    let (quote, _) = rig.price(Cmd::PrepareCombineAsking).await;
    (rig, quote)
}

fn user_of(body: &serde_json::Value) -> String {
    body["messages"][1]["content"].as_str().unwrap().to_owned()
}

/// The plans in the order a question or combine prompt carries them.
fn order_of(rig: &Rig, prompt: &str) -> Vec<String> {
    let mut plans: Vec<(usize, String)> = MEMBERS
        .iter()
        .map(|(nick, _)| {
            let text = std::fs::read_to_string(rig.output().member_file(nick, None)).unwrap();
            let text = text.trim_end().to_owned();
            (
                prompt.find(&text).expect("every plan is in the prompt"),
                text,
            )
        })
        .collect();
    plans.sort();
    plans.into_iter().map(|p| p.1).collect()
}

fn leader_prompt(idea: &str, plans: &[String]) -> String {
    let plans: Vec<&str> = plans.iter().map(String::as_str).collect();
    prompts::leader_user_message(idea, &plans)
}

fn leader_bodies(server: &OfflineServer) -> Vec<serde_json::Value> {
    server
        .chat_bodies()
        .into_iter()
        .filter(|b| b["model"] == LEADER)
        .collect()
}

#[tokio::test]
async fn the_answers_reach_the_combine_exactly_and_the_price_covers_both_calls() {
    let server = server(Reply::Text(QUESTIONS.into())).await;
    let (mut rig, quote) = priced(&server).await;
    let labels: Vec<&str> = quote.lines.iter().map(|l| l.label.as_str()).collect();
    assert_eq!(labels, ["Your questions", "Squad Leader"]);
    assert!(
        quote
            .lines
            .iter()
            .all(|l| l.model == LEADER && l.micros > 0)
    );
    let (asking, combine) = (quote.lines[0].micros, quote.lines[1].micros);
    let extra = quote.extra.as_ref().unwrap();
    assert_eq!(
        extra.micros,
        (asking + combine) * 2,
        "retries of both calls"
    );
    assert_eq!(server.chat_bodies().len(), 3, "pricing sends nothing");

    let events = rig.approve_to_questions().await;
    assert!(matches!(events[0], Ev::Ask(AskEv::Running)), "{events:?}");
    let Some(Ev::Ask(AskEv::Questions {
        questions: got,
        cost,
    })) = events.last()
    else {
        panic!()
    };
    assert_eq!(got, &questions());
    assert_eq!(cost.micros, ASK_COST);
    assert!(!events.iter().any(|e| matches!(e, Ev::Combine(_))));
    {
        let ledger = rig.ledger.lock().unwrap();
        assert_eq!(ledger.held(), combine, "the combine stays held");
        assert_eq!(ledger.spent(), WRITERS + ASK_COST + combine);
    }
    let bodies = leader_bodies(&server);
    assert_eq!(bodies.len(), 1, "nothing combines before the answers");
    let order = order_of(&rig, &user_of(&bodies[0]));
    let refs: Vec<&str> = order.iter().map(String::as_str).collect();
    assert_eq!(bodies[0]["messages"][0]["content"], ask::SYSTEM);
    assert_eq!(user_of(&bodies[0]), ask::user_message(IDEA, &refs));
    assert_eq!(bodies[0]["max_tokens"], ask::MAX_OUTPUT_TOKENS);
    assert_eq!(bodies[0]["reasoning"]["effort"], money::LEADER_EFFORT);

    let answers = vec![
        Answer::Option { index: 1 },
        Answer::Custom {
            text: "A watch,\nlater".into(),
        },
        Answer::Leader,
    ];
    let block = ask::decisions_block(&questions(), &answers).unwrap();
    rig.send(Cmd::Decide(answers));
    let events = rig.combine_end().await;
    assert!(matches!(events[0], Ev::Combine(CombineEv::Running)));
    assert!(matches!(
        events.last(),
        Some(Ev::Combine(CombineEv::Done { .. }))
    ));
    let bodies = leader_bodies(&server);
    assert_eq!(bodies.len(), 2);
    let user = user_of(&bodies[1]);
    // Same plans, same order, with the decisions after the idea.
    assert_eq!(
        user,
        leader_prompt(&ask::idea_with(IDEA, Some(&block)), &order)
    );
    assert!(user.contains("Decided: Everyone. Broader, blander."));
    assert!(user.contains("Decided: A watch, later (in the user's own words)"));
    assert!(!user.contains("Is it paid?"), "left to the leader");
    assert_eq!(rig.decisions_file().unwrap(), format!("{block}\n"));
    assert_eq!(rig.output().read_decisions().unwrap(), block);
    rig.assert_ledger(WRITERS + ASK_COST + COMBINE_COST);
}

#[tokio::test]
async fn the_daily_cap_counts_both_calls_together() {
    let server = server(Reply::Text(QUESTIONS.into())).await;
    let mut rig = bare_rig(config(&server, &[("SQUAD_DAILY_MAX_USD", "10")]));
    rig.send(Cmd::Submit(IDEA.into()));
    rig.writers().await;
    let (quote, _) = rig.price(Cmd::PrepareCombineAsking).await;
    let both = quote.base_total();
    // Leave room for one micro less than the two calls together.
    let eaten = 10_000_000 - WRITERS - both + 1;
    rig.ledger
        .lock()
        .unwrap()
        .reserve(eaten, 10_000_000)
        .unwrap();
    rig.send(Cmd::Approve);
    let events = rig.until(|e| matches!(e, Ev::Failed { .. })).await;
    let Some(Ev::Failed { kind, message }) = events.last() else {
        panic!()
    };
    assert_eq!(*kind, Kind::Combine);
    assert!(message.contains("daily cap"), "{message}");
    assert_eq!(server.chat_bodies().len(), 3);
    assert_eq!(rig.ledger.lock().unwrap().held(), eaten);
}

#[tokio::test]
async fn no_decisions_leaves_the_combine_prompt_as_it_was() {
    let server = server(Reply::Text(QUESTIONS.into())).await;
    let (mut rig, _) = priced(&server).await;
    rig.approve_to_questions().await;
    rig.send(Cmd::Decide(vec![]));
    rig.combine_end().await;
    let bodies = leader_bodies(&server);
    let order = order_of(&rig, &user_of(&bodies[1]));
    assert_eq!(user_of(&bodies[1]), leader_prompt(IDEA, &order));
    assert_eq!(rig.decisions_file(), None);
    rig.assert_ledger(WRITERS + ASK_COST + COMBINE_COST);
}

#[tokio::test]
async fn a_useless_question_call_is_skipped_and_the_combine_still_runs() {
    for (reply, cost, calls) in [
        (Reply::Text("I could not decide".into()), ASK_COST, 1),
        (Reply::Text(r#"{"questions":[]}"#.into()), ASK_COST, 1),
        (Reply::Status(500), 0, 3),
        (Reply::Status(400), 0, 1),
    ] {
        let server = server(reply.clone()).await;
        let (mut rig, _) = priced(&server).await;
        rig.send(Cmd::Approve);
        let events = rig.combine_end().await;
        let skipped = events
            .iter()
            .find_map(|e| match e {
                Ev::Ask(AskEv::Skipped { reason, cost }) => Some((reason.clone(), *cost)),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{reply:?}: {events:?}"));
        assert!(skipped.0.ends_with("as before."), "{}", skipped.0);
        assert_eq!(skipped.1.micros, cost, "{reply:?}");
        assert!(matches!(
            events.last(),
            Some(Ev::Combine(CombineEv::Done { .. }))
        ));
        let retried = events
            .iter()
            .any(|e| matches!(e, Ev::Ask(AskEv::Retrying(_))));
        assert_eq!(retried, calls > 1);
        let bodies = leader_bodies(&server);
        assert_eq!(bodies.len(), calls + 1, "{reply:?}");
        let user = user_of(bodies.last().unwrap());
        assert_eq!(user, leader_prompt(IDEA, &order_of(&rig, &user)));
        assert_eq!(rig.decisions_file(), None);
        rig.assert_ledger(WRITERS + cost + COMBINE_COST);
    }
}

#[tokio::test]
async fn cancelling_while_the_questions_are_being_written_never_combines() {
    for cmd in [Cmd::Cancel, Cmd::Decline] {
        let server = OfflineServer::start(&ids()).await;
        server.behave(LEADER, Reply::Text(QUESTIONS.into()), 5_000, Some(0.002));
        let (mut rig, quote) = priced(&server).await;
        rig.send(Cmd::Approve);
        rig.leader_called(&server, 1).await;
        rig.send(cmd);
        let events = rig.combine_end().await;
        // The question stage ends with its cost, then the combine is reported dropped.
        let Some(Ev::Ask(AskEv::Skipped { reason, cost })) = events.iter().rev().nth(1) else {
            panic!("{events:?}")
        };
        assert_eq!(reason, "Cancelled.");
        assert!(cost.unknown);
        assert_eq!(cost.micros, quote.lines[0].micros);
        let Some(Ev::Combine(CombineEv::Failed { reason, cost })) = events.last() else {
            panic!("{events:?}")
        };
        assert_eq!(reason, CANCELLED);
        assert_eq!(cost.micros, 0);
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(leader_bodies(&server).len(), 1);
        rig.assert_ledger(WRITERS + quote.lines[0].micros);
    }
}

#[tokio::test]
async fn cancelling_before_the_question_call_leaves_only_the_failed_combine() {
    let server = server(Reply::Text(QUESTIONS.into())).await;
    let (mut rig, _) = priced(&server).await;
    // Both are queued before the call's task first runs, so nothing is sent.
    rig.send(Cmd::Approve);
    rig.send(Cmd::Cancel);
    let events = rig.combine_end().await;
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Ev::Ask(AskEv::Skipped { .. }))),
        "{events:?}"
    );
    let Some(Ev::Combine(CombineEv::Failed { reason, cost })) = events.last() else {
        panic!("{events:?}")
    };
    assert_eq!(reason, CANCELLED);
    assert_eq!(cost.micros, 0);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(leader_bodies(&server).is_empty());
    rig.assert_ledger(WRITERS);
}

#[tokio::test]
async fn cancelling_while_waiting_releases_the_hold_and_later_answers_are_ignored() {
    let server = server(Reply::Text(QUESTIONS.into())).await;
    let (mut rig, _) = priced(&server).await;
    rig.approve_to_questions().await;
    rig.send(Cmd::Decline);
    let events = rig.combine_end().await;
    assert_eq!(events.len(), 1, "{events:?}");
    let Some(Ev::Combine(CombineEv::Failed { reason, cost })) = events.last() else {
        panic!()
    };
    assert_eq!(reason, CANCELLED);
    assert_eq!(cost.micros, 0);
    rig.send(Cmd::Decide(vec![Answer::Option { index: 0 }]));
    rig.send(Cmd::Approve);
    rig.send(Cmd::Cancel);
    // A price request after all that proves the commands before it did nothing.
    rig.price(Cmd::PrepareCombine).await;
    assert_eq!(leader_bodies(&server).len(), 1);
    rig.assert_ledger(WRITERS + ASK_COST);
}

#[tokio::test]
async fn a_new_request_while_waiting_releases_the_hold_without_an_event() {
    for which in ["submit", "code", "restore", "price", "hang up"] {
        let server = server(Reply::Text(QUESTIONS.into())).await;
        let (mut rig, _) = priced(&server).await;
        rig.approve_to_questions().await;
        let dir = rig.output();
        match which {
            "submit" => rig.send(Cmd::Submit("Another idea".into())),
            "code" => rig.send(Cmd::SubmitCode(job(PathBuf::from("/nonexistent")))),
            "restore" => rig.send(Cmd::Restore(Box::new(engine::Restore {
                idea: IDEA.into(),
                dir,
                plans: vec![None; 3],
                ultimate: None,
            }))),
            "price" => rig.send(Cmd::PrepareCombine),
            _ => {
                let (closed, _) = tokio::sync::mpsc::unbounded_channel();
                drop(std::mem::replace(&mut rig.cmd, closed));
            }
        }
        for _ in 0..500 {
            if rig.ledger.lock().unwrap().held() == 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        rig.assert_ledger(WRITERS + ASK_COST);
        while let Ok(ev) = rig.ev.try_recv() {
            assert!(
                !matches!(ev, Ev::Combine(_) | Ev::Ask(_)),
                "{which}: {ev:?}"
            );
        }
        assert_eq!(leader_bodies(&server).len(), 1, "{which}");
    }
}

#[tokio::test]
async fn a_new_request_while_the_question_call_runs_releases_every_hold() {
    let server = OfflineServer::start(&ids()).await;
    server.behave(LEADER, Reply::Text(QUESTIONS.into()), 5_000, Some(0.002));
    let (mut rig, quote) = priced(&server).await;
    rig.send(Cmd::Approve);
    rig.leader_called(&server, 1).await;
    rig.send(Cmd::Submit("Another idea".into()));
    let events = rig.until(|e| matches!(e, Ev::Quote { .. })).await;
    assert!(!events.iter().any(|e| matches!(e, Ev::Combine(_))));
    rig.assert_ledger(WRITERS + quote.lines[0].micros);
}

#[tokio::test]
async fn pricing_without_questions_is_one_line_one_call_and_the_same_prompt() {
    let server = server(Reply::Text(QUESTIONS.into())).await;
    let mut rig = bare_rig(config(&server, &[]));
    rig.send(Cmd::Submit(IDEA.into()));
    rig.writers().await;
    let (asking, _) = rig.price(Cmd::PrepareCombineAsking).await;
    // "Skip the questions": the plain price replaces the asking one.
    let (quote, _) = rig.price(Cmd::PrepareCombine).await;
    assert_eq!(quote.lines.len(), 1);
    assert_eq!(quote.lines[0].label, "Squad Leader");
    assert!(
        quote.lines[0].micros < asking.lines[1].micros,
        "no room held for answers"
    );
    assert_eq!(quote.extra.unwrap().micros, quote.lines[0].micros * 2);
    rig.send(Cmd::Approve);
    let events = rig.combine_end().await;
    assert!(!events.iter().any(|e| matches!(e, Ev::Ask(_))));
    let bodies = leader_bodies(&server);
    assert_eq!(bodies.len(), 1);
    let user = user_of(&bodies[0]);
    assert_eq!(user, leader_prompt(IDEA, &order_of(&rig, &user)));
    rig.assert_ledger(WRITERS + COMBINE_COST);
}

#[tokio::test]
async fn no_room_for_the_decisions_means_a_plain_quote_with_a_note() {
    // A leader window that holds the combine prompt but not the decisions on top of it.
    let chars = prompts::system_message().chars().count()
        + leader_prompt(
            IDEA,
            &MEMBERS
                .iter()
                .map(|(_, m)| full_prd(m, 260).trim_end().to_owned())
                .collect::<Vec<_>>(),
        )
        .chars()
        .count();
    let context = money::input_tokens(chars) + 1024 + 1024 + 1000;
    let server = server(Reply::Text(QUESTIONS.into())).await;
    let mut entries: Vec<_> = ids()
        .iter()
        .map(|id| price_entry(id, "0.000001", "0.000004"))
        .collect();
    let leader = entries.iter_mut().find(|e| e["id"] == LEADER).unwrap();
    leader["context_length"] = context.into();
    leader["top_provider"]["context_length"] = context.into();
    server.set_listing(serde_json::json!({ "data": entries }));
    let mut rig = bare_rig(config(&server, &[]));
    rig.send(Cmd::Submit(IDEA.into()));
    rig.writers().await;
    let (quote, notes) = rig.price(Cmd::PrepareCombineAsking).await;
    assert_eq!(quote.lines.len(), 1);
    assert!(
        notes.iter().any(|n| n.contains("cannot ask you questions")),
        "{notes:?}"
    );
    rig.send(Cmd::Approve);
    let events = rig.combine_end().await;
    assert!(!events.iter().any(|e| matches!(e, Ev::Ask(_))));
    assert!(matches!(
        events.last(),
        Some(Ev::Combine(CombineEv::Done { .. }))
    ));
    rig.assert_ledger(WRITERS + COMBINE_COST);
}

fn job(repo: PathBuf) -> CodeJob {
    CodeJob {
        mode: Mode::Feature,
        repo,
        opts: PackOptions::default(),
        feature: "Add a dark mode".into(),
        context: None,
    }
}

#[tokio::test]
async fn code_modes_never_ask() {
    let repo = tempfile::tempdir().unwrap();
    std::fs::write(repo.path().join("main.rs"), "fn main() {}\n").unwrap();
    let server = server(Reply::Text(QUESTIONS.into())).await;
    let mut rig = bare_rig(config(&server, &[]));
    rig.send(Cmd::SubmitCode(job(repo.path().to_path_buf())));
    rig.writers().await;
    let (quote, notes) = rig.price(Cmd::PrepareCombineAsking).await;
    assert_eq!(quote.lines.len(), 1);
    assert!(!notes.iter().any(|n| n.contains("questions")), "{notes:?}");
    rig.send(Cmd::Approve);
    let events = rig.combine_end().await;
    assert!(!events.iter().any(|e| matches!(e, Ev::Ask(_))));
    assert_eq!(leader_bodies(&server).len(), 1);
}

/// Price and run Blow it up; returns the attack prompts and the ruling prompt.
async fn blow(rig: &mut Rig, server: &OfflineServer) -> (Vec<String>, String) {
    let before = server.chat_bodies().len();
    rig.price(Cmd::PrepareBlow).await;
    rig.send(Cmd::Approve);
    let events = rig
        .until(|e| matches!(e, Ev::Rule(RuleEv::Done { .. } | RuleEv::Failed { .. })))
        .await;
    assert!(
        matches!(events.last(), Some(Ev::Rule(RuleEv::Done { .. }))),
        "{events:?}"
    );
    let bodies = server.chat_bodies().split_off(before);
    let (ruling, attacks): (Vec<_>, Vec<_>) =
        bodies.into_iter().partition(|b| b["model"] == LEADER);
    (attacks.iter().map(user_of).collect(), user_of(&ruling[0]))
}

#[tokio::test]
async fn attack_and_ruling_obey_the_decisions_even_after_reopening() {
    let server = server(Reply::Text(QUESTIONS.into())).await;
    for (_, model) in MEMBERS {
        server.answer_when(
            Some(model),
            "=== PRD ===",
            Reply::Text("### D1. Vague\n- Type: CLARIFY\n- Section: 5\n- Quote: \"Ultimate section 5 body.\"\n- Problem: vague\n- Fix: say it\n".into()),
            Some(0.01),
        );
    }
    let (mut rig, _) = priced(&server).await;
    rig.approve_to_questions().await;
    let answers = vec![Answer::Option { index: 0 }; 3];
    let idea = ask::idea_with(
        IDEA,
        ask::decisions_block(&questions(), &answers).as_deref(),
    );
    rig.send(Cmd::Decide(answers));
    rig.combine_end().await;

    let attack = prompts::attack_user_message_for(Mode::Plan, &idea, ultimate().trim_end());
    let (attacks, ruling) = blow(&mut rig, &server).await;
    assert_eq!(attacks, vec![attack.clone(); 3]);
    assert!(
        ruling.starts_with(&format!("USER IDEA:\n{idea}\n\n")),
        "{ruling}"
    );

    let mut again = bare_rig(config(&server, &[]));
    again.send(Cmd::Restore(Box::new(engine::Restore {
        idea: IDEA.into(),
        dir: rig.output(),
        plans: vec![None; 3],
        ultimate: Some(ultimate().trim_end().to_owned()),
    })));
    let (attacks, ruling) = blow(&mut again, &server).await;
    assert_eq!(attacks, vec![attack; 3]);
    assert!(
        ruling.starts_with(&format!("USER IDEA:\n{idea}\n\n")),
        "{ruling}"
    );

    // A combine that fails leaves the old PRD, so its decisions stay.
    let saved = rig.decisions_file().unwrap();
    server.behave(LEADER, Reply::Status(400), 0, None);
    rig.price(Cmd::PrepareCombineAsking).await;
    rig.approve_to_questions().await;
    rig.send(Cmd::Decide(vec![Answer::Option { index: 1 }; 3]));
    let events = rig.combine_end().await;
    assert!(matches!(
        events.last(),
        Some(Ev::Combine(CombineEv::Failed { .. }))
    ));
    assert_eq!(rig.decisions_file().unwrap(), saved);

    // Combining again without questions drops them, and the file with them.
    server.behave(LEADER, Reply::Text(ultimate()), 0, Some(0.05));
    rig.price(Cmd::PrepareCombine).await;
    rig.send(Cmd::Approve);
    rig.combine_end().await;
    assert_eq!(rig.decisions_file(), None);
    let (attacks, ruling) = blow(&mut rig, &server).await;
    assert!(attacks.iter().all(|a| !a.contains("USER DECISIONS")));
    assert!(!ruling.contains("USER DECISIONS"));
    assert_eq!(rig.ledger.lock().unwrap().held(), 0);
}

#[tokio::test]
async fn a_first_combine_that_fails_leaves_no_decisions_behind() {
    let server = server(Reply::Text(QUESTIONS.into())).await;
    let (mut rig, _) = priced(&server).await;
    rig.approve_to_questions().await;
    server.behave(LEADER, Reply::Status(400), 0, None);
    rig.send(Cmd::Decide(vec![Answer::Option { index: 1 }; 3]));
    let events = rig.combine_end().await;
    assert!(matches!(
        events.last(),
        Some(Ev::Combine(CombineEv::Failed { .. }))
    ));
    assert_eq!(rig.decisions_file(), None);
    assert_eq!(rig.ledger.lock().unwrap().held(), 0);
}

fn done_warning(events: &[Ev]) -> String {
    match events.last() {
        Some(Ev::Combine(CombineEv::Done { warning, .. })) => warning.clone().unwrap_or_default(),
        other => panic!("{other:?}"),
    }
}

/// Price, approve and answer an asking combine with option `pick` everywhere.
async fn ask_and_decide(rig: &mut Rig, pick: usize) {
    rig.price(Cmd::PrepareCombineAsking).await;
    rig.approve_to_questions().await;
    rig.send(Cmd::Decide(vec![Answer::Option { index: pick }; 3]));
}

#[tokio::test]
async fn the_decisions_file_changes_only_with_a_saved_ultimate_prd() {
    let server = server(Reply::Text(QUESTIONS.into())).await;
    let mut rig = bare_rig(config(&server, &[]));
    rig.send(Cmd::Submit(IDEA.into()));
    rig.writers().await;
    ask_and_decide(&mut rig, 0).await;
    rig.combine_end().await;
    let saved = rig.decisions_file().unwrap();

    // While a combine runs, and after it fails, the old PRD keeps its own decisions.
    server.behave(LEADER, Reply::Status(400), 500, None);
    let calls = leader_bodies(&server).len();
    ask_and_decide(&mut rig, 1).await;
    rig.leader_called(&server, calls + 2).await;
    assert_eq!(rig.decisions_file().unwrap(), saved, "still running");
    rig.combine_end().await;
    assert_eq!(rig.decisions_file().unwrap(), saved, "failed");

    // A PRD that cannot be saved leaves the file alone.
    server.behave(LEADER, Reply::Text(ultimate()), 0, Some(0.05));
    let prd = rig.output().ultimate_file();
    std::fs::remove_file(&prd).unwrap();
    std::fs::create_dir(&prd).unwrap();
    ask_and_decide(&mut rig, 1).await;
    let warning = done_warning(&rig.combine_end().await);
    assert!(warning.contains("Ultimate PRD"), "{warning}");
    assert_eq!(rig.decisions_file().unwrap(), saved);

    // Decisions that cannot be saved are said out loud.
    std::fs::remove_dir(&prd).unwrap();
    let file = rig.output().decisions_file();
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    ask_and_decide(&mut rig, 1).await;
    let warning = done_warning(&rig.combine_end().await);
    assert!(warning.contains("reopened run will not know"), "{warning}");
}

#[tokio::test]
async fn a_first_prd_that_cannot_be_saved_leaves_no_decisions_behind() {
    let server = server(Reply::Text(QUESTIONS.into())).await;
    let (mut rig, _) = priced(&server).await;
    rig.approve_to_questions().await;
    std::fs::create_dir(rig.output().ultimate_file()).unwrap();
    rig.send(Cmd::Decide(vec![Answer::Option { index: 0 }; 3]));
    rig.combine_end().await;
    assert_eq!(rig.decisions_file(), None);
}

/// A decline that is already queued when the question call ends must win.
#[cfg(unix)]
#[tokio::test]
async fn a_queued_decline_beats_a_question_call_that_just_finished() {
    use std::os::unix::fs::PermissionsExt;
    // An empty list would start the combine by itself.
    let server = OfflineServer::start(&ids()).await;
    server.behave(
        LEADER,
        Reply::Text(r#"{"questions":[]}"#.into()),
        300,
        Some(0.002),
    );
    let (mut rig, _) = priced(&server).await;
    // Confirming a CLI path keeps the engine loop busy while the call finishes.
    let bin = tempfile::tempdir().unwrap();
    let slow = bin.path().join("codex");
    std::fs::write(&slow, "#!/bin/sh\nsleep 2\n").unwrap();
    std::fs::set_permissions(&slow, std::fs::Permissions::from_mode(0o755)).unwrap();
    rig.send(Cmd::Approve);
    rig.leader_called(&server, 1).await;
    rig.send(Cmd::Seat(engine::SeatCommand::Pin {
        kind: Kind::Combine,
        cli: squad::cli_seats::CliKind::Codex,
        path: slow,
    }));
    rig.send(Cmd::Decline);
    let events = rig.combine_end().await;
    let Some(Ev::Combine(CombineEv::Failed { reason, .. })) = events.last() else {
        panic!("{events:?}")
    };
    assert_eq!(reason, CANCELLED);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(leader_bodies(&server).len(), 1, "the combine never started");
    rig.assert_ledger(WRITERS + ASK_COST);
}

#[test]
fn the_longest_cjk_block_fits_the_reserved_room() {
    let long = |n| "漢".repeat(n);
    let option = |i: usize| ask::AskOption {
        label: format!("{i}{}", long(79)),
        means: long(300),
        votes: 1,
    };
    let question = Question {
        question: long(300),
        options: (0..4).map(option).collect(),
        why_first: String::new(),
    };
    let questions = vec![question; ask::MAX_QUESTIONS];
    for answer in [
        Answer::Option { index: 0 },
        Answer::Custom {
            text: long(ask::CUSTOM_CHARS),
        },
    ] {
        let answers = vec![answer; ask::MAX_QUESTIONS];
        let block = ask::decisions_block(&questions, &answers).unwrap();
        // The blank line that joins it to the idea counts too.
        let chars = block.chars().count() + 2;
        assert!(chars <= ask::BLOCK_CAP_CHARS, "{chars}");
    }
}
