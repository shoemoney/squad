//! Real Core admission behind recovery navigation; the offline runtime executes nothing.
#[expect(
    dead_code,
    reason = "this fixture uses committed envelopes without attaching a result view"
)]
#[path = "support/saved_followups.rs"]
mod saved_followups;
#[path = "../../squad-core/tests/room_support.rs"]
mod support;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_core::room::RoomHandle;
use squad_protocol::*;
use squad_store::Store;
use squad_tui::{app::App, fx::TerminalCaps};
use std::time::Duration;

const LIMIT: f64 = 1e-9;
fn draw(app: &mut App, size: (u16, u16)) -> String {
    app.expire(Duration::ZERO);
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
fn ledger(store: &Store) -> (i64, i64, i64, i64, i64) {
    store
        .call(|db| {
            Ok((
                db.query_row("SELECT COUNT(*) FROM work", [], |row| row.get(0))?,
                db.query_row("SELECT COUNT(*) FROM attempts", [], |row| row.get(0))?,
                db.query_row("SELECT COUNT(*) FROM reservations", [], |row| row.get(0))?,
                db.query_row(
                    "SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",
                    [],
                    |row| row.get(0),
                )?,
                db.query_row(
                    "SELECT COALESCE(SUM(spent_micros),0) FROM spend_daily",
                    [],
                    |row| row.get(0),
                )?,
            ))
        })
        .unwrap()
}
fn seed(store: &Store, mode: FollowupMode) -> SavedFollowup {
    let contest = ContestId::new();
    let mut question = saved_followups::committed(EnvelopePayload::UserMessage(UserMessage {
        input: UserMessageInput {
            message_id: MessageId::new(),
            text: Text::new("Design an offline durable queue with bounded retries").unwrap(),
            quote: None,
            reply_to: None,
            tournament_entry_tokens: None,
        },
        body: "Design an offline durable queue with bounded retries".into(),
        resolved_quotes: vec![],
        debate_id: None,
        case_id: None,
        contest_id: Some(contest),
    }));
    question.base.sender = Actor::Me;
    if let EnvelopePayload::UserMessage(message) = &mut question.content {
        message.input.message_id = question.base.id.to_string().parse().unwrap();
    }
    let plan = saved_followups::committed(EnvelopePayload::ContestReport(ContestReport {
        contest_id: contest,
        step_id: StepId::new(),
        artifact_event_ids: vec![],
        skipped_work_ids: vec![],
        data: serde_json::json!({"body":"Use a durable bounded queue. Give each write an idempotency key. Retry within a fixed budget. Retain an audit trail and test restore before release."}),
    }));
    let findings = saved_followups::committed(EnvelopePayload::ContestReport(ContestReport {
        contest_id: contest,
        step_id: StepId::new(),
        artifact_event_ids: vec![],
        skipped_work_ids: vec![],
        data: serde_json::json!({"findings":[{"id":"F1","finding":"Bound the retry queue and verify restart recovery."}]}),
    }));
    let source = SavedFollowup {
        mode,
        question: question.base.id,
        plan: Some(plan.base.id),
        final_entries: vec![plan.base.id],
        findings: vec![findings.base.id],
        participants: (0..4).map(|i| support::nick(&format!("m{i}"))).collect(),
        leader: Some(support::nick("m0")),
        summary: true,
        prd_staged: false,
        prd_free_roster: false,
    };
    store
        .commit(
            EventId::new(),
            "fixture".into(),
            "valid-recovery-material".into(),
            move |tx, group| {
                for event in [question, plan, findings] {
                    let envelope = ProducerEnvelope {
                        base: event.base,
                        content: event.content,
                    };
                    envelope
                        .validate()
                        .expect("saved fixture must obey the real typed envelope contract");
                    group.push(tx, envelope)?;
                }
                Ok(group.accepted(EventId::new()))
            },
        )
        .unwrap();
    source
}
async fn fixture(
    size: (u16, u16),
    mode: FollowupMode,
) -> (
    tempfile::TempDir,
    RoomHandle,
    support::Launcher,
    wiremock::MockServer,
    App,
    SavedFollowup,
    Store,
) {
    let root = tempfile::tempdir().unwrap();
    let launcher = support::Launcher::default();
    let server = support::server().await;
    let mut config = support::config4(root.path());
    config.budget.debate_confirm_usd = LIMIT;
    let room = RoomHandle::open_with_launcher(
        config,
        "main",
        OpenMode::OneShot,
        support::client(&server),
        &launcher,
    )
    .await
    .unwrap();
    let store = support::store(&launcher);
    let source = seed(&store, mode);
    // Resolve saved identities against the actual persisted Store, not invented IDs.
    store
        .call({
            let source = source.clone();
            move |db| {
                squad_protocol::followup::resolve_saved_followup(&source, |id| {
                    squad_store::events::by_id(db, id)
                        .unwrap()
                        .map(|event| event.content)
                })
                .expect("valid material must resolve before the admission assertion");
                Ok(())
            }
        })
        .unwrap();
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.enabled = true;
    app.guided.screen = None;
    app.confirmation_limit_usd = LIMIT;
    app.session.restore(squad_tui::room_adapter::snapshot(
        &room.state().await,
        support::page_all(&room, 500).await,
    ));
    let mut error = squad_core::router::error(
        ErrorCode::CONTEXT_TOO_LARGE,
        "Review the same saved material with the selected models.",
    );
    error.recovery = Some(RecoveryDecision {
        options: vec![
            RecoveryOption {
                key: "r".into(),
                label: "Review this saved step".into(),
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
    app.session.last_error = Some(error.text.to_string());
    app.session.error_payload = Some(error);
    (root, room, launcher, server, app, source, store)
}
async fn priced_navigation(size: (u16, u16), mode: FollowupMode) {
    let (_root, room, launcher, server, mut app, source, store) = fixture(size, mode).await;
    assert_eq!(ledger(&store), (0, 0, 0, 0, 0));
    let screen = draw(&mut app, size);
    assert!(
        app.session
            .error_payload
            .as_ref()
            .unwrap()
            .recovery
            .as_ref()
            .unwrap()
            .options[0]
            .selected,
        "{mode:?}: a proven review-only path must keep navigation selected: {screen}"
    );
    assert!(
        screen.contains("Review this saved step (recommended)"),
        "{mode:?}: {screen}"
    );
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let request = app
        .pending
        .take()
        .expect("selected fresh Enter must navigate");
    assert!(
        matches!(&request,Request::FollowupStart {source:actual,..} if actual==&source),
        "{request:?}"
    );
    let result = room.submit(request).await;
    match &result {
        RequestResult::PendingConfirmation { preflight, .. } => {
            let estimate = match preflight {
                PendingPreflight::Contest(plan) => &plan.estimate,
                PendingPreflight::Debate(plan) => &plan.estimate,
                PendingPreflight::Question(_) => panic!("expected a contest or debate plan"),
            };
            assert!(
                estimate.estimated_usd.is_finite() && estimate.estimated_usd > LIMIT,
                "{mode:?}: {result:?}"
            );
            assert!(estimate.reserved_usd >= estimate.estimated_usd);
            app.acknowledge(result.clone());
            assert!(
                app.cost_review().is_some(),
                "Core's priced review must reach the App"
            );
            assert!(app.pending.is_none());
        }
        RequestResult::Internal(InternalResult::FollowupQuote { estimate, .. }) => {
            assert!(
                estimate.estimated_usd > LIMIT && estimate.reserved_usd >= estimate.estimated_usd
            );
        }
        RequestResult::Rejected { error, .. } => {
            assert_eq!(
                error.code,
                ErrorCode::DAILY_MAX_REACHED,
                "only a real financial refusal counts; invalid fixtures cannot prove admission safety: {mode:?} {error:?}"
            );
        }
        other => panic!(
            "{mode:?}: unapproved paid navigation must stop at a priced review/refusal: {other:?}"
        ),
    }
    assert_eq!(
        ledger(&store),
        (0, 0, 0, 0, 0),
        "{mode:?}: no work, attempts or reservation before approval"
    );
    assert!(launcher.wakes.lock().unwrap().is_empty());
    let state = room.state().await;
    assert_eq!(state.daily_spend.spent_usd, 0.);
    assert_eq!(state.daily_spend.reserved_usd, 0.);
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .all(|request| request.method.as_str() == "GET")
    );
    room.shutdown().await.unwrap();
}
async fn unsafe_mode_back(size: (u16, u16), mode: FollowupMode) {
    let (_root, room, launcher, server, mut app, _source, store) = fixture(size, mode).await;
    let screen = draw(&mut app, size);
    let selected = app
        .session
        .error_payload
        .as_ref()
        .unwrap()
        .recovery
        .as_ref()
        .unwrap()
        .options
        .iter()
        .find(|row| row.selected)
        .unwrap();
    assert_eq!(
        selected.action,
        RecoveryAction::Cancel,
        "{mode:?} lacks a proven admission gate: {screen}"
    );
    assert!(screen.contains("Back (recommended)"), "{screen}");
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(app.pending.is_none());
    assert!(app.readiness_admission.pending.is_none());
    assert!(app.now_what.pending_request.is_none());
    assert_eq!(ledger(&store), (0, 0, 0, 0, 0));
    assert!(launcher.wakes.lock().unwrap().is_empty());
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .all(|request| request.method.as_str() == "GET")
    );
    room.shutdown().await.unwrap();
}
macro_rules! priced_cases { ($($name:ident,$mode:ident,$w:literal,$h:literal;)*)=>{$(
    #[tokio::test] async fn $name(){priced_navigation(($w,$h),FollowupMode::$mode).await;}
)*}; }
priced_cases! {
    blow_it_up_reviews_80x24,BlowItUp,80,24; blow_it_up_reviews_120x36,BlowItUp,120,36;
    negative_nancy_reviews_80x24,NegativeNancy,80,24; negative_nancy_reviews_120x36,NegativeNancy,120,36;
    forge_reviews_80x24,Forge,80,24; forge_reviews_120x36,Forge,120,36;
    prd_reviews_80x24,Prd,80,24; prd_reviews_120x36,Prd,120,36;
    grill_reviews_80x24,Grill,80,24; grill_reviews_120x36,Grill,120,36;
    tournament_rematch_reviews_80x24,TournamentRematch,80,24; tournament_rematch_reviews_120x36,TournamentRematch,120,36;
}
macro_rules! back_cases { ($($name:ident,$mode:ident,$w:literal,$h:literal;)*)=>{$(
    #[tokio::test] async fn $name(){unsafe_mode_back(($w,$h),FollowupMode::$mode).await;}
)*}; }
back_cases! {
    paid_patch_keeps_back_80x24,Patch,80,24; paid_patch_keeps_back_120x36,Patch,120,36;
    paid_ask_keeps_back_80x24,Ask,80,24; paid_ask_keeps_back_120x36,Ask,120,36;
    debate_rematch_keeps_back_80x24,DebateRematch,80,24; debate_rematch_keeps_back_120x36,DebateRematch,120,36;
    repeat_original_keeps_back_80x24,RepeatOriginal,80,24; repeat_original_keeps_back_120x36,RepeatOriginal,120,36;
}
