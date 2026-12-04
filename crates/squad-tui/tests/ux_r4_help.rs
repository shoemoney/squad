use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, layout::Size};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    help::{self, HelpContext},
    widgets::help::HelpState,
};
use std::time::Duration;

fn app() -> App {
    App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap())
}
fn frame(h: &HelpState) -> String {
    let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
    t.draw(|f| squad_tui::widgets::help::render(h, f.area(), f.buffer_mut()))
        .unwrap();
    t.backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect()
}
#[test]
fn key_aliases_find_the_same_exact_topics() {
    for aliases in [
        ["Ctrl+L", "C-l", "ctrl l"],
        ["Ctrl+J", "C-j", " ctrl   j "],
        ["Alt+Up", "alt-up", "alt up"],
    ] {
        let mut h = HelpState::new(HelpContext::Composer);
        h.filter = aliases[0].into();
        let expected = h.topics();
        assert!(!expected.is_empty());
        for alias in aliases {
            h.filter = alias.into();
            assert_eq!(h.topics(), expected, "{alias}");
        }
    }
}
#[test]
fn slash_and_mode_names_are_whole_tokens() {
    let mut h = HelpState::new(HelpContext::Composer);
    for query in ["/answer", "/export", "$rank", "$bass_ackwards_prd"] {
        h.filter = query.into();
        assert!(!h.topics().is_empty(), "{query}");
        h.filter.push_str("garbage");
        assert!(h.topics().is_empty());
    }
    h.filter = "$ran".into();
    assert!(h.topics().is_empty(), "a mode prefix is not an exact mode");
}
#[test]
fn export_help_separates_target_from_destination_and_has_no_bare_export() {
    let t = help::topic(HelpContext::ExportPath);
    let copy = format!("{} {:?}", t.summary, t.tips);
    for phrase in [
        "Tab",
        "not writable",
        "no such contest",
        "wrong mode",
        "latest",
        "explicit ID",
        "before",
    ] {
        assert!(copy.contains(phrase), "missing {phrase}: {copy}");
    }
    for &ctx in HelpContext::ALL {
        for (command, description) in help::topic(ctx).commands {
            if command.starts_with("/export ") && *command != "/export room" {
                assert!(description.contains("latest"), "{ctx:?}: {description}");
            }
            assert_ne!(*command, "/export", "{ctx:?} must name an export target");
            if command.starts_with("/export ") {
                assert!(
                    squad_tui::validation::validate(
                        command,
                        &Default::default(),
                        &Default::default()
                    )
                    .is_ok(),
                    "{command}"
                );
            }
        }
    }
}
#[test]
fn confirmation_and_destination_put_next_step_before_reference() {
    for (ctx, action) in [
        (HelpContext::Confirm, "Press y"),
        (HelpContext::ExportPath, "Tab"),
    ] {
        let text = frame(&HelpState::new(ctx));
        assert!(
            text.find(action).unwrap() < text.find("/help:").unwrap(),
            "{text}"
        );
    }
}
#[test]
fn mouse_and_composer_only_palette_contracts_are_preserved() {
    let mut a = app();
    let p = squad_tui::palette::Palette::from_app(&a);
    for key in ["Mouse wheel", "Left click"] {
        assert!(
            !p.entries.iter().any(|e| e.key == key),
            "{key} must stay in help, not runnable keyboard actions"
        );
    }
    a.focus_input = false;
    let p = squad_tui::palette::Palette::from_app(&a);
    for key in ["Alt+Up", "Alt+Down", "Shift+Enter"] {
        let e = p.entries.iter().find(|e| e.key == key).unwrap();
        assert!(e.unavailable.is_some(), "{key}");
    }
}
#[test]
fn f1_failed_work_leads_with_recovery() {
    let mut a = app();
    a.session.error_payload = Some(serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR","text":"HTTP 500 fixture","retryable":true,"providerStatus":500})).unwrap());
    a.session.last_error = Some("HTTP 500 fixture".into());
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let h = a.help.unwrap();
    assert_eq!(h.context, HelpContext::Error);
    let text = frame(&h);
    assert!(
        text.find("Check model configuration").unwrap() < text.find("HTTP 500 fixture").unwrap()
    );
}

#[test]
fn f1_running_cost_and_human_tasks_precede_reference() {
    use squad_protocol::*;
    let mut a = app();
    a.session.snapshot.context.active_contest = Some(ContestState::Generic(GenericContestState {
        contest_id: ContestId::new(),
        kind: ContestKind::Survey,
        state_version: 1,
        status: Text::new("COLLECTING").unwrap(),
        step_id: None,
        artifact_event_ids: vec![],
        terminal_reason: None,
    }));
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let text = frame(a.help.as_ref().unwrap());
    assert!(text.find("/stop").unwrap() < text.find("Local keys").unwrap());
    a.help = None;
    a.session.snapshot.context.active_contest = None;
    a.session.snapshot.daily_spend.unknown_calls = 1;
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let text = frame(a.help.as_ref().unwrap());
    assert!(
        text.find("Wait for accounting").unwrap() < text.find("/help:").unwrap(),
        "{text}"
    );
    a.help = None;
    a.session.snapshot.daily_spend.unknown_calls = 0;
    a.session.snapshot.context.pending_human = Some(parser::PendingHuman {
        contest_id: ContestId::new(),
        kind: ContestKind::Debugging,
        state_version: 1,
        step_id: StepId::new(),
        prompt: "Which result did you observe?".into(),
        items: vec![],
        choices: vec![],
        outcome_labels: vec!["O1".into()],
        answers: Default::default(),
    });
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let text = frame(a.help.as_ref().unwrap());
    assert!(text.find("/answer O1").unwrap() < text.find("Local keys").unwrap());
    assert!(text.contains("/continue records an unknown"));
}

#[test]
fn export_error_f1_leads_with_the_correct_repair() {
    let mut a = app();
    a.export_path = Some(Default::default());
    a.export_error = Some("file already exists".into());
    a.export_alternative = Some("report-2.md".into());
    let h = HelpState::from_app(&a, HelpContext::ExportPath);
    assert!(h.notice.as_deref().unwrap().starts_with("Press Tab"));
    assert!(h.notice.as_deref().unwrap().contains("file already exists"));
    a.export_alternative = None;
    a.export_error = Some("permission denied".into());
    let h = HelpState::from_app(&a, HelpContext::ExportPath);
    assert!(
        h.notice
            .as_deref()
            .unwrap()
            .starts_with("Edit the destination")
    );
    assert!(h.notice.as_deref().unwrap().contains("permission denied"));
    a.export_path = None;
    a.session.last_error = Some("No such contest for export".into());
    let h = HelpState::from_app(&a, HelpContext::Error);
    assert!(
        h.notice
            .as_deref()
            .unwrap()
            .starts_with("Correct the export target")
    );
    assert!(!h.notice.as_deref().unwrap().contains("then t"));
}

#[test]
fn human_task_does_not_repeat_question_or_placeholder_reference() {
    use squad_protocol::*;
    let p = parser::PendingHuman {
        contest_id: ContestId::new(),
        kind: ContestKind::Debugging,
        state_version: 1,
        step_id: StepId::new(),
        prompt: "RUN THE TEST\nRead the resolver response".into(),
        items: vec![],
        choices: vec![],
        outcome_labels: vec!["O1".into()],
        answers: Default::default(),
    };
    let mut h = HelpState::new(HelpContext::HumanStep);
    h.notice = Some(HelpState::human_prompt(&p));
    let text = frame(&h);
    assert_eq!(text.matches("RUN THE TEST").count(), 1);
    assert!(!text.contains("<your observation or decision>"));
    assert!(text.contains("Read the resolver response"));
    assert!(text.contains("/answer O1"));
}

#[test]
fn f1_plan_confirmation_explains_authorization_before_reference() {
    use squad_protocol::*;
    let mut a = app();
    a.session
        .snapshot
        .preflights
        .push(PendingPreflight::Debate(DebatePreflight {
            judge_only: false,
            debate_id: ContestId::new(),
            plan_id: PlanId::new(),
            expires_at: "2026-11-30T00:00:00Z".parse().unwrap(),
            estimate: DebateEstimate {
                estimated_usd: 1.,
                reserved_usd: 1.,
                remaining_usd: 10.,
                model_calls: 2,
            },
            judge_model: None,
            warning: None,
            confirmation_required: true,
            debaters: [Nick::new("alice").unwrap(), Nick::new("bob").unwrap()],
            rounds: 1,
            judge_requested: false,
            opening_round_required: false,
        }));
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let h = a.help.as_ref().unwrap();
    assert_eq!(h.context, HelpContext::Confirm);
    let text = frame(h);
    let prose = text
        .replace('│', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        prose
            .find("Y explicitly approves")
            .expect("authorization choice")
            < prose.find("/help:").expect("command reference"),
        "{text}"
    );
    assert!(
        prose.contains(
            "Expected cost: $1.0000; upper bound: $1.0000; remaining daily budget: $10.0000."
        ),
        "{text}"
    );
    assert!(
        prose.contains(
            "Above it or with no allowance, Back (recommended): Enter / Esc / n / q goes back"
        ),
        "{text}"
    );
    assert_eq!(
        a.session.snapshot.preflights.len(),
        1,
        "F1 cannot authorize the plan"
    );
    assert!(a.pending.is_none());
}
