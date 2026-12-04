#[path = "support/saved_followups.rs"]
mod saved_followups;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_core::ping::readiness::{Check, Readiness, VERSION};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    now_what::{Action, ResultPlan},
    save::SavedResult,
    session::LifecycleStatus,
};
use std::time::Duration;

fn fixture(dir: &std::path::Path) -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.configure_guidance(dir, None);
    app.session.snapshot.context.roster = ["bad", "a", "b"].map(|n| n.parse().unwrap()).into();
    app.session.snapshot.models = ["bad", "a", "b"].map(|n| serde_json::from_value(serde_json::json!({"nick":n,"requestedSlug":format!("fixture/{n}"),"resolvedSlug":format!("fixture/{n}"),"contextLength":1000000,"pricing":{"prompt":"0","completion":"0"},"resolvedAt":"2026-12-01T00:00:00Z"})).unwrap()).into();
    app.readiness_admission.checks.insert(
        "fixture/bad".into(),
        Check {
            status: Readiness::NotReady,
            reason: "Invalid ballot".into(),
            catalog_version: VERSION.into(),
            checked_at: 1,
        },
    );
    let path = dir.join("plan.md");
    std::fs::write(&path, "Bounded queue").unwrap();
    let mut result = ResultPlan {
        repeat: None,
        chain: None,
        id: ContestId::new(),
        kind: ContestKind::Tournament,
        question: "Design a queue".into(),
        rematch_prompt: "Design a queue".into(),
        rematch_command: None,
        plan: Some("Bounded queue".into()),
        action: None,
        champion: Some("bad".into()),
        members: vec!["bad".into(), "a".into(), "b".into()],
        saved: Some(SavedResult {
            path: path.clone(),
            markdown: "Bounded queue".into(),
            acknowledgement: "saved".into(),
        }),
        root: Some(path),
        findings: None,
        status: LifecycleStatus::Complete,
        error: None,
        can_save: true,
    };
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    app
}
fn press(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn recover(app: &mut App, mode: FollowupMode) {
    let source = SavedFollowup {
        mode,
        question: EventId::new(),
        plan: None,
        final_entries: vec![],
        findings: vec![],
        participants: ["bad", "a", "b"].map(|n| n.parse().unwrap()).into(),
        leader: Some("bad".parse().unwrap()),
        summary: true,
        prd_staged: false,
        prd_free_roster: false,
    };
    app.now_what.blocked_action = Some(if mode == FollowupMode::Patch {
        Action::Patch
    } else {
        Action::Prd
    });
    let mut error =
        squad_core::router::error(ErrorCode::CONTEXT_TOO_LARGE, "Use the checked summary");
    error.recovery = Some(RecoveryDecision {
        options: vec![
            RecoveryOption {
                key: "1".into(),
                label: "Use summary".into(),
                selected: true,
                action: RecoveryAction::Submit,
                draft: Some(serde_json::to_string(&source).unwrap()),
                entry_tokens: None,
            },
            RecoveryOption {
                key: "q".into(),
                label: "Back".into(),
                selected: false,
                action: RecoveryAction::Cancel,
                draft: None,
                entry_tokens: None,
            },
        ],
        details: serde_json::json!({"savedFollowup":true,"preStart":true}),
    });
    app.session.error_payload = Some(error);
    let size = app.viewport_size;
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.width, size.height))
            .unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(app, frame, Duration::ZERO))
        .unwrap();
    press(app, KeyCode::Char('1'));
}
#[test]
fn saved_recovery_uses_shared_readiness_and_tracks_patch_reply() {
    for mode in [FollowupMode::Patch, FollowupMode::Prd] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = fixture(dir.path());
        recover(&mut app, mode);
        assert!(app.pending.is_none(), "recovery must pass readiness");
        assert!(app.readiness_admission.pending.is_some());
        press(&mut app, KeyCode::Char('r'));
        let Some(Request::FollowupStart { request_id, .. }) = app.pending else {
            panic!("run anyway submits")
        };
        assert!(app.awaiting_ack, "shared queue owns acknowledgement state");
        if mode == FollowupMode::Patch {
            assert_eq!(
                app.now_what.pending_reply,
                Some((request_id.to_string().parse().unwrap(), request_id))
            );
        }
    }
}
#[test]
fn cancelled_readiness_clears_durable_followup_and_restores_result_choices() {
    for cancel in [
        KeyCode::Esc,
        KeyCode::Char('q'),
        KeyCode::Char('c'),
        KeyCode::Enter,
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = fixture(dir.path());
        let original = app.now_what.result.as_ref().unwrap().id;
        recover(&mut app, FollowupMode::Patch);
        app.readiness_admission.selected = 2;
        press(&mut app, cancel);
        assert!(app.pending.is_none());
        assert!(app.now_what.lineage.is_none());
        assert!(app.now_what.pending_reply.is_none());
        assert!(app.now_what.pending_request.is_none());
        assert!(
            app.now_what.menu.is_some(),
            "cancel returns to labelled result choices"
        );
        assert_eq!(app.now_what.result.as_ref().unwrap().id, original);
        let mut resumed = fixture(dir.path());
        resumed.configure_plan_chains(dir.path());
        assert!(resumed.now_what.pending_request.is_none());
        assert!(resumed.now_what.pending_reply.is_none());
        assert!(resumed.now_what.lineage.is_none());
    }
}
