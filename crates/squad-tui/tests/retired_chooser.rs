//! Offline retirement journeys. Only explicit Keep can invoke the proof port.
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::{SquadConfig, config::LoadOptions};
use squad_tui::{retired_chooser::*, session::RoomFuture};
use std::{
    collections::BTreeMap,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

const OLD: &str = "recursive/flint-v1.0:free";
const OLD2: &str = "scaledown/toolcall:free";
const NEW: &str = "current/replacement:free";
const PAID: &str = "current/premium";
fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}
fn press(c: &mut RetirementChooser, code: KeyCode) -> Action {
    c.key(key(code))
}
fn inventory() -> Inventory {
    Inventory {
        models: vec![
            ModelChoice {
                id: OLD.into(),
                class: PriceClass::Free,
            },
            ModelChoice {
                id: OLD2.into(),
                class: PriceClass::Free,
            },
            ModelChoice {
                id: NEW.into(),
                class: PriceClass::Free,
            },
            ModelChoice {
                id: PAID.into(),
                class: PriceClass::Premium,
            },
        ],
        replacements: [(OLD.into(), NEW.into()), (OLD2.into(), NEW.into())].into(),
        keep_unavailable: None,
        proof_budget_usd: Some(0.0),
        ..Inventory::default()
    }
}
struct SavedRoom {
    dir: tempfile::TempDir,
    config: Mutex<SquadConfig>,
    proofs: AtomicUsize,
    commits: AtomicUsize,
    fail_commit: bool,
    fail_proof: bool,
    wrong_proof: bool,
}
impl SavedRoom {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut config = SquadConfig::load_with_env(
            &LoadOptions {
                env_file: Some("/dev/null".into()),
                config_dir: None,
                working_dir: dir.path().into(),
                default_data_dir: dir.path().into(),
                data_dir: Some(dir.path().into()),
            },
            &BTreeMap::from([("OPENROUTER_API_KEY".into(), "sk-or-offline".into())]),
        )
        .unwrap();
        config.agents.truncate(3);
        for a in &mut config.agents {
            a.model = NEW.into();
        }
        config.agents[0].model = OLD.into();
        config.judge.model = NEW.into();
        let room = Self {
            dir,
            config: Mutex::new(config),
            proofs: AtomicUsize::new(0),
            commits: AtomicUsize::new(0),
            fail_commit: false,
            fail_proof: false,
            wrong_proof: false,
        };
        room.write(&room.config.lock().unwrap(), None);
        room
    }
    fn write(&self, config: &SquadConfig, proof: Option<&KeepProof>) {
        let members: Vec<_> = config
            .agents
            .iter()
            .map(|a| serde_json::json!({"nick":a.nick,"model":a.model,"effort":a.reasoning_effort}))
            .collect();
        let path = self.dir.path().join("session-roster.json");
        let mut keeps = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
            .and_then(|value| value.get("retired_keeps").cloned())
            .unwrap_or_else(|| serde_json::json!({}));
        if let Some(proof) = proof {
            keeps[&proof.model] = proof.receipt.clone().into();
        }
        let bytes = serde_json::to_vec(&serde_json::json!({"members":members,"judge":config.judge.model,"judge_effort":config.judge.reasoning_effort,"paid":config.agents.iter().any(|a| a.model == PAID) || config.judge.model == PAID,"retired_keeps":keeps})).unwrap();
        let pending = self.dir.path().join("roster.pending");
        std::fs::write(&pending, bytes).unwrap();
        std::fs::rename(pending, path).unwrap();
    }
    fn saved(&self) -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(self.dir.path().join("session-roster.json")).unwrap())
            .unwrap()
    }
    fn restored(&self) -> SquadConfig {
        // Same persisted fields required by the CLI's SavedRoster, with current
        // launch credentials/personas retained from the fixture configuration.
        #[derive(serde::Deserialize)]
        struct Member {
            nick: String,
            model: String,
            effort: Option<squad_protocol::config::ReasoningEffort>,
        }
        #[derive(serde::Deserialize)]
        struct Roster {
            members: Vec<Member>,
            judge: String,
            judge_effort: squad_protocol::config::ReasoningEffort,
            paid: bool,
        }
        let roster: Roster = serde_json::from_value(self.saved()).unwrap();
        let mut config = self.config.lock().unwrap().clone();
        let mut agents = Vec::new();
        for member in roster.members {
            let mut agent = config
                .agents
                .iter()
                .find(|a| a.nick.as_str() == member.nick)
                .unwrap()
                .clone();
            agent.model = member.model;
            agent.reasoning_effort = member.effort;
            agents.push(agent);
        }
        config.agents = agents;
        config.judge.model = roster.judge;
        config.judge.reasoning_effort = roster.judge_effort;
        assert_eq!(
            roster.paid,
            config.agents.iter().any(|a| a.model == PAID) || config.judge.model == PAID
        );
        config
    }
    fn chooser(&self, inventory: Inventory, minimum: usize) -> RetirementChooser {
        RetirementChooser::new(&self.config.lock().unwrap(), inventory, minimum)
    }
}
impl RetirementBackend for SavedRoom {
    fn inspect<'a>(&'a self, _: &'a SquadConfig) -> RoomFuture<'a, Result<Inventory, String>> {
        Box::pin(async move {
            let mut inventory = inventory();
            if let Some(keeps) = self.saved()["retired_keeps"].as_object() {
                for (id, receipt) in keeps {
                    if receipt == "accounted-offline-proof" {
                        inventory.approved_keeps.insert(id.clone());
                    }
                }
            }
            Ok(inventory)
        })
    }
    fn prove<'a>(
        &'a self,
        _: &'a SquadConfig,
        model: &'a str,
        max_usd: f64,
    ) -> RoomFuture<'a, Result<KeepProof, String>> {
        Box::pin(async move {
            assert_eq!(max_usd, 0.0);
            self.proofs.fetch_add(1, Ordering::SeqCst);
            if self.fail_proof {
                return Err("Proof failed; no authorization".into());
            }
            Ok(KeepProof {
                model: if self.wrong_proof {
                    NEW.into()
                } else {
                    model.into()
                },
                receipt: "accounted-offline-proof".into(),
            })
        })
    }
    fn commit<'a>(
        &'a self,
        config: &'a SquadConfig,
        proof: Option<&'a KeepProof>,
    ) -> RoomFuture<'a, Result<(), String>> {
        Box::pin(async move {
            if self.fail_commit {
                return Err("Roster is read-only".into());
            }
            if let Some(proof) = proof {
                assert_eq!(proof.model, OLD);
            }
            self.write(config, proof);
            *self.config.lock().unwrap() = config.clone();
            self.commits.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
    }
}
async fn confirm(c: &mut RetirementChooser, action: Action, backend: &SavedRoom) {
    let Action::Confirm(decision) = action else {
        panic!("expected confirmation, got {action:?}");
    };
    c.confirm(decision, backend).await.unwrap();
}
#[tokio::test]
async fn saved_roster_enter_swaps_and_does_not_ask_again() {
    let room = SavedRoom::new();
    let mut c = RetirementChooser::new(&room.restored(), inventory(), 2);
    let action = press(&mut c, KeyCode::Enter);
    confirm(&mut c, action, &room).await;
    assert!(c.complete());
    assert_eq!(room.saved()["members"][0]["model"], NEW);
    assert!(RetirementChooser::new(&room.restored(), inventory(), 2).complete());
    assert_eq!(room.proofs.load(Ordering::SeqCst), 0);
}
#[tokio::test]
async fn saved_roster_typeahead_can_explicitly_pick_another_price_class() {
    let room = SavedRoom::new();
    let mut c = room.chooser(inventory(), 2);
    press(&mut c, KeyCode::Char('2'));
    press(&mut c, KeyCode::Enter);
    for ch in "premium".chars() {
        press(&mut c, KeyCode::Char(ch));
    }
    // A costlier result is never the default. Enter returns without changing it.
    assert_eq!(press(&mut c, KeyCode::Enter), Action::None);
    assert_eq!(room.saved()["members"][0]["model"], OLD);
    press(&mut c, KeyCode::Char('2'));
    press(&mut c, KeyCode::Enter);
    for ch in "premium".chars() {
        press(&mut c, KeyCode::Char(ch));
    }
    press(&mut c, KeyCode::Down);
    let action = press(&mut c, KeyCode::Enter);
    confirm(&mut c, action, &room).await;
    assert_eq!(room.saved()["members"][0]["model"], PAID);
}
#[tokio::test]
async fn saved_roster_removal_requires_enough_seats_and_persists() {
    let room = SavedRoom::new();
    let mut c = room.chooser(inventory(), 2);
    press(&mut c, KeyCode::Char('3'));
    let action = press(&mut c, KeyCode::Enter);
    confirm(&mut c, action, &room).await;
    assert_eq!(room.saved()["members"].as_array().unwrap().len(), 2);
    assert!(RetirementChooser::new(&room.restored(), inventory(), 2).complete());
}
#[test]
fn unavailable_removal_and_judge_removal_never_confirm() {
    let room = SavedRoom::new();
    let mut c = room.chooser(inventory(), 3);
    press(&mut c, KeyCode::Char('3'));
    assert_eq!(press(&mut c, KeyCode::Enter), Action::None);
    assert!(plain_text(&screen(&c, 80, 24)).contains("this mode needs 3 seats"));
    room.config.lock().unwrap().judge.model = OLD.into();
    let mut c = room.chooser(inventory(), 1);
    press(&mut c, KeyCode::Char('3'));
    assert_eq!(press(&mut c, KeyCode::Enter), Action::None);
    assert!(plain_text(&screen(&c, 80, 24)).contains("the judge is required"));
}
#[tokio::test]
async fn keep_requires_separate_explicit_proof_and_durable_authorization() {
    let room = SavedRoom::new();
    let mut c = room.chooser(inventory(), 2);
    assert!(c.confirm(Decision::Keep, &room).await.is_err());
    press(&mut c, KeyCode::Char('4'));
    press(&mut c, KeyCode::Enter);
    // Default is Back, not a proof request.
    assert_eq!(press(&mut c, KeyCode::Enter), Action::None);
    assert_eq!(room.proofs.load(Ordering::SeqCst), 0);
    press(&mut c, KeyCode::Char('4'));
    press(&mut c, KeyCode::Enter);
    press(&mut c, KeyCode::Down);
    let action = press(&mut c, KeyCode::Enter);
    confirm(&mut c, action, &room).await;
    assert_eq!(room.proofs.load(Ordering::SeqCst), 1);
    assert_eq!(room.saved()["members"][0]["model"], OLD);
    assert_eq!(
        room.saved()["retired_keeps"][OLD],
        "accounted-offline-proof"
    );
    let config = room.config.lock().unwrap().clone();
    let inv = room.inspect(&config).await.unwrap();
    assert!(RetirementChooser::new(&room.restored(), inv, 2).complete());
}
#[tokio::test]
async fn failed_proof_or_wrong_receipt_cannot_keep_or_save() {
    for wrong in [false, true] {
        let mut room = SavedRoom::new();
        room.fail_proof = !wrong;
        room.wrong_proof = wrong;
        let before = room.saved();
        let mut c = room.chooser(inventory(), 2);
        press(&mut c, KeyCode::Char('4'));
        press(&mut c, KeyCode::Enter);
        press(&mut c, KeyCode::Down);
        assert!(c.confirm(Decision::Keep, &room).await.is_err());
        assert!(!c.complete());
        assert_eq!(room.saved(), before);
        assert_eq!(room.commits.load(Ordering::SeqCst), 0);
    }
}
#[tokio::test]
async fn alias_target_is_disclosed_and_replaced_in_saved_binding() {
    let room = SavedRoom::new();
    room.config.lock().unwrap().agents[0].model = "vendor/alias".into();
    let mut inv = inventory();
    inv.aliases.insert("vendor/alias".into(), OLD.into());
    let mut c = room.chooser(inv.clone(), 2);
    let text = screen(&c, 80, 24);
    assert!(text.contains("vendor/alias"));
    assert!(text.contains(OLD));
    let action = press(&mut c, KeyCode::Enter);
    confirm(&mut c, action, &room).await;
    assert_eq!(room.saved()["members"][0]["model"], NEW);
    assert!(RetirementChooser::new(&room.restored(), inv, 2).complete());
}
#[test]
fn costlier_replacement_enter_never_turns_free_into_paid() {
    let room = SavedRoom::new();
    let mut inv = inventory();
    inv.replacements.insert(OLD.into(), PAID.into());
    let mut c = room.chooser(inv, 2);
    let text = screen(&c, 80, 24);
    assert!(text.contains("[Premium]"));
    assert!(text.contains("Not recommended"));
    assert_eq!(press(&mut c, KeyCode::Enter), Action::None);
    assert_eq!(
        press(&mut c, KeyCode::Enter),
        Action::Confirm(Decision::Replace(NEW.into()))
    );
    assert_eq!(room.saved()["members"][0]["model"], OLD);
}
#[tokio::test]
async fn two_retired_models_save_one_at_a_time_and_disclose_partial_exit() {
    let room = SavedRoom::new();
    room.config.lock().unwrap().agents[1].model = OLD2.into();
    let mut c = room.chooser(inventory(), 2);
    assert!(screen(&c, 80, 24).contains("1 of 2"));
    let action = press(&mut c, KeyCode::Enter);
    confirm(&mut c, action, &room).await;
    let text = screen(&c, 80, 24);
    assert!(text.contains("2 of 2"));
    assert!(text.contains("1 confirmed choice(s) already saved"));
    assert_eq!(press(&mut c, KeyCode::Esc), Action::Cancel);
    assert_eq!(room.saved()["members"][0]["model"], NEW);
    assert_eq!(room.saved()["members"][1]["model"], OLD2);
    let mut resumed = room.chooser(inventory(), 2);
    assert!(screen(&resumed, 80, 24).contains("1 of 1"));
    let action = press(&mut resumed, KeyCode::Enter);
    confirm(&mut resumed, action, &room).await;
    assert!(RetirementChooser::new(&room.restored(), inventory(), 2).complete());
}
#[tokio::test]
async fn failed_save_and_escape_leave_roster_unchanged() {
    let mut room = SavedRoom::new();
    room.fail_commit = true;
    let before = room.saved();
    let mut c = room.chooser(inventory(), 2);
    assert!(
        c.confirm(Decision::Replace(NEW.into()), &room)
            .await
            .is_err()
    );
    assert_eq!(c.config().agents[0].model, OLD);
    assert_eq!(room.saved(), before);
    assert_eq!(press(&mut c, KeyCode::Esc), Action::Cancel);
    assert_eq!(room.proofs.load(Ordering::SeqCst), 0);
}
#[test]
fn no_suggestion_unknown_price_and_unavailable_keep_have_safe_defaults() {
    let room = SavedRoom::new();
    let mut inv = inventory();
    inv.replacements.clear();
    inv.models.retain(|m| m.id != OLD && m.id != NEW);
    inv.keep_unavailable = Some("provider no longer lists this model".into());
    let mut c = room.chooser(inv, 2);
    press(&mut c, KeyCode::Char('4'));
    assert_eq!(press(&mut c, KeyCode::Enter), Action::None);
    press(&mut c, KeyCode::Char('2'));
    press(&mut c, KeyCode::Enter);
    assert_eq!(press(&mut c, KeyCode::Enter), Action::None);
    assert_eq!(room.proofs.load(Ordering::SeqCst), 0);
}
#[test]
fn missing_member_and_judge_preselect_replacement_without_enabling_keep() {
    const MISSING: &str = "fixture/absent";
    let room = SavedRoom::new();
    let mut config = room.config.lock().unwrap().clone();
    config.agents[0].model = MISSING.into();
    config.judge.model = MISSING.into();
    let mut inv = inventory();
    inv.unavailable_models.insert(MISSING.into());
    let mut chooser = RetirementChooser::new(&config, inv, 2);
    let frame = plain_text(&screen(&chooser, 100, 28));
    assert!(frame.contains("Unavailable model · 1 of 1"), "{frame}");
    assert!(
        frame.contains("Pick another model (type to filter) [recommended]"),
        "{frame}"
    );
    assert!(frame.contains("Keep — unavailable"), "{frame}");
    assert_eq!(press(&mut chooser, KeyCode::Enter), Action::None);
    assert!(plain_text(&screen(&chooser, 100, 28)).contains("Pick another model · Filter:"));
    assert_eq!(press(&mut chooser, KeyCode::Esc), Action::None);
    assert_eq!(press(&mut chooser, KeyCode::Esc), Action::Cancel);
    assert_eq!(room.proofs.load(Ordering::SeqCst), 0);
    assert_eq!(room.commits.load(Ordering::SeqCst), 0);
}

fn plain_text(frame: &str) -> String {
    frame
        .replace('│', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn screen(c: &RetirementChooser, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|f| c.render(f.area(), f.buffer_mut()))
        .unwrap();
    let buffer = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
#[test]
fn monochrome_snapshots_at_reviewed_sizes_mark_selected_and_recommended() {
    let room = SavedRoom::new();
    for (width, height) in [(80, 24), (120, 36), (140, 42)] {
        let mut c = room.chooser(inventory(), 3);
        insta::assert_snapshot!(
            format!("retirement_choices_{width}x{height}"),
            screen(&c, width, height)
        );
        press(&mut c, KeyCode::Down);
        let text = screen(&c, width, height);
        assert!(text.contains("> selected 2."));
        assert!(text.contains("[recommended]"));
        insta::assert_snapshot!(format!("retirement_selected_{width}x{height}"), text);
        press(&mut c, KeyCode::Enter);
        insta::assert_snapshot!(
            format!("retirement_typeahead_{width}x{height}"),
            screen(&c, width, height)
        );
        press(&mut c, KeyCode::Esc);
        press(&mut c, KeyCode::Char('4'));
        press(&mut c, KeyCode::Enter);
        insta::assert_snapshot!(
            format!("retirement_proof_{width}x{height}"),
            screen(&c, width, height)
        );
        let mut inv = inventory();
        inv.replacements.insert(OLD.into(), PAID.into());
        let c = room.chooser(inv, 2);
        insta::assert_snapshot!(
            format!("retirement_costlier_{width}x{height}"),
            screen(&c, width, height)
        );
    }
}

fn input_events(
    codes: &[KeyCode],
) -> (
    tokio::sync::mpsc::Sender<std::io::Result<crossterm::event::Event>>,
    tokio::sync::mpsc::Receiver<std::io::Result<crossterm::event::Event>>,
) {
    let (sender, receiver) = tokio::sync::mpsc::channel(codes.len().max(1));
    for code in codes {
        sender
            .try_send(Ok(crossterm::event::Event::Key(key(*code))))
            .unwrap();
    }
    (sender, receiver)
}
#[tokio::test]
async fn terminal_runner_applies_replacement_removal_and_cancel_before_room_open() {
    for (codes, count, ready) in [
        (vec![KeyCode::Enter], 3, true),
        (vec![KeyCode::Char('3'), KeyCode::Enter], 2, true),
        (vec![KeyCode::Esc], 3, false),
    ] {
        let room = SavedRoom::new();
        let mut config = room.config.lock().unwrap().clone();
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let (_sender, mut input) = input_events(&codes);
        let result = review(&mut config, &room, 2, &mut terminal, &mut input)
            .await
            .unwrap();
        assert_eq!(
            result,
            if ready {
                Outcome::Ready
            } else {
                Outcome::Cancelled
            }
        );
        assert_eq!(config.agents.len(), count);
        assert_eq!(config.agents[0].model, if ready { NEW } else { OLD });
        assert_eq!(room.proofs.load(Ordering::SeqCst), 0);
    }
}
struct GatedBackend {
    room: SavedRoom,
    started: tokio::sync::Notify,
    finish: tokio::sync::Notify,
    settled: std::sync::atomic::AtomicBool,
}
impl RetirementBackend for GatedBackend {
    fn inspect<'a>(&'a self, config: &'a SquadConfig) -> RoomFuture<'a, Result<Inventory, String>> {
        self.room.inspect(config)
    }
    fn prove<'a>(
        &'a self,
        config: &'a SquadConfig,
        model: &'a str,
        max_usd: f64,
    ) -> RoomFuture<'a, Result<KeepProof, String>> {
        Box::pin(async move {
            self.started.notify_one();
            self.finish.notified().await;
            let proof = self.room.prove(config, model, max_usd).await;
            self.settled.store(true, Ordering::SeqCst);
            proof
        })
    }
    fn commit<'a>(
        &'a self,
        config: &'a SquadConfig,
        proof: Option<&'a KeepProof>,
    ) -> RoomFuture<'a, Result<(), String>> {
        self.room.commit(config, proof)
    }
}
#[tokio::test]
async fn escape_during_proof_finishes_accounting_without_authorizing_or_saving_keep() {
    let backend = GatedBackend {
        room: SavedRoom::new(),
        started: Default::default(),
        finish: Default::default(),
        settled: false.into(),
    };
    let mut config = backend.room.config.lock().unwrap().clone();
    let before = backend.room.saved();
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    let (sender, mut input) = tokio::sync::mpsc::channel(16);
    for code in [
        KeyCode::Char('4'),
        KeyCode::Enter,
        KeyCode::Down,
        KeyCode::Enter,
    ] {
        sender
            .send(Ok(crossterm::event::Event::Key(key(code))))
            .await
            .unwrap();
    }
    let script = async {
        backend.started.notified().await;
        sender
            .send(Ok(crossterm::event::Event::Key(key(KeyCode::Esc))))
            .await
            .unwrap();
        // Let the visible busy screen receive Esc while proof is still pending.
        tokio::time::sleep(std::time::Duration::from_millis(75)).await;
        backend.finish.notify_one();
    };
    let (result, ()) = tokio::time::timeout(std::time::Duration::from_secs(5), async {
        tokio::join!(
            review(&mut config, &backend, 2, &mut terminal, &mut input),
            script
        )
    })
    .await
    .expect("proof cancellation journey did not finish");
    assert_eq!(result.unwrap(), Outcome::Cancelled);
    assert!(backend.settled.load(Ordering::SeqCst));
    assert_eq!(backend.room.commits.load(Ordering::SeqCst), 0);
    assert_eq!(backend.room.saved(), before);
    assert_eq!(config.agents[0].model, OLD);
}
#[test]
fn held_enter_and_release_cannot_confirm_a_choice() {
    let room = SavedRoom::new();
    let mut c = room.chooser(inventory(), 2);
    for kind in [
        crossterm::event::KeyEventKind::Repeat,
        crossterm::event::KeyEventKind::Release,
    ] {
        let mut key = key(KeyCode::Enter);
        key.kind = kind;
        assert_eq!(c.key(key), Action::None);
    }
    assert!(!c.complete());
}

#[test]
fn price_matrix_defaults_only_to_known_same_or_cheaper_classes() {
    let room = SavedRoom::new();
    let classes = [
        PriceClass::Free,
        PriceClass::Cheap,
        PriceClass::Mid,
        PriceClass::Premium,
        PriceClass::Unknown,
    ];
    for old in classes {
        for replacement in classes {
            let mut inv = inventory();
            inv.models.iter_mut().find(|m| m.id == OLD).unwrap().class = old;
            inv.models.iter_mut().find(|m| m.id == NEW).unwrap().class = replacement;
            let mut c = room.chooser(inv, 2);
            let expected = if old != PriceClass::Unknown
                && replacement != PriceClass::Unknown
                && replacement <= old
            {
                Action::Confirm(Decision::Replace(NEW.into()))
            } else {
                Action::None
            };
            assert_eq!(
                press(&mut c, KeyCode::Enter),
                expected,
                "{old:?} -> {replacement:?}"
            );
        }
    }
}
#[tokio::test]
async fn removal_availability_is_recomputed_after_each_saved_choice() {
    let room = SavedRoom::new();
    room.config.lock().unwrap().agents[1].model = OLD2.into();
    let mut c = room.chooser(inventory(), 2);
    press(&mut c, KeyCode::Char('3'));
    let action = press(&mut c, KeyCode::Enter);
    confirm(&mut c, action, &room).await;
    press(&mut c, KeyCode::Char('3'));
    assert_eq!(press(&mut c, KeyCode::Enter), Action::None);
    assert!(screen(&c, 80, 24).contains("only 1 would remain"));
    assert_eq!(room.saved()["members"].as_array().unwrap().len(), 2);
}
#[tokio::test]
async fn one_retired_identity_shared_by_alias_member_and_judge_has_one_review() {
    let room = SavedRoom::new();
    {
        let mut config = room.config.lock().unwrap();
        config.agents[1].model = "~alias".into();
        config.judge.model = OLD.into();
    }
    let mut inv = inventory();
    inv.aliases.insert("~alias".into(), OLD.into());
    let mut c = room.chooser(inv, 2);
    assert!(screen(&c, 80, 24).contains("1 of 1"));
    let action = press(&mut c, KeyCode::Enter);
    confirm(&mut c, action, &room).await;
    assert_eq!(c.config().agents[0].model, NEW);
    assert_eq!(c.config().agents[1].model, NEW);
    assert_eq!(c.config().judge.model, NEW);
    assert!(c.complete());
}
#[test]
fn long_model_lists_preserve_selected_text_and_the_escape_instructions() {
    let room = SavedRoom::new();
    let mut inv = inventory();
    for n in 0..100 {
        inv.models.push(ModelChoice {
            id: format!("vendor/{n:03}-{}", "long-model-name-".repeat(5)),
            class: PriceClass::Free,
        });
    }
    let mut c = room.chooser(inv, 2);
    press(&mut c, KeyCode::Char('2'));
    press(&mut c, KeyCode::Enter);
    for _ in 0..90 {
        press(&mut c, KeyCode::Down);
    }
    for (width, height) in [(80, 24), (140, 42), (40, 24), (1, 1)] {
        let text = screen(&c, width, height);
        if width >= 80 {
            assert!(text.contains("> selected"));
            assert!(text.contains("Esc goes back"));
        }
    }
}
#[test]
fn invalid_or_missing_proof_budgets_disable_keep_before_any_call() {
    let room = SavedRoom::new();
    for budget in [None, Some(f64::NAN), Some(f64::INFINITY), Some(-0.1)] {
        let mut inv = inventory();
        inv.proof_budget_usd = budget;
        let mut c = room.chooser(inv, 2);
        press(&mut c, KeyCode::Char('4'));
        assert_eq!(press(&mut c, KeyCode::Enter), Action::None);
        assert!(screen(&c, 80, 24).contains("unavailable"));
    }
    assert_eq!(room.proofs.load(Ordering::SeqCst), 0);
}

struct Navigation {
    backend: std::sync::Arc<SavedRoom>,
    opened: AtomicUsize,
    unreviewed: AtomicUsize,
}
impl squad_tui::session_picker::SessionNavigation for Navigation {
    fn list(&self) -> Result<Vec<squad_tui::session_picker::SessionEntry>, String> {
        Ok(Vec::new())
    }
    fn open(&self, _: &str) -> RoomFuture<'_, squad_tui::session_picker::OpenSession> {
        self.unreviewed.fetch_add(1, Ordering::SeqCst);
        Box::pin(async { Err("Must review before opening".into()) })
    }
    fn retirement_review<'a>(
        &'a self,
        _: &'a str,
    ) -> RoomFuture<'a, Result<Option<PreparedRetirement>, String>> {
        Box::pin(async move {
            Ok(Some(PreparedRetirement {
                config: self.backend.config.lock().unwrap().clone(),
                backend: self.backend.clone(),
                minimum_seats: 2,
            }))
        })
    }
    fn open_reviewed<'a>(
        &'a self,
        _: &'a str,
        config: SquadConfig,
    ) -> RoomFuture<'a, squad_tui::session_picker::OpenSession> {
        Box::pin(async move {
            assert!(
                config
                    .agents
                    .iter()
                    .all(|a| a.model != OLD && a.model != OLD2)
            );
            assert!(self.backend.commits.load(Ordering::SeqCst) > 0);
            self.opened.fetch_add(1, Ordering::SeqCst);
            Ok((
                config,
                std::sync::Arc::new(squad_tui::session::FakeRoom::new())
                    as std::sync::Arc<dyn squad_tui::session::RoomPort>,
            ))
        })
    }
}
#[tokio::test]
async fn opening_saved_room_reviews_and_saves_before_opening_exact_roster() {
    let nav = Navigation {
        backend: std::sync::Arc::new(SavedRoom::new()),
        opened: AtomicUsize::new(0),
        unreviewed: AtomicUsize::new(0),
    };
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    let (_sender, mut input) = input_events(&[KeyCode::Enter]);
    let (config, _) = open_session(&nav, "destination", &mut terminal, &mut input)
        .await
        .unwrap();
    assert_eq!(config.agents[0].model, NEW);
    assert_eq!(nav.opened.load(Ordering::SeqCst), 1);
    assert_eq!(nav.unreviewed.load(Ordering::SeqCst), 0);
}
#[tokio::test]
async fn cancelling_saved_room_review_never_opens_or_mutates_the_destination() {
    let nav = Navigation {
        backend: std::sync::Arc::new(SavedRoom::new()),
        opened: AtomicUsize::new(0),
        unreviewed: AtomicUsize::new(0),
    };
    let before = nav.backend.saved();
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    let (_sender, mut input) = input_events(&[KeyCode::Esc]);
    let error = open_session(&nav, "destination", &mut terminal, &mut input)
        .await
        .err()
        .unwrap();
    assert!(error.contains("Current room and draft stay open"));
    assert_eq!(nav.opened.load(Ordering::SeqCst), 0);
    assert_eq!(nav.unreviewed.load(Ordering::SeqCst), 0);
    assert_eq!(nav.backend.saved(), before);
}

#[tokio::test]
async fn retired_or_alias_candidates_cannot_be_selected_as_replacements() {
    let room = SavedRoom::new();
    let mut inv = inventory();
    inv.models.push(ModelChoice {
        id: "~alias".into(),
        class: PriceClass::Free,
    });
    inv.aliases.insert("~alias".into(), OLD2.into());
    let mut c = room.chooser(inv, 2);
    for id in [OLD, OLD2, "~alias", "missing/model"] {
        assert!(
            c.confirm(Decision::Replace(id.into()), &room)
                .await
                .is_err()
        );
    }
    assert_eq!(room.commits.load(Ordering::SeqCst), 0);
    assert_eq!(room.proofs.load(Ordering::SeqCst), 0);
}
#[tokio::test]
async fn retired_judge_replacement_preserves_member_roster() {
    let room = SavedRoom::new();
    {
        let mut config = room.config.lock().unwrap();
        config.agents[0].model = NEW.into();
        config.judge.model = OLD.into();
    }
    let before = room.config.lock().unwrap().agents.clone();
    let mut c = room.chooser(inventory(), 2);
    let action = press(&mut c, KeyCode::Enter);
    confirm(&mut c, action, &room).await;
    assert_eq!(c.config().agents, before);
    assert_eq!(c.config().judge.model, NEW);
}
#[tokio::test]
async fn alias_and_partial_progress_snapshots_at_both_reviewed_sizes() {
    for (width, height) in [(80, 24), (120, 36), (140, 42)] {
        let room = SavedRoom::new();
        {
            let mut config = room.config.lock().unwrap();
            config.agents[0].model = "~saved-alias".into();
            config.agents[1].model = OLD2.into();
            config.agents[2].model = "openrouter/free".into();
        }
        let mut inv = inventory();
        inv.models.push(ModelChoice {
            id: "openrouter/free".into(),
            class: PriceClass::Free,
        });
        inv.aliases.insert("~saved-alias".into(), OLD.into());
        let mut c = room.chooser(inv, 2);
        insta::assert_snapshot!(
            format!("retirement_alias_{width}x{height}"),
            screen(&c, width, height)
        );
        let action = press(&mut c, KeyCode::Enter);
        confirm(&mut c, action, &room).await;
        insta::assert_snapshot!(
            format!("retirement_partial_{width}x{height}"),
            screen(&c, width, height)
        );
    }
}

#[tokio::test]
async fn escape_ready_with_proof_result_takes_priority_before_saving() {
    for _ in 0..32 {
        let backend = GatedBackend {
            room: SavedRoom::new(),
            started: Default::default(),
            finish: Default::default(),
            settled: false.into(),
        };
        let mut config = backend.room.restored();
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let (sender, mut input) = tokio::sync::mpsc::channel(16);
        for code in [
            KeyCode::Char('4'),
            KeyCode::Enter,
            KeyCode::Down,
            KeyCode::Enter,
        ] {
            sender
                .send(Ok(crossterm::event::Event::Key(key(code))))
                .await
                .unwrap();
        }
        let simultaneous = async {
            backend.started.notified().await;
            sender
                .send(Ok(crossterm::event::Event::Key(key(KeyCode::Esc))))
                .await
                .unwrap();
            backend.finish.notify_one();
        };
        let (result, ()) = tokio::time::timeout(std::time::Duration::from_secs(5), async {
            tokio::join!(
                review(&mut config, &backend, 2, &mut terminal, &mut input),
                simultaneous
            )
        })
        .await
        .expect("simultaneous proof/cancellation journey did not finish");
        assert_eq!(result.unwrap(), Outcome::Cancelled);
        assert!(backend.settled.load(Ordering::SeqCst));
        assert_eq!(backend.room.commits.load(Ordering::SeqCst), 0);
        assert_eq!(config.agents[0].model, OLD);
    }
}

#[tokio::test]
async fn shared_model_removal_names_every_affected_seat_before_confirming() {
    let room = SavedRoom::new();
    room.config.lock().unwrap().agents[1].model = OLD.into();
    let names: Vec<_> = room.config.lock().unwrap().agents[..2]
        .iter()
        .map(|a| a.nick.to_string())
        .collect();
    let mut c = room.chooser(inventory(), 1);
    let text = screen(&c, 80, 24);
    assert!(text.contains("Continue without 2 seats"));
    for name in names {
        assert!(text.contains(&name));
    }
    press(&mut c, KeyCode::Char('3'));
    let action = press(&mut c, KeyCode::Enter);
    confirm(&mut c, action, &room).await;
    assert_eq!(c.config().agents.len(), 1);
    assert_eq!(room.saved()["members"].as_array().unwrap().len(), 1);
}
