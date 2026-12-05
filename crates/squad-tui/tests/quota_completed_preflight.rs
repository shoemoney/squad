//! Regression for quota-lifecycle captures of 4b6730e4 (80x24 and 120x36).
//! The supplied artifacts contain screens and structural review state, not an
//! event journal. This typed reconstruction preserves their observed shape:
//! free Decide admission, automatic confirmation, committed matrix, Complete,
//! and a restored snapshot still carrying the resolved admission row.
#[expect(
    dead_code,
    reason = "This journey uses quota exhaustion, not paid quotes."
)]
#[path = "support/quota_fixture.rs"]
mod quota_fixture;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    now_what::ResultPlan,
    save::SavedResult,
    session::{LifecycleStatus, RoomSnapshot},
};
use std::{
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

fn committed(seq: i64, content: EnvelopePayload) -> CommittedEnvelope {
    let now = "2026-12-04T00:00:00Z".parse().unwrap();
    CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
            causation_id: None,
            sender: Actor::System,
            recipients: vec![Recipient::Me],
            created_at: now,
        },
        commit: CommitFields {
            seq: Cursor::new(seq).unwrap(),
            accepted_at: now,
            commit_index: 0,
            commit_size: 1,
        },
        content,
    }
}
fn draw(app: &mut App, terminal: &mut Terminal<TestBackend>) -> String {
    terminal
        .draw(|frame| squad_tui::ui::render(app, frame, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(terminal.size().unwrap().width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
async fn completed_quota_result(size: (u16, u16)) {
    let owner = ContestId::new();
    let plan = ContestPreflight {
        contest_id: owner,
        kind: ContestKind::Decide,
        plan_id: PlanId::new(),
        expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: 0.,
            reserved_usd: 0.,
            remaining_usd: 200.,
            model_calls: 8,
        },
        participants: ["member0", "member1", "member2"]
            .map(|nick| nick.parse().unwrap())
            .into(),
        confirmation_required: false,
        warning: None,
        settings: serde_json::json!({"reservedAttempts":18}),
    };
    let matrix = serde_json::json!({
        "cells":[
            {"optionId":"Build","criterionId":"Cost","median":8.0,"contested":false},
            {"optionId":"Buy","criterionId":"Cost","median":5.0,"contested":false}],
        "ranking":[{"optionId":"Build","total":8.0},{"optionId":"Buy","total":5.0}],
        "margin":3.0,"winner":"Build","leaveOneOut":[],"flips":[],
        "robust":true,"memberSupport":3
    });
    let artifact = ContestArtifact {
        contest_id: owner,
        step_id: StepId::new(),
        kind: Some(ContestKind::Decide),
        round: Some(0),
        actor: Some(Actor::System),
        audience: Some(ArtifactAudience::Human),
        body: Some(matrix.clone()),
        artifact_kind: "decide.matrix".parse().unwrap(),
        work_id: None,
        source_refs: vec![],
        data: matrix,
    };
    let report: squad_protocol::decide::DecideReport = serde_json::from_value(serde_json::json!({
        "proposers":{"P1":"member0","P2":"member1","P3":"member2"},
        "options":[
            {"optionId":"Build","name":"Build","description":"Build in house."},
            {"optionId":"Buy","name":"Buy","description":"Buy a service."}],
        "rubric":{"kept":[{"criterion":{"criterionId":"Cost","name":"Cost",
            "definition":"Cost to deliver the service.","sources":[{"memberLabel":"P1","localId":"cost"}]},
            "support":3,"meanWeight":100.0,"weight":1.0}],"dropped":[]},
        "matrix":artifact.data,"explanation":null,"skipped":[]
    })).unwrap();
    let saved_markdown = squad_core::export::decide::report_text(&report);
    let mut report_artifact = artifact.clone();
    report_artifact.artifact_kind = "decide.report".parse().unwrap();
    report_artifact.body = Some(serde_json::to_value(&report).unwrap());
    report_artifact.data = report_artifact.body.clone().unwrap();
    let mut events = vec![
        committed(1, EnvelopePayload::DecidePreflight(plan.clone())),
        committed(
            2,
            EnvelopePayload::ContestPreflightResult(ContestPreflightResult {
                contest_id: owner,
                plan_id: plan.plan_id,
                status: PreflightStatus::Confirmed,
                confirmation: Some(Confirmation::Automatic),
                error: None,
            }),
        ),
        committed(
            3,
            EnvelopePayload::DecideState(DecideState {
                contest_id: owner,
                state_version: 6,
                state: DecideStatus::Scoring,
                step_id: None,
                round: 0,
                artifact_event_ids: vec![],
                terminal_reason: None,
            }),
        ),
    ];
    // The production reset clock is wall time, not Tokio's paused clock. Never
    // rewrite the accepted error/header to make its quota pause disappear.
    let reset_at = SystemTime::now() + Duration::from_secs(1);
    let reset_ms = reset_at.duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
    let quota = quota_fixture::app(reset_ms);
    let mut failed = quota.session.snapshot.events[0].clone();
    failed.base.id = EventId::new();
    failed.commit.seq = Cursor::new(4).unwrap();
    let EnvelopePayload::WorkState(work) = &mut failed.content else {
        unreachable!()
    };
    work.contest_id = Some(owner);
    let paused_work = work.clone();
    events.push(failed.clone());
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.enabled = false;
    app.guided.screen = None;
    app.session.restore(RoomSnapshot {
        cursor: Some(Cursor::new(4).unwrap()),
        context: parser::ParseContext {
            roster: plan.participants.clone(),
            ..Default::default()
        },
        preflights: vec![PendingPreflight::Contest(plan)],
        events,
        ..Default::default()
    });
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    assert!(squad_tui::free_quota::reset(&app).is_some());
    let paused_screen = draw(&mut app, &mut terminal);
    assert!(
        paused_screen.contains("Resets"),
        "quota pause missing: {paused_screen}"
    );
    let wait = reset_at
        .duration_since(SystemTime::now())
        .unwrap_or(Duration::ZERO);
    tokio::time::sleep(wait + Duration::from_millis(10)).await;
    assert!(squad_tui::free_quota::reset(&app).is_none());
    assert!(
        app.session
            .snapshot
            .events
            .iter()
            .any(|event| event == &failed),
        "natural reset must preserve the exact committed quota error"
    );
    let mut completed_work = paused_work;
    completed_work.status = WorkStatus::Completed;
    completed_work.error = None;
    // Script the immutable completion feed into the SAME paused controller.
    // This tests UI lifecycle replay, not a Core/provider resume operation.
    for event in [
        committed(
            5,
            EnvelopePayload::DecideState(DecideState {
                contest_id: owner,
                state_version: 7,
                state: DecideStatus::Reporting,
                step_id: None,
                round: 0,
                artifact_event_ids: vec![],
                terminal_reason: None,
            }),
        ),
        committed(6, EnvelopePayload::WorkState(completed_work)),
        committed(7, EnvelopePayload::ContestArtifact(artifact)),
        committed(8, EnvelopePayload::ContestArtifact(report_artifact)),
        committed(
            9,
            EnvelopePayload::DecideState(DecideState {
                contest_id: owner,
                state_version: 8,
                state: DecideStatus::Complete,
                step_id: None,
                round: 0,
                artifact_event_ids: vec![],
                terminal_reason: Some(Text::diagnostic("Decision completed.")),
            }),
        ),
    ] {
        app.session.reduce(
            FeedItem::Committed(event),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
    }
    assert!(squad_tui::free_quota::reset(&app).is_none());
    app.now_what.result = Some(ResultPlan {
        repeat: None,
        chain: None,
        id: owner,
        kind: ContestKind::Decide,
        question: "Select service".into(),
        rematch_prompt: "Select service".into(),
        rematch_command: None,
        plan: Some(saved_markdown.clone()),
        action: None,
        champion: Some("member0".into()),
        members: ["member0", "member1", "member2"].map(str::to_owned).into(),
        saved: Some(SavedResult {
            path: PathBuf::from("fixture-quota-completed.md"),
            markdown: saved_markdown,
            acknowledgement: "saved".into(),
        }),
        root: None,
        findings: None,
        status: LifecycleStatus::Complete,
        error: None,
        can_save: true,
    });
    app.rebuild_now_what();
    assert_eq!(
        app.session.snapshot.preflights.len(),
        1,
        "keep the restored resolved row: this is a UI-selector regression"
    );
    let mut screen = draw(&mut app, &mut terminal);
    assert!(
        !screen.contains("Preflight"),
        "retired quote covers Complete: {screen}"
    );
    assert_eq!(
        squad_tui::review_state::snapshot(&app)["id"],
        "decision.ready"
    );
    assert!(app.cost_review().is_none());
    // The ready decision menu legitimately covers the room and labels q as
    // Back. Use that real action to read the completed report; no obsolete
    // price decision should need an answer before its scores are reachable.
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(app.now_what.menu.is_none());
    screen = draw(&mut app, &mut terminal);
    for _ in 0..32 {
        if screen.contains("SCORES") {
            break;
        }
        app.scroll_transcript(-1);
        screen = draw(&mut app, &mut terminal);
        assert!(
            !screen.contains("Preflight"),
            "retired quote reappeared: {screen}"
        );
    }
    assert!(
        screen.contains("SCORES"),
        "completed score table hidden: {screen}"
    );
    assert!(
        screen.contains("Build") && screen.contains("Buy"),
        "{screen}"
    );
    assert!(app.cost_review().is_none() && app.pending.is_none());
}
#[tokio::test]
async fn quota_completed_preflight_80x24() {
    completed_quota_result((80, 24)).await;
}
#[tokio::test]
async fn quota_completed_preflight_120x36() {
    completed_quota_result((120, 36)).await;
}
