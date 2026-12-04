use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps, recovery, widgets::input::EditorAction};
use std::time::Duration;

fn app() -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.input
        .apply(EditorAction::Insert("Keep this newer draft".into()))
        .unwrap();
    let mut error = squad_core::router::error(
        ErrorCode::PROVIDER_TIMEOUT,
        "PRD finalizer: the result is unknown. Its possible cost stays counted. No automatic replacement will run.",
    );
    error.work_id = Some(WorkId::new());
    error.contest_id = Some(ContestId::new());
    error.recovery = Some(RecoveryDecision {
        options: vec![
            RecoveryOption {
                entry_tokens: None,
                key: "Enter".into(),
                label: "Keep saved results (recommended, $0 new spend)".into(),
                selected: true,
                action: RecoveryAction::Cancel,
                draft: None,
            },
            RecoveryOption {
                entry_tokens: None,
                key: "m".into(),
                label: "After Stop: choose models and review a fresh price".into(),
                selected: false,
                action: RecoveryAction::Models,
                draft: None,
            },
            RecoveryOption {
                entry_tokens: None,
                key: "s".into(),
                label: "Stop; keep answers and charges".into(),
                selected: false,
                action: RecoveryAction::Submit,
                draft: Some("/stop".into()),
            },
        ],
        details: serde_json::json!({"resultUnknown":true,"automaticResubmission":false}),
    });
    app.session.last_error = Some(error.text.to_string());
    app.session.error_payload = Some(error);
    app
}

#[test]
fn unknown_prd_result_has_visible_choices_and_enter_preserves_the_newer_draft() {
    for (width, height) in [(80, 24), (120, 36)] {
        let mut app = app();
        let choices =
            recovery::decision(&app).expect("a scoped unknown result must expose its choices");
        assert_eq!(choices.options.len(), 3);
        assert_eq!(choices.options.iter().filter(|o| o.selected).count(), 1);
        assert_eq!(
            choices.options.iter().find(|o| o.selected).unwrap().action,
            RecoveryAction::Cancel
        );
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
            .unwrap();
        let text = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        for phrase in ["unknown", "counted", "recommended", "Ctrl+C"] {
            assert!(text.contains(phrase), "{text}");
        }
        let draft = app.input.clone();
        let models = app.session.snapshot.models.clone();
        assert!(recovery::key(
            &mut app,
            &KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)
        ));
        assert!(app.pending.is_none());
        assert!(!app.picker_requested && !app.quit);
        assert_eq!(app.input.text(), draft.text());
        assert_eq!(app.input.cursor(), draft.cursor());
        assert_eq!(app.session.snapshot.models, models);
    }
}

#[test]
fn unknown_prd_model_choice_requires_stop_and_stop_never_retries() {
    let mut app = app();
    assert!(recovery::key(
        &mut app,
        &KeyEvent::new(KeyCode::Char('m'), KeyModifiers::NONE)
    ));
    assert!(app.pending.is_none() && !app.picker_requested);
    assert!(recovery::decision(&app).is_some());
    assert!(app.notice.as_deref().is_some_and(|s| s.contains("Stop")));
    assert!(recovery::key(
        &mut app,
        &KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE)
    ));
    assert!(
        matches!(app.pending, Some(Request::Stop { target: None, .. })),
        "the only queued action must be Stop, never a retry: {:?}",
        app.pending
    );
    assert!(!app.picker_requested);
}
