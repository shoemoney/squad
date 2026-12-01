//! No palette entry may send paid work or lose what the user typed, in any
//! context, whatever key the entry replays and whatever the terminal supports.
#[path = "support/saved_followups.rs"]
mod saved_followups;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::{
    DebateEstimate, DebateId, DebatePreflight, Nick, PendingPreflight, PlanId, Request,
};
use squad_tui::{
    app::App, fx::TerminalCaps, input_events::InputEvents, palette::Palette,
    widgets::input::EditorAction,
};
use std::time::Duration;

const DRAFT: &str = "@all explain X";

fn press(app: &mut App, code: KeyCode, mods: KeyModifiers) {
    app.handle(Event::Key(KeyEvent::new(code, mods)), Duration::ZERO);
}

fn base(kitty: bool, draft: &str) -> App {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    a.input_events = InputEvents { kitty };
    a.session.snapshot.context.roster = vec![Nick::new("claude").unwrap()];
    a.input
        .apply(EditorAction::Insert("an older submission".into()))
        .unwrap();
    a.input.accept_submission();
    if !draft.is_empty() {
        a.input.apply(EditorAction::Insert(draft.into())).unwrap();
    }
    a
}

fn pending_plan(a: &mut App) {
    a.session.snapshot.preflights = vec![PendingPreflight::Debate(DebatePreflight {
        judge_only: false,
        debate_id: DebateId::new(),
        plan_id: PlanId::new(),
        expires_at: std::time::SystemTime::now().into(),
        estimate: DebateEstimate {
            estimated_usd: 1.0,
            reserved_usd: 1.0,
            remaining_usd: 10.0,
            model_calls: 1,
        },
        judge_model: None,
        warning: None,
        confirmation_required: true,
        debaters: [Nick::new("a").unwrap(), Nick::new("b").unwrap()],
        rounds: 1,
        judge_requested: true,
        opening_round_required: true,
    })];
}

type Build = fn(bool) -> App;
fn contexts() -> Vec<(&'static str, Build)> {
    fn key(a: &mut App, code: KeyCode) {
        press(a, code, KeyModifiers::NONE);
    }
    vec![
        ("composer", |k| base(k, DRAFT)),
        ("transcript focused", |k| {
            let mut a = base(k, DRAFT);
            key(&mut a, KeyCode::F(6));
            a
        }),
        ("recalled entry with a stashed draft", |k| {
            let mut a = base(k, DRAFT);
            key(&mut a, KeyCode::Up);
            assert_eq!(a.input.text(), "an older submission");
            a
        }),
        ("pending plan", |k| {
            let mut a = base(k, DRAFT);
            pending_plan(&mut a);
            a
        }),
        ("participants panel", |k| {
            let mut a = base(k, DRAFT);
            key(&mut a, KeyCode::F(8));
            a
        }),
        ("debug panel", |k| {
            let mut a = base(k, DRAFT);
            key(&mut a, KeyCode::F(12));
            a
        }),
        ("search open", |k| {
            let mut a = base(k, DRAFT);
            press(&mut a, KeyCode::Char('f'), KeyModifiers::CONTROL);
            a
        }),
        ("help open", |k| {
            let mut a = base(k, DRAFT);
            key(&mut a, KeyCode::F(1));
            a
        }),
        ("export editor", |k| {
            let mut a = base(k, DRAFT);
            a.export_path = Some(squad_tui::widgets::input::InputState::new());
            a
        }),
        ("action menu", |k| {
            let mut a = base(k, DRAFT);
            a.action_menu = true;
            a
        }),
        ("transient overlay", |k| {
            let mut a = base(k, DRAFT);
            a.transient = Some("overlay".into());
            a
        }),
        ("request in flight", |k| {
            let mut a = base(k, DRAFT);
            a.awaiting_ack = true;
            a
        }),
        ("guided start", |k| {
            guided_context(k, squad_tui::guided::Screen::Start)
        }),
        ("guided Build door", |k| {
            guided_context(
                k,
                squad_tui::guided::Screen::Modes(squad_tui::guided::Door::Build),
            )
        }),
        ("guided Break door", |k| {
            guided_context(
                k,
                squad_tui::guided::Screen::Modes(squad_tui::guided::Door::Break),
            )
        }),
        ("guided input", |k| {
            guided_context(
                k,
                squad_tui::guided::Screen::Input(
                    squad_tui::guided::Door::Build,
                    "$tournament".into(),
                ),
            )
        }),
        ("guided participants", |k| {
            guided_context(
                k,
                squad_tui::guided::Screen::Participants(
                    squad_tui::guided::Door::Build,
                    "$tournament".into(),
                    "A plan".into(),
                ),
            )
        }),
        ("expert offer", |k| {
            guided_context(k, squad_tui::guided::Screen::Offer)
        }),
        ("result menu", |k| result_context(k, true)),
        ("expert result menu", |k| result_context(k, false)),
        ("empty composer", |k| base(k, "")),
    ]
}

fn guided_context(kitty: bool, screen: squad_tui::guided::Screen) -> App {
    let mut a = base(kitty, DRAFT);
    a.guided.screen = Some(screen);
    a
}
fn result_context(kitty: bool, guided: bool) -> App {
    use squad_tui::{
        now_what::Action,
        widgets::menu::{Menu, OptionRow},
    };
    let mut a = base(kitty, DRAFT);
    a.guided.enabled = guided;
    a.now_what.menu = Some(Menu::new(
        vec!["Now what?".into()],
        vec![
            OptionRow {
                key: 'b',
                label: "Blow it up".into(),
                compact_label: None,
                description: String::new(),
                price: Some("~$1".into()),
                action: Action::BlowUp,
            },
            OptionRow {
                key: 'q',
                label: "Leave with result".into(),
                compact_label: None,
                description: String::new(),
                price: None,
                action: Action::Leave,
            },
        ],
        1,
    ));
    a
}

fn free(request: &Request) -> bool {
    matches!(
        request,
        Request::Stop { .. }
            | Request::DebateCancel { .. }
            | Request::ContestCancel { .. }
            | Request::ContestStop { .. }
            | Request::ContestExpire { .. }
            | Request::Clear { .. }
            | Request::Who
            | Request::Help
            | Request::Configure { .. }
            | Request::SetVars { .. }
            | Request::Save { .. }
            | Request::Export { .. }
    )
}

/// Everything the user can still get back: composer text, the draft stashed
/// behind a recalled entry, and every history entry.
fn recoverable(a: &mut App) -> Vec<String> {
    let mut texts = vec![a.input.text().to_owned()];
    if a.input.history_position().is_some() {
        a.input.restore_draft();
        texts.push(a.input.text().to_owned());
    }
    for _ in 0..64 {
        a.input.apply(EditorAction::HistoryPrevious).unwrap();
        texts.push(a.input.text().to_owned());
        if a.input.history_position().is_some_and(|(at, _)| at == 1) {
            break;
        }
    }
    texts
}

/// Activate the entry the way a user does: open the palette, search for its
/// title, move to it and press Enter.
fn activate(a: &mut App, entry: &squad_tui::palette::Entry, all: &Palette) {
    press(a, KeyCode::Char('p'), KeyModifiers::CONTROL);
    assert!(a.palette.is_some(), "the palette opens");
    a.handle(Event::Paste(entry.title.clone()), Duration::ZERO);
    let at = {
        let palette = a.palette.as_ref().unwrap();
        palette
            .matches()
            .iter()
            .position(|i| {
                let candidate = &palette.entries[*i];
                candidate.title == entry.title && candidate.effect == entry.effect
            })
            .unwrap_or_else(|| panic!("{} is not reachable by its title", entry.title))
    };
    let _ = all;
    for _ in 0..at {
        press(a, KeyCode::Down, KeyModifiers::NONE);
    }
    press(a, KeyCode::Enter, KeyModifiers::NONE);
}

#[test]
fn no_palette_entry_sends_paid_work_or_loses_a_draft_in_any_context() {
    let mut failures = Vec::new();
    let mut activations = 0;
    for (context, build) in contexts() {
        for kitty in [false, true] {
            let probe = build(kitty);
            let draft = {
                let mut copy = build(kitty);
                recoverable(&mut copy)
                    .into_iter()
                    .find(|t| t == DRAFT)
                    .unwrap_or_default()
            };
            let all = Palette::from_app(&probe);
            for entry in &all.entries {
                if entry.title.contains("Exit") {
                    continue;
                }
                let mut a = build(kitty);
                activate(&mut a, entry, &all);
                activations += 1;
                let label = format!("{context} / kitty={kitty} / {:?}", entry.title);
                if let Some(request) = &a.pending
                    && !free(request)
                {
                    failures.push(format!("{label}: sent {request:?}"));
                }
                if !draft.is_empty() && !recoverable(&mut a).iter().any(|t| t.contains(&draft)) {
                    failures.push(format!("{label}: the draft is gone"));
                }
            }
        }
    }
    assert!(activations > 1000, "exercised {activations} activations");
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn session_navigation_without_a_host_is_unavailable_and_keeps_draft() {
    let mut app = base(false, DRAFT);
    let entry = Palette::from_app(&app)
        .entries
        .into_iter()
        .find(|entry| entry.title == "Sessions")
        .unwrap();
    assert!(entry.unavailable.is_some());
    assert!(app.run_palette_entry(&entry, Duration::ZERO).is_err());
    assert_eq!(app.input.text(), DRAFT);
    assert!(app.pending.is_none());
}

#[test]
fn result_palette_keeps_its_context_and_reopens_prd_confirmation_without_approval() {
    use squad_protocol::{ContestId, ContestKind};
    use squad_tui::now_what::{Action, ResultPlan};
    let mut a = base(false, DRAFT);
    let mut result = ResultPlan {
        repeat: None,
        chain: None,
        id: ContestId::new(),
        kind: ContestKind::Survey,
        question: "A bounded plan".into(),
        rematch_prompt: "A bounded plan".into(),
        rematch_command: None,
        plan: Some("Use a bounded queue".into()),
        action: None,
        champion: Some("claude".into()),
        members: vec!["claude".into()],
        saved: None,
        root: None,
        findings: None,
        status: squad_tui::session::LifecycleStatus::Complete,
        error: None,
        can_save: true,
    };
    saved_followups::attach(&mut a, &mut result);
    a.now_what.result = Some(result);
    a.rebuild_now_what();
    for _ in 0..2 {
        let all = Palette::from_app(&a);
        let entry = all
            .entries
            .iter()
            .find(|e| e.title == "Write or revise the PRD in a result menu")
            .unwrap();
        assert!(entry.unavailable.is_none());
        activate(&mut a, entry, &all);
        assert_eq!(a.now_what.confirmation, Some(Action::Prd));
        assert!(
            a.pending.is_none(),
            "opening a confirmation cannot approve provider work"
        );
        assert_eq!(a.input.text(), DRAFT);
        assert!(
            a.now_what
                .menu
                .as_ref()
                .unwrap()
                .title
                .iter()
                .any(|s| s.starts_with("Using:"))
        );
    }
}
