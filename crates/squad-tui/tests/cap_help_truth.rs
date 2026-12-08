//! F1 explains the session cap without claiming all funds have been spent.
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps, help::HelpContext};
use std::time::Duration;
fn key(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn draw(app: &mut App, size: (u16, u16)) -> String {
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(app, frame, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(size.0))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn normalize(screen: &str) -> String {
    screen
        .chars()
        .map(|ch| {
            if ('\u{2500}'..='\u{257f}').contains(&ch) {
                ' '
            } else {
                ch
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn cap_help(size: (u16, u16)) {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.screen = None;
    app.session.snapshot.daily_spend.spent_usd = 0.18;
    app.session.snapshot.daily_spend.reserved_usd = 2.;
    app.session.snapshot.daily_spend.limit_usd = 2.5;
    let mut error = squad_core::router::error(
        ErrorCode::DAILY_MAX_REACHED,
        squad_store::accounting::preview_refusal_with_held(
            0.34, 500_000, 2_500_000, 180_000, 2_000_000,
        ),
    );
    // Preserve the real protocol option shapes used by saved-followup budget
    // recovery: model change, explicit raised limit, and return to result.
    error.recovery = Some(RecoveryDecision {
        options: vec![
            RecoveryOption {
                entry_tokens: None,
                key: "1".into(),
                label: "Choose cheaper models; no current subset fits".into(),
                selected: true,
                action: RecoveryAction::Models,
                draft: None,
            },
            RecoveryOption {
                entry_tokens: None,
                key: "2".into(),
                label: "Raise this session limit to $2.68".into(),
                selected: false,
                action: RecoveryAction::RaiseLimit,
                draft: Some("2680000".into()),
            },
            RecoveryOption {
                entry_tokens: None,
                key: "Esc".into(),
                label: "Go back to the saved result".into(),
                selected: false,
                action: RecoveryAction::Cancel,
                draft: None,
            },
        ],
        details: serde_json::json!({"preStart":true,"budget":true,
            "likelyUsd":0.34,"reservedUsd":0.5,"remainingUsd":0.32}),
    });
    let frozen = error.clone();
    app.acknowledge(RequestResult::Rejected {
        request_id: EventId::new(),
        error,
    });
    assert_eq!(
        squad_tui::recovery::decision(&app),
        frozen.recovery.as_ref()
    );
    draw(&mut app, size);
    let public = app.session.error_payload.clone().unwrap();
    assert_eq!(public.code, frozen.code);
    assert_eq!(public.recovery, frozen.recovery);
    key(&mut app, KeyCode::F(1));
    assert_eq!(
        app.help.as_ref().unwrap().display_context(),
        HelpContext::Error
    );
    // Up/Down chooses topics. Tab returns an open index to the reader;
    // PgDn scrolls the visible explanation without changing its topic.
    if app.help.as_ref().unwrap().index_open || app.help.as_ref().unwrap().filtering {
        key(&mut app, KeyCode::Tab);
    }
    assert!(!app.help.as_ref().unwrap().index_open);
    let mut frames = Vec::new();
    for _ in 0..12 {
        frames.push(normalize(&draw(&mut app, size)));
        key(&mut app, KeyCode::PageDown);
        assert_eq!(
            app.help.as_ref().unwrap().display_context(),
            HelpContext::Error
        );
        assert!(!app.help.as_ref().unwrap().index_open);
    }
    let text = frames.join(" ");
    let evidence = frames
        .iter()
        .take(2)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n\n");
    assert!(
        text.contains("The selected step cannot fit the available session funds."),
        "{evidence}"
    );
    assert!(
        text.contains("Approval cannot bypass the session limit."),
        "{evidence}"
    );
    assert!(text.contains("Applies to this session only; resets each local calendar day. New sessions have separate ledgers."), "{evidence}");
    assert!(
        !text.contains("Approval cannot bypass the daily limit."),
        "{evidence}"
    );
    assert!(
        !text.contains("wait for the next daily reset"),
        "{evidence}"
    );
    for option in &frozen.recovery.as_ref().unwrap().options {
        assert!(
            text.contains(&option.label),
            "F1 lost a supplied option: {evidence}"
        );
    }
    assert!(
        text.contains("Enter / 1"),
        "supplied recommended option lost its selected key: {evidence}"
    );
    assert!(
        text.contains("Esc cancels and keeps the draft"),
        "F1 must name its way out: {evidence}"
    );
    key(&mut app, KeyCode::Esc);
    assert!(app.help.is_none());
    assert!(
        app.pending.is_none(),
        "reading or closing F1 must never choose a repair"
    );
    assert_eq!(
        app.session.error_payload.as_ref(),
        Some(&public),
        "help must preserve the refusal and every action"
    );
}
#[test]
fn cap_f1_truth_80x24() {
    cap_help((80, 24));
}
#[test]
fn cap_f1_truth_120x36() {
    cap_help((120, 36));
}
