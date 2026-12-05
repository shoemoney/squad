//! Live admission authority, rather than retained metadata, owns navigation.
//! The quota journey is a scripted controller replay, not a Core/provider run.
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
    guided::Screen,
    help::bindings::{Action as BindingAction, BINDINGS},
    now_what::ResultPlan,
    palette::{Effect, Entry, Palette},
    save::SavedResult,
    session::{LifecycleStatus, RoomFuture, RoomSnapshot},
    session_picker::{OpenSession, SessionEntry, SessionNavigation},
};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

fn plan(owner: ContestId, required: bool) -> ContestPreflight {
    ContestPreflight {
        contest_id: owner,
        kind: ContestKind::Tune,
        plan_id: PlanId::new(),
        expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: if required { 0.25 } else { 0. },
            reserved_usd: if required { 0.5 } else { 0. },
            remaining_usd: 10.,
            model_calls: 3,
        },
        participants: ["alpha", "beta", "gamma"]
            .map(|name| name.parse().unwrap())
            .into(),
        confirmation_required: required,
        warning: None,
        settings: serde_json::json!({}),
    }
}
fn event(seq: i64, request: EventId, content: EnvelopePayload) -> CommittedEnvelope {
    let now = "2026-12-04T00:00:00Z".parse().unwrap();
    CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: request,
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
fn tune(owner: ContestId, state: TuneStatus, version: u64) -> EnvelopePayload {
    EnvelopePayload::TuneState(TuneState {
        contest_id: owner,
        state_version: version,
        state,
        step_id: None,
        round: 1,
        artifact_event_ids: vec![],
        terminal_reason: state
            .is_terminal()
            .then(|| Text::diagnostic("fixture finished")),
    })
}
fn question(owner: ContestId, request: EventId) -> EnvelopePayload {
    EnvelopePayload::UserMessage(UserMessage {
        input: UserMessageInput {
            message_id: request.to_string().parse().unwrap(),
            text: Text::diagnostic("@all Previous task"),
            quote: None,
            reply_to: None,
            tournament_entry_tokens: None,
        },
        body: "Previous task".into(),
        resolved_quotes: vec![],
        debate_id: None,
        case_id: None,
        contest_id: Some(owner),
    })
}
fn history(old: &ContestPreflight, request: EventId) -> RoomSnapshot {
    RoomSnapshot {
        cursor: Some(Cursor::new(4).unwrap()),
        context: parser::ParseContext {
            roster: old.participants.clone(),
            ..Default::default()
        },
        // Intentionally retain the real stale-snapshot shape from the review.
        preflights: vec![PendingPreflight::Contest(old.clone())],
        events: vec![
            event(1, request, question(old.contest_id, request)),
            event(2, request, EnvelopePayload::ContestPreflight(old.clone())),
            event(
                3,
                request,
                EnvelopePayload::ContestPreflightResult(ContestPreflightResult {
                    contest_id: old.contest_id,
                    plan_id: old.plan_id,
                    status: PreflightStatus::Confirmed,
                    confirmation: Some(Confirmation::Automatic),
                    error: None,
                }),
            ),
            event(4, request, tune(old.contest_id, TuneStatus::Complete, 2)),
        ],
        ..Default::default()
    }
}
fn fresh_app(size: (u16, u16)) -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.viewport_size = size.into();
    app.guided.screen = None;
    app.guided.enabled = true;
    app.guided.answered_offer = true;
    app
}
fn retired(size: (u16, u16)) -> App {
    let old = plan(ContestId::new(), false);
    let mut app = fresh_app(size);
    app.session.restore(history(&old, EventId::new()));
    assert!(app.cost_review().is_none());
    assert_eq!(app.session.snapshot.preflights.len(), 1);
    app
}
fn live(size: (u16, u16)) -> App {
    let mut app = retired(size);
    app.session
        .snapshot
        .preflights
        .push(PendingPreflight::Contest(plan(ContestId::new(), true)));
    assert!(
        app.cost_review().is_some(),
        "a live second quote is still a decision"
    );
    app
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
fn key(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn insert_entry(app: &App) -> Entry {
    Palette::from_app(app)
        .entries
        .into_iter()
        .find(|entry| matches!(&entry.effect, Effect::Insert(text) if text == "@all $tournament "))
        .expect("real palette inventory must contain tournament insertion")
}
fn cancel_entry(app: &App) -> Entry {
    Palette::from_app(app).entries.into_iter().find(|entry|
        matches!(&entry.effect, Effect::Key(index) if BINDINGS[*index].action == BindingAction::Cancel))
        .expect("real palette inventory must contain Cancel plan")
}
struct Navigation;
impl SessionNavigation for Navigation {
    fn list(&self) -> Result<Vec<SessionEntry>, String> {
        Ok(vec![SessionEntry {
            id: "next-session".into(),
            label: "Next saved session".into(),
            unavailable: false,
        }])
    }
    fn open(&self, _: &str) -> RoomFuture<'_, OpenSession> {
        Box::pin(async {
            Err("The controller test only requests a switch; it does not open a store.".into())
        })
    }
}
fn switch(app: &mut App, size: (u16, u16)) {
    app.session_id = Some("old-session".into());
    app.session_navigation = Some(Arc::new(Navigation));
    app.open_sessions();
    let visible = draw(app, size);
    assert!(visible.contains("Next saved session"), "{visible}");
    key(app, KeyCode::Enter);
}
fn start_after_retirement(size: (u16, u16)) {
    let mut app = retired(size);
    app.open_start_menu();
    let visible = draw(&mut app, size);
    assert_eq!(
        app.guided.screen,
        Some(Screen::Start),
        "retired metadata must not block Start: {visible}"
    );
    assert!(visible.contains("Build a plan"), "{visible}");
}
fn keep_start_after_retirement(size: (u16, u16)) {
    let mut app = retired(size);
    app.guided.screen = Some(Screen::Start);
    app.track_completed_contests();
    let visible = draw(&mut app, size);
    assert_eq!(
        app.guided.screen,
        Some(Screen::Start),
        "retired metadata must not erase Start: {visible}"
    );
}
fn offer_after_retirement(size: (u16, u16)) {
    let mut app = retired(size);
    app.guided.answered_offer = false;
    app.guided
        .completed
        .extend([ContestId::new().to_string(), ContestId::new().to_string()]);
    app.track_completed_contests();
    let visible = draw(&mut app, size);
    assert_eq!(
        app.guided.screen,
        Some(Screen::Offer),
        "retired metadata must not suppress the offer: {visible}"
    );
    assert_eq!(app.guided.selected, 1, "Keep guidance stays preselected");
    key(&mut app, KeyCode::Char('n'));
    assert_eq!(app.guided.screen, Some(Screen::Start));
    assert!(app.pending.is_none());
}
fn palette_after_retirement(size: (u16, u16)) {
    let mut app = retired(size);
    draw(&mut app, size);
    let entry = insert_entry(&app);
    assert!(
        app.run_palette_entry(&entry, Duration::ZERO).is_ok(),
        "retired metadata cannot block palette insertion"
    );
    assert_eq!(app.input.text(), "@all $tournament ");
    assert!(
        app.pending.is_none(),
        "palette insertion must not submit or approve work"
    );
}
fn cancel_after_retirement(size: (u16, u16)) {
    let mut app = retired(size);
    draw(&mut app, size);
    let entry = cancel_entry(&app);
    assert!(
        entry.unavailable.is_some(),
        "a retired quote cannot advertise a usable Cancel action"
    );
    assert!(app.run_palette_entry(&entry, Duration::ZERO).is_err());
    assert!(app.pending.is_none());
}
fn switch_after_retirement(size: (u16, u16)) {
    let mut app = retired(size);
    switch(&mut app, size);
    assert_eq!(
        app.switch_session.as_deref(),
        Some("next-session"),
        "retired metadata must not strand the picker: {:?}",
        app.session_picker
            .as_ref()
            .and_then(|p| p.notice.as_deref())
    );
    assert!(app.quit && app.pending.is_none());
}
fn live_review_still_blocks(size: (u16, u16)) {
    let mut app = live(size);
    app.open_start_menu();
    assert!(app.guided.screen.is_none());
    app.guided.screen = Some(Screen::Start);
    app.track_completed_contests();
    assert!(app.guided.screen.is_none());
    assert!(
        cancel_entry(&app).unavailable.is_none(),
        "live quote must retain Cancel"
    );
    let entry = insert_entry(&app);
    assert!(app.run_palette_entry(&entry, Duration::ZERO).is_err());
    assert!(app.input.text().is_empty());
    switch(&mut app, size);
    assert!(app.switch_session.is_none() && !app.quit);
    assert!(
        app.session_picker
            .as_ref()
            .unwrap()
            .notice
            .as_deref()
            .unwrap()
            .contains("pending plans")
    );
}
fn pending_intent(size: (u16, u16), pending: bool) {
    let request = EventId::new();
    let old = plan(ContestId::new(), pending);
    let mut app = fresh_app(size);
    let mut snapshot = history(&old, request);
    if pending {
        snapshot.events.retain(|event| {
            !matches!(
                event.content,
                EnvelopePayload::ContestPreflightResult(_) | EnvelopePayload::TuneState(_)
            )
        });
    }
    app.session.restore(snapshot);
    app.now_what.result = Some(ResultPlan {
        repeat: None,
        chain: None,
        id: old.contest_id,
        kind: ContestKind::Tune,
        question: "Previous task".into(),
        rematch_prompt: "Previous task".into(),
        rematch_command: None,
        plan: Some("Saved completed material".into()),
        action: None,
        champion: Some("alpha".into()),
        members: old.participants.iter().map(ToString::to_string).collect(),
        saved: Some(SavedResult {
            path: PathBuf::from("navigation-fixture.md"),
            markdown: "Saved material".into(),
            acknowledgement: "saved".into(),
        }),
        root: None,
        findings: None,
        status: LifecycleStatus::Complete,
        error: None,
        can_save: true,
    });
    let source = SavedFollowup {
        mode: FollowupMode::RepeatOriginal,
        question: EventId::new(),
        plan: None,
        final_entries: vec![],
        findings: vec![],
        participants: old.participants,
        leader: None,
        summary: false,
        prd_staged: false,
        prd_free_roster: false,
    };
    app.now_what.pending_request = Some(Request::FollowupStart {
        request_id: request,
        source,
    });
    app.restore_plan_chain_intent();
    draw(&mut app, size);
    assert_eq!(
        app.recovery_review, pending,
        "only the selected live quote can restore pending-review UI intent"
    );
    assert!(app.pending.is_none(), "intent restoration never sends work");
    assert!(
        app.now_what.pending_request.is_some(),
        "committed admission metadata must remain intact"
    );
}
fn retired_intent(size: (u16, u16)) {
    pending_intent(size, false);
}
fn live_intent(size: (u16, u16)) {
    pending_intent(size, true);
}

async fn quota_controller_journey(size: (u16, u16)) {
    // chrono::Utc::now is the production quota clock; Tokio's paused clock
    // cannot advance it. Keep the single real reset interval bounded to 1 s.
    let reset_at = SystemTime::now() + Duration::from_secs(1);
    let reset_ms = reset_at.duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
    let quota = quota_fixture::app(reset_ms);
    let old = plan(ContestId::new(), false);
    let request = EventId::new();
    let mut snapshot = history(&old, request);
    // Replace only the terminal transition: this saved task is quota-paused.
    snapshot.events.pop();
    snapshot.events.push(event(
        4,
        request,
        tune(old.contest_id, TuneStatus::Executing, 1),
    ));
    let mut failed = quota.session.snapshot.events[0].clone();
    failed.base.id = EventId::new();
    failed.base.correlation_id = request;
    failed.commit.seq = Cursor::new(5).unwrap();
    let EnvelopePayload::WorkState(work) = &mut failed.content else {
        unreachable!()
    };
    work.contest_id = Some(old.contest_id);
    let failed_work = work.clone();
    snapshot.events.push(failed);
    snapshot.cursor = Some(Cursor::new(5).unwrap());
    let mut paused = fresh_app(size);
    paused.session.restore(snapshot.clone());
    assert!(squad_tui::free_quota::reset(&paused).is_some());
    let visible = draw(&mut paused, size);
    assert!(
        visible.contains("Resets") || visible.contains("Window too small"),
        "{visible}"
    );
    key(&mut paused, KeyCode::Enter);
    assert!(
        paused.quit && paused.pending.is_none(),
        "recommended Wait preserves the saved task without paid approval"
    );
    assert_eq!(
        paused.session.snapshot.preflights[0].plan_id_for_test(),
        old.plan_id
    );
    let wait = reset_at
        .duration_since(SystemTime::now())
        .unwrap_or(Duration::ZERO);
    tokio::time::sleep(wait + Duration::from_millis(10)).await;
    // Model a process resuming its saved projection; retain the exact stale row.
    let mut resumed = fresh_app(size);
    resumed.session.restore(snapshot);
    assert!(squad_tui::free_quota::reset(&resumed).is_none());
    let mut completed_work = failed_work;
    completed_work.status = WorkStatus::Completed;
    completed_work.error = None;
    for committed in [
        event(6, request, EnvelopePayload::WorkState(completed_work)),
        event(7, request, tune(old.contest_id, TuneStatus::Complete, 2)),
    ] {
        resumed.session.reduce(
            FeedItem::Committed(committed),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
    }
    // Successful scripted completion acknowledges the request; no backend runs.
    resumed.acknowledge(RequestResult::Accepted {
        request_id: request,
        event_ids: vec![],
        cursor: Some(Cursor::new(7).unwrap()),
    });
    assert_eq!(resumed.session.snapshot.preflights.len(), 1);
    assert!(resumed.cost_review().is_none());
    resumed.open_start_menu();
    assert_eq!(resumed.guided.screen, Some(Screen::Start));
    draw(&mut resumed, size);
    key(&mut resumed, KeyCode::Char('p'));
    key(&mut resumed, KeyCode::Enter);
    resumed.handle(Event::Paste("A new offline plan".into()), Duration::ZERO);
    key(&mut resumed, KeyCode::Enter);
    assert!(matches!(
        resumed.guided.screen,
        Some(Screen::Participants(..))
    ));
    key(&mut resumed, KeyCode::Enter);
    let Some(Request::UserMessage {
        input,
        parsed: ParsedInput::Tournament { .. },
        ..
    }) = resumed.pending.take()
    else {
        panic!(
            "guided journey must queue a fresh tournament request: {:?}",
            resumed.notice
        );
    };
    let new_request: EventId = input.message_id.to_string().parse().unwrap();
    assert_ne!(new_request, request);
    resumed.acknowledge(RequestResult::Accepted {
        request_id: new_request,
        event_ids: vec![],
        cursor: Some(Cursor::new(8).unwrap()),
    });
    let new_owner = ContestId::new();
    resumed.session.reduce(
        FeedItem::Committed(event(
            8,
            new_request,
            EnvelopePayload::TournamentState(TournamentState {
                contest_id: new_owner,
                state: TournamentStatus::Complete,
                state_version: 2,
                round: 1,
                replay: 0,
                survivors: ["alpha", "beta", "gamma"]
                    .map(|name| name.parse().unwrap())
                    .into(),
                eliminated: vec![],
                terminal_reason: None,
            }),
        )),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
    let entry = insert_entry(&resumed);
    resumed
        .run_palette_entry(&entry, Duration::ZERO)
        .expect("completed stale metadata cannot block the next palette command");
    let retained = resumed.input.text().to_owned();
    assert_eq!(retained, "@all $tournament ");
    switch(&mut resumed, size);
    assert_eq!(resumed.switch_session.as_deref(), Some("next-session"));
    assert_eq!(
        resumed.input.text(),
        retained,
        "requesting a switch retains the draft"
    );
    assert!(resumed.pending.is_none());
}
trait PlanIdForTest {
    fn plan_id_for_test(&self) -> PlanId;
}
impl PlanIdForTest for PendingPreflight {
    fn plan_id_for_test(&self) -> PlanId {
        match self {
            Self::Question(_) => panic!("navigation fixture expected a contest or debate plan"),
            Self::Contest(plan) => plan.plan_id,
            Self::Debate(plan) => plan.plan_id,
            Self::Question(_) => panic!("this fixture requires a contest or debate plan"),
        }
    }
}
macro_rules! sizes {
    ($small:ident,$large:ident,$contract:ident) => {
        #[test]
        fn $small() {
            $contract((80, 24));
        }
        #[test]
        fn $large() {
            $contract((120, 36));
        }
    };
}
sizes!(start_80x24, start_120x36, start_after_retirement);
sizes!(
    keep_start_80x24,
    keep_start_120x36,
    keep_start_after_retirement
);
sizes!(offer_80x24, offer_120x36, offer_after_retirement);
sizes!(
    palette_insert_80x24,
    palette_insert_120x36,
    palette_after_retirement
);
sizes!(
    palette_cancel_80x24,
    palette_cancel_120x36,
    cancel_after_retirement
);
sizes!(switch_80x24, switch_120x36, switch_after_retirement);
sizes!(
    live_blocks_80x24,
    live_blocks_120x36,
    live_review_still_blocks
);
sizes!(retired_intent_80x24, retired_intent_120x36, retired_intent);
sizes!(live_intent_80x24, live_intent_120x36, live_intent);
#[tokio::test]
async fn quota_journey_80x24() {
    quota_controller_journey((80, 24)).await;
}
#[tokio::test]
async fn quota_journey_120x36() {
    quota_controller_journey((120, 36)).await;
}
