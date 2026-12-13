//! Model Debate end to end: the real engine against the offline server, driven through the app's
//! keys, with the files it writes read back.
mod support;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use squad::{
    app::{App, Look, Msg, Screen},
    config::{self, Config},
    debate::{
        Phase,
        rules::{self, JUDGE, JUDGE_MARK, MODEL_A, MODEL_B, SUMMARY_MARK},
        runner::{DebateCmd, DebateEv, Setup},
    },
    engine::{self, Cmd, Ev},
    money::{Ledger, SharedLedger},
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use support::*;
use tokio::sync::mpsc::UnboundedReceiver;

const LEADER: &str = "~anthropic/claude-fable-latest";
const FALLBACK: &str = "~v/fallback-latest";
const FALLBACK2: &str = "~v/fallback2-latest";
const QUESTION: &str = "Tabs or spaces?";
const VERDICT: &str = "WINNER: B\nROUND 1: A=6 B=7\nROUND 2: A=5 B=8\nROUND 3: A=6 B=7\nSTRONGEST_A: Tabs let each reader pick a width.\nSTRONGEST_B: Spaces render the same everywhere.\nWOULD_CHANGE: Evidence on screen-reader behaviour.\nREASON: B answered every point.";

fn ids() -> Vec<&'static str> {
    vec![MODEL_A, MODEL_B, JUDGE, LEADER, FALLBACK, FALLBACK2]
}

fn config(server: &OfflineServer, extra: &[(&str, &str)]) -> Config {
    let mut env: BTreeMap<String, String> = BTreeMap::new();
    env.insert("OPENROUTER_API_KEY".into(), "sk-or-test-key-123456".into());
    env.insert("OPENROUTER_BASE_URL".into(), server.base_url.clone());
    env.insert("HOME".into(), "/tmp/squad-test-home".into());
    env.insert("SQUAD_DATA_DIR".into(), "/tmp/squad-test-data".into());
    env.insert("SQUAD_JUDGE_MODEL".into(), LEADER.into());
    env.insert("SQUAD_FALLBACK_MODELS".into(), String::new());
    for (k, v) in extra {
        env.insert((*k).into(), (*v).into());
    }
    let file = vec![
        ("SQUAD_MODEL_GPT".to_owned(), MODEL_A.to_owned()),
        ("SQUAD_MODEL_GEMINI".to_owned(), MODEL_B.to_owned()),
    ];
    config::from_entries(&file, &env, None).expect("config")
}

fn key(code: KeyCode) -> Msg {
    Msg::Key(KeyEvent {
        code,
        modifiers: KeyModifiers::NONE,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    })
}

struct Rig {
    app: App,
    ev: UnboundedReceiver<Ev>,
    cwd: tempfile::TempDir,
    server: OfflineServer,
}

async fn rig(extra: &[(&str, &str)], yolo: bool) -> Rig {
    let server = OfflineServer::start(&ids()).await;
    server.behave(
        MODEL_A,
        Reply::Text("Tabs are accessible and flexible.".into()),
        0,
        Some(0.01),
    );
    server.behave(
        MODEL_B,
        Reply::Text("Spaces look identical everywhere.".into()),
        0,
        Some(0.01),
    );
    server.answer_when(None, JUDGE_MARK, Reply::Text(VERDICT.into()), Some(0.02));
    server.answer_when(
        None,
        SUMMARY_MARK,
        Reply::Text("## Question and positions\nTabs against spaces.".into()),
        Some(0.03),
    );
    let (cwd, path) = temp_cwd();
    let ledger: SharedLedger = Arc::new(Mutex::new(Ledger::in_memory()));
    let tuning = engine::Tuning {
        retry_wait: Duration::from_millis(10),
    };
    let cfg = config(&server, extra);
    let members = cfg.members.clone();
    let (cmd, ev) = engine::spawn_tuned(cfg, path.clone(), ledger, tuning).unwrap();
    let mut app = App::new(Look::plain(), members, cmd);
    app.set_base(path);
    app.set_yolo(yolo, None, 150.0);
    Rig {
        app,
        ev,
        cwd,
        server,
    }
}

impl Rig {
    fn phase(&self) -> Phase {
        self.app.debate().expect("debate open").phase
    }
    fn press(&mut self, code: KeyCode) {
        self.app.update(key(code));
    }
    fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            self.press(KeyCode::Char(c));
        }
    }
    /// Feed engine events to the app until `done` says so.
    async fn until(&mut self, what: &str, done: impl Fn(&Rig) -> bool) {
        for _ in 0..2000 {
            if done(self) {
                return;
            }
            let ev = tokio::time::timeout(Duration::from_secs(20), self.ev.recv())
                .await
                .unwrap_or_else(|_| {
                    panic!("timed out waiting for {what}; phase {:?}", self.phase())
                })
                .expect("engine alive");
            self.app.update(Msg::Engine(ev));
        }
        panic!("never reached {what}");
    }
    async fn phase_is(&mut self, phase: Phase) {
        self.until(&format!("{phase:?}"), |r| r.phase() == phase)
            .await;
    }
    /// The screen as text, 220 columns wide so a long saved path stays on one line.
    fn screen(&mut self) -> String {
        let area = Rect::new(0, 0, 220, 30);
        let mut buf = Buffer::empty(area);
        self.app.render(area, &mut buf);
        (0..30)
            .map(|y| {
                (0..220)
                    .map(|x| buf[(x, y)].symbol().to_owned())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    /// Menu, then the three default picks, 3 rounds and the question; stops at the price check.
    async fn walk_to_price(&mut self) {
        self.press(KeyCode::Char('6'));
        assert_eq!(self.app.screen, Screen::Debate);
        self.phase_is(Phase::Pick(0)).await;
        for _ in 0..3 {
            self.press(KeyCode::Enter);
        }
        assert_eq!(self.phase(), Phase::Rounds);
        self.press(KeyCode::Enter);
        assert_eq!(self.phase(), Phase::Prompt);
        self.type_text(QUESTION);
        self.press(KeyCode::Enter);
    }
    fn models_called(&self) -> Vec<String> {
        self.server
            .chat_bodies()
            .iter()
            .map(|b| b["model"].as_str().unwrap_or("").to_owned())
            .collect()
    }
}

#[tokio::test]
async fn a_full_three_round_debate_is_priced_run_judged_and_saved() {
    let mut rig = rig(&[], false).await;
    rig.walk_to_price().await;
    assert_eq!(rig.phase(), Phase::Pricing { summary: false });
    rig.phase_is(Phase::Consent { summary: false }).await;
    let text = rig.screen();
    for want in [
        "Before the debate is spent",
        "Debater A",
        "Debater B",
        "Judge",
        "Worst-case total",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }
    assert!(
        rig.server.chat_bodies().is_empty(),
        "nothing is sent before approval"
    );
    rig.press(KeyCode::Enter);
    rig.phase_is(Phase::Ruling).await;

    // Six turns then the judge; A always opens; every call is low effort.
    let a = MODEL_A.to_owned();
    let b = MODEL_B.to_owned();
    assert_eq!(
        rig.models_called(),
        vec![
            a.clone(),
            b.clone(),
            a.clone(),
            b.clone(),
            a.clone(),
            b.clone(),
            JUDGE.to_owned()
        ]
    );
    for body in rig.server.chat_bodies() {
        assert_eq!(body["reasoning"]["effort"], "low", "{body}");
        assert!(body["max_tokens"].as_u64().unwrap() <= rules::JUDGE_TOKENS);
    }
    let bodies = rig.server.chat_bodies();
    let user = |i: usize| {
        bodies[i]["messages"][1]["content"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert!(user(0).contains("Nothing has been said yet."));
    assert!(
        user(1).contains("Tabs are accessible and flexible."),
        "B answers A"
    );
    assert!(user(0).contains("At most 400 words"));
    // The judge is blind: debaters by letter, never by model.
    let judge_prompt = format!(
        "{}{}",
        bodies[6]["messages"][0]["content"].as_str().unwrap(),
        user(6)
    );
    assert!(judge_prompt.contains("Debater A") && judge_prompt.contains("Spaces look identical"));
    for name in ["gpt", "gemini", "openai", "google", "opus", "anthropic"] {
        assert!(
            !judge_prompt.to_lowercase().contains(name),
            "{name} leaked to the judge"
        );
    }

    // The ruling, then the reveal of who was who.
    let text = rig.screen();
    for want in [
        "Debater B wins",
        "Debater A was GPT",
        "Debater B was Gemini Neon",
        "Strongest argument",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }
    rig.press(KeyCode::Enter);
    assert_eq!(rig.phase(), Phase::End);
    let text = rig.screen();
    for want in [
        "Start Fresh",
        "Save Log",
        "Summarize and Save Log (recommended)",
        "Exit",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }

    // Save Log writes the raw back-and-forth and the ruling.
    rig.press(KeyCode::Char('2'));
    let folder = rig.cwd.path().join("squad-debates").join("tabs-or-spaces");
    let log = std::fs::read_to_string(folder.join("tabs-or-spaces-debate-log.md")).unwrap();
    for want in [
        "Tabs are accessible and flexible.",
        "Spaces look identical everywhere.",
        "Winner: Debater B (Gemini Neon)",
        "WINNER: B",
        "## Round 3",
    ] {
        assert!(log.contains(want), "{want}\n{log}");
    }
    let text = rig.screen();
    assert!(
        text.contains("tabs-or-spaces-debate-log.md")
            && text.contains(rig.cwd.path().to_str().unwrap()),
        "the absolute path is shown\n{text}"
    );

    // Summarize and Save Log: priced first, then the leader writes it.
    rig.press(KeyCode::Char('3'));
    rig.phase_is(Phase::Consent { summary: true }).await;
    assert!(rig.screen().contains("Before the summary is spent"));
    assert_eq!(
        rig.server.chat_bodies().len(),
        7,
        "the summary is not sent before approval"
    );
    rig.press(KeyCode::Enter);
    rig.phase_is(Phase::End).await;
    let summary = std::fs::read_to_string(folder.join("tabs-or-spaces-debate-summary.md")).unwrap();
    assert!(summary.contains("Tabs against spaces."), "{summary}");
    assert!(folder.join("tabs-or-spaces-debate-log.md").exists());
    let bodies = rig.server.chat_bodies();
    assert_eq!(bodies.len(), 8);
    assert_eq!(bodies[7]["model"], LEADER);
    assert_eq!(bodies[7]["reasoning"]["effort"], "low");
    let text = rig.screen();
    assert!(text.contains("tabs-or-spaces-debate-summary.md"), "{text}");

    // Start Fresh goes back to the menu; Exit quits.
    rig.press(KeyCode::Char('1'));
    assert_eq!(rig.app.screen, Screen::Menu);
    assert!(rig.app.debate().is_none());
}

#[tokio::test]
async fn exit_quits_from_the_end_screen() {
    let mut rig = rig(&[], true).await;
    rig.walk_to_price().await;
    rig.phase_is(Phase::Ruling).await;
    rig.screen();
    rig.press(KeyCode::Enter);
    rig.press(KeyCode::Char('4'));
    assert!(rig.app.quit);
}

#[tokio::test]
async fn yolo_skips_the_price_screen_but_not_the_daily_cap() {
    let mut rig = rig(&[], true).await;
    rig.walk_to_price().await;
    rig.until("the ruling", |r| {
        assert!(
            !matches!(r.phase(), Phase::Consent { .. }),
            "YOLO never shows the price screen"
        );
        r.phase() == Phase::Ruling
    })
    .await;
    assert_eq!(rig.models_called().len(), 7);

    // A cap too small for the worst case stops it before any call, price screen or not.
    let mut rig = self::rig(&[("SQUAD_DAILY_MAX_USD", "0.0001")], true).await;
    rig.walk_to_price().await;
    rig.until("the cap message", |r| r.phase() == Phase::Prompt)
        .await;
    let text = rig.screen();
    assert!(text.contains("daily cap"), "{text}");
    assert!(rig.server.chat_bodies().is_empty());
}

#[tokio::test]
async fn the_quote_is_the_worst_case_and_sends_nothing() {
    let server = OfflineServer::start(&ids()).await;
    let (_cwd, path) = temp_cwd();
    let ledger: SharedLedger = Arc::new(Mutex::new(Ledger::in_memory()));
    let (cmd, mut ev) = engine::spawn(config(&server, &[]), path, ledger).unwrap();
    cmd.send(Cmd::Debate(DebateCmd::Catalog)).unwrap();
    let rows = loop {
        if let Ev::Debate(DebateEv::Catalog(rows)) = ev.recv().await.unwrap() {
            break rows;
        }
    };
    assert!(rows.iter().any(|r| r.id == MODEL_A
        && r.label == "GPT Sol"
        && r.prompt_m == 1.0
        && r.output_m == 4.0));
    let setup = |rounds| Setup {
        prompt: QUESTION.into(),
        a: MODEL_A.into(),
        b: MODEL_B.into(),
        judge: JUDGE.into(),
        rounds,
    };
    let mut totals = Vec::new();
    for rounds in [1, 3] {
        cmd.send(Cmd::Debate(DebateCmd::Prepare(
            setup(rounds),
            squad::debate::runner::next_id(),
        )))
        .unwrap();
        let quote = loop {
            if let Ev::Debate(DebateEv::For(_, inner)) = ev.recv().await.unwrap()
                && let DebateEv::Quote { quote, summary } = *inner
            {
                assert!(!summary);
                break quote;
            }
        };
        assert_eq!(quote.lines.len(), 3);
        assert_eq!(quote.lines[2].label, "Judge");
        assert!(quote.lines.iter().all(|l| l.micros > 0));
        assert!(quote.extra.is_some());
        assert_eq!(
            quote.total(),
            quote.base_total() * 3,
            "two more tries of everything"
        );
        totals.push(quote.base_total());
    }
    assert!(totals[1] > totals[0], "more rounds cost more");
    assert!(server.chat_bodies().is_empty(), "pricing sends nothing");
}

#[tokio::test]
async fn a_debater_that_fails_for_good_can_be_ended_and_the_judge_rules_on_what_exists() {
    let mut rig = rig(&[], false).await;
    rig.server.behave(MODEL_B, Reply::Status(500), 0, None);
    rig.walk_to_price().await;
    rig.phase_is(Phase::Consent { summary: false }).await;
    rig.press(KeyCode::Enter);
    // Turn 0 lands, turn 1 (B) fails three times, then the options appear.
    rig.until("the failure options", |r| {
        r.app
            .debate()
            .and_then(|d| d.live.as_ref())
            .is_some_and(|l| l.overlay.is_some())
    })
    .await;
    let text = rig.screen();
    for want in [
        "could not answer",
        "Try again (recommended)",
        "End the debate and judge what exists",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }
    assert!(
        !text.contains("Swap in the fallback"),
        "no fallback is configured\n{text}"
    );
    assert_eq!(
        rig.models_called().iter().filter(|m| *m == MODEL_B).count(),
        3
    );
    rig.press(KeyCode::Char('2')); // end the debate and judge what exists
    rig.phase_is(Phase::Ruling).await;
    let judge = rig.server.chat_bodies().pop().unwrap();
    let text = judge["messages"][1]["content"].as_str().unwrap().to_owned();
    assert!(text.contains("Tabs are accessible and flexible."));
    assert!(!text.contains("Spaces look identical"));
    assert!(
        text.contains("Give 1 ROUND line and"),
        "the judge scores only the rounds that were argued\n{text}"
    );
}

#[tokio::test]
async fn swapping_in_the_fallback_keeps_the_debate_going() {
    let mut rig = rig(&[("SQUAD_FALLBACK_MODELS", FALLBACK)], false).await;
    rig.server.behave(MODEL_B, Reply::Status(500), 0, None);
    rig.server.behave(
        FALLBACK,
        Reply::Text("The fallback argues for spaces.".into()),
        0,
        Some(0.01),
    );
    rig.walk_to_price().await;
    rig.phase_is(Phase::Consent { summary: false }).await;
    rig.press(KeyCode::Enter);
    rig.until("the failure options", |r| {
        r.app
            .debate()
            .and_then(|d| d.live.as_ref())
            .is_some_and(|l| l.overlay.is_some())
    })
    .await;
    assert!(rig.screen().contains("Swap in the fallback model"));
    rig.press(KeyCode::Char('2'));
    rig.phase_is(Phase::Ruling).await;
    assert!(rig.models_called().contains(&FALLBACK.to_owned()));
    let log = rig
        .app
        .debate()
        .unwrap()
        .live
        .as_ref()
        .unwrap()
        .transcript
        .clone();
    assert!(
        log.iter()
            .any(|t| t.text == "The fallback argues for spaces.")
    );
}

#[tokio::test]
async fn a_repeated_fallback_is_skipped_and_the_model_that_answered_is_named() {
    let fallbacks = format!("{FALLBACK},{FALLBACK},{FALLBACK2}");
    let mut rig = rig(&[("SQUAD_FALLBACK_MODELS", fallbacks.as_str())], false).await;
    rig.server.behave(MODEL_B, Reply::Status(500), 0, None);
    rig.server.behave(FALLBACK, Reply::Status(500), 0, None);
    rig.server.behave(
        FALLBACK2,
        Reply::Text("The second fallback argues for spaces.".into()),
        0,
        Some(0.01),
    );
    rig.walk_to_price().await;
    rig.phase_is(Phase::Consent { summary: false }).await;
    rig.press(KeyCode::Enter);
    rig.until("the failure options", |r| {
        r.app
            .debate()
            .and_then(|d| d.live.as_ref())
            .is_some_and(|l| l.overlay.is_some())
    })
    .await;
    rig.press(KeyCode::Char('2'));
    rig.phase_is(Phase::Ruling).await;
    let live = rig.app.debate().unwrap().live.as_ref().unwrap();
    assert_eq!(
        live.models[1], FALLBACK2,
        "the model that answered, not the repeat"
    );
}

#[tokio::test]
async fn a_second_approve_stops_the_first_run_instead_of_orphaning_it() {
    let server = OfflineServer::start(&ids()).await;
    server.behave(MODEL_A, Reply::Text("Tabs.".into()), 250, Some(0.01));
    server.behave(MODEL_B, Reply::Text("Spaces.".into()), 250, Some(0.01));
    server.answer_when(None, JUDGE_MARK, Reply::Text(VERDICT.into()), Some(0.02));
    let (_cwd, path) = temp_cwd();
    let ledger: SharedLedger = Arc::new(Mutex::new(Ledger::in_memory()));
    let (cmd, mut ev) = engine::spawn(config(&server, &[]), path, ledger).unwrap();
    let setup = Setup {
        prompt: QUESTION.into(),
        a: MODEL_A.into(),
        b: MODEL_B.into(),
        judge: JUDGE.into(),
        rounds: 1,
    };
    let (first, second) = (
        squad::debate::runner::next_id(),
        squad::debate::runner::next_id(),
    );
    let mut finished = Vec::new();
    for id in [first, second] {
        cmd.send(Cmd::Debate(DebateCmd::Prepare(setup.clone(), id)))
            .unwrap();
        loop {
            match tokio::time::timeout(Duration::from_secs(20), ev.recv())
                .await
                .expect("quote in time")
                .unwrap()
            {
                Ev::Debate(DebateEv::For(got, inner))
                    if got == id && matches!(*inner, DebateEv::Quote { .. }) =>
                {
                    break;
                }
                Ev::Debate(DebateEv::For(got, inner)) if matches!(*inner, DebateEv::Finished) => {
                    finished.push(got)
                }
                _ => {}
            }
        }
        cmd.send(Cmd::Debate(DebateCmd::Approve)).unwrap();
    }
    // Run until the second debate finishes, then give a dropped first run time to show itself.
    loop {
        match tokio::time::timeout(Duration::from_secs(30), ev.recv())
            .await
            .expect("second run finishes")
            .unwrap()
        {
            Ev::Debate(DebateEv::For(got, inner)) if matches!(*inner, DebateEv::Finished) => {
                finished.push(got);
                if got == second {
                    break;
                }
            }
            _ => {}
        }
    }
    assert!(
        !finished.contains(&first),
        "the replaced run kept going to the end: {finished:?}"
    );
}

#[tokio::test]
async fn no_seats_debate_golden() {
    let mut r = rig(&[], false).await;
    r.walk_to_price().await;
    let quote = loop {
        let ev = r.ev.recv().await.unwrap();
        let found = match &ev {
            Ev::Debate(DebateEv::For(_, inner)) => match inner.as_ref() {
                DebateEv::Quote { quote, .. } => Some(format!("{quote:?}")),
                _ => None,
            },
            _ => None,
        };
        r.app.update(Msg::Engine(ev));
        if let Some(q) = found {
            break q;
        }
    };
    r.press(KeyCode::Enter);
    r.phase_is(Phase::Ruling).await;
    support::golden(
        "debate",
        serde_json::json!({"quote": quote, "requests": r.server.chat_bodies()}),
    );
}
