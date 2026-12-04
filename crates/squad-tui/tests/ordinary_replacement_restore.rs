//! Durable ordinary replacement labels survive real RoomHandle/store reopen.
//! The offline launcher never executes queued work. Committed fixtures follow the
//! same atomic terminal -> queued -> MODEL_FAILOVER order as router/failover.rs.
#[path = "../../squad-core/tests/room_support.rs"]
mod support;
use ratatui::{Terminal, backend::TestBackend};
use squad_core::room::{RoomError, RoomHandle, RoomRuntime, RuntimeLauncher};
use squad_protocol::*;
use squad_store::Store;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
};
use std::{path::Path, time::Duration};

struct RecoveringLauncher(support::Launcher);
impl RuntimeLauncher for RecoveringLauncher {
    fn recover_on_open_mode(
        &self,
        store: &Store,
        mode: OpenMode,
        now: DateTime,
    ) -> Result<(), RoomError> {
        squad_core::router::recovery::recover_on_open_mode(store, mode, now)?;
        Ok(())
    }
    fn start_with_mode(
        &self,
        config: &squad_protocol::config::SquadConfig,
        store: Store,
        bus: squad_core::bus::InProcessBus,
        client: squad_agents::openrouter::OpenRouterClient,
        resolution: squad_agents::resolver::ResolutionSnapshot,
        mode: OpenMode,
    ) -> Result<Box<dyn RoomRuntime>, RoomError> {
        self.0
            .start_with_mode(config, store, bus, client, resolution, mode)
    }
}
async fn open(root: &Path) -> (RoomHandle, support::Launcher, wiremock::MockServer) {
    let server = support::server().await;
    let launcher = support::Launcher::default();
    let mut config = support::config(root);
    config.agents = (0..5)
        .map(|index| squad_protocol::config::AgentConfig {
            nick: format!("member{index}").parse().unwrap(),
            model: "test/model".into(),
            persona: format!("PERSONA_{index}"),
            reasoning_effort: None,
        })
        .collect();
    let room = RoomHandle::open_with_launcher(
        config,
        "main",
        OpenMode::Interactive,
        support::client(&server),
        &RecoveringLauncher(launcher.clone()),
    )
    .await
    .unwrap();
    (room, launcher, server)
}
fn error(work: WorkId) -> ErrorPayload {
    let mut error = squad_core::router::error(
        ErrorCode::MODE_INVALID_OUTPUT,
        "Saved Patch author returned unusable output",
    );
    error.work_id = Some(work);
    error.recovery = Some(RecoveryDecision {
        options: vec![
            RecoveryOption {
                entry_tokens: None,
                key: "m".into(),
                label: "Choose different models".into(),
                selected: true,
                action: RecoveryAction::Models,
                draft: None,
            },
            RecoveryOption {
                entry_tokens: None,
                key: "q".into(),
                label: "Back to the saved result".into(),
                selected: false,
                action: RecoveryAction::Cancel,
                draft: None,
            },
        ],
        details: serde_json::json!({"patchFailedModel":"test/model"}),
    });
    error
}
fn state(work: &Work, status: WorkStatus, failure: Option<ErrorPayload>) -> WorkStateEvent {
    WorkStateEvent {
        work_id: work.work_id,
        trigger_event_id: work.trigger_event_id,
        target: work.target.clone(),
        context_id: work.context_id.clone(),
        attempt: if status == WorkStatus::Queued { 0 } else { 1 },
        status,
        error: failure,
        debate_id: None,
        case_id: None,
        contest_id: None,
    }
}
async fn original(room: &RoomHandle, store: &Store) -> Work {
    let meta = parser::SubmissionMeta::default();
    let context = parser::ParseContext {
        roster: (0..5)
            .map(|i| format!("member{i}").parse().unwrap())
            .collect(),
        ..Default::default()
    };
    let request = Request::from_parsed(
        EventId::new(),
        parse("@member3 Offline lineage fixture", &meta, &context).unwrap(),
        &meta,
        false,
    )
    .unwrap();
    support::accepted(room.submit(request).await);
    store
        .call(|db| {
            let id: String = db.query_row(
                "SELECT work_id FROM work WHERE target='member3' ORDER BY rowid LIMIT 1",
                [],
                |row| row.get(0),
            )?;
            Ok(squad_store::work::template(db, id.parse().unwrap())?
                .unwrap()
                .0)
        })
        .unwrap()
}
fn failover(store: &Store, predecessor: &Work, replacement_nick: &str) -> Work {
    let predecessor = predecessor.clone();
    let mut successor = predecessor.clone();
    successor.work_id = WorkId::new();
    successor.message_id = MessageId::new();
    successor.target = Target::Member(replacement_nick.parse().unwrap());
    successor.context_id = ContextId(replacement_nick.into());
    successor.attempt = 1;
    let output = successor.clone();
    let request = EventId::new();
    store.commit(request, "offline-failover-fixture".into(), format!("failover-{request}"), move |tx, group| {
        let failure = error(predecessor.work_id);
        let seq = group.push(tx, squad_core::router::envelope(request, Actor::System,
            vec![Recipient::Me], EnvelopePayload::WorkState(state(&predecessor,
                WorkStatus::Failed, Some(failure.clone())))))?;
        squad_store::work::finish(tx, predecessor.work_id, WorkStatus::Failed, seq)?;
        tx.execute("UPDATE work SET error_json=?,attempt=1 WHERE work_id=?",
            [serde_json::to_string(&failure)?, predecessor.work_id.to_string()])?;
        // Real durable lineage, in the same transaction as the public notice.
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.replacedBy',?) WHERE work_id=?",
            [successor.work_id.to_string(), predecessor.work_id.to_string()])?;
        let binding = squad_store::work::template(tx, predecessor.work_id)?.unwrap().1;
        squad_store::work::insert(tx, &successor, &binding, None)?;
        group.push(tx, squad_core::router::envelope(successor.trigger_event_id, Actor::System,
            vec![Recipient::Me], EnvelopePayload::WorkState(state(&successor, WorkStatus::Queued, None))))?;
        group.push(tx, squad_core::router::envelope(request, Actor::System,
            vec![Recipient::Me], EnvelopePayload::SystemNotice(SystemNotice {
                code: Text::diagnostic("MODEL_FAILOVER"),
                text: Text::diagnostic(format!("{} could not answer. {} is patching instead.",
                    predecessor.target, successor.target)),
                work_id: Some(predecessor.work_id), debate_id: None, case_id: None, contest_id: None,
            })))?;
        Ok(group.accepted(request))
    }).unwrap();
    output
}
fn transition(store: &Store, work: &Work, status: WorkStatus) {
    let work = work.clone();
    let request = EventId::new();
    store.commit(request, "offline-work-fixture".into(), format!("transition-{request}"), move |tx, group| {
        let failure = (status == WorkStatus::Failed).then(|| error(work.work_id));
        let seq = group.push(tx, squad_core::router::envelope(request, Actor::System,
            vec![Recipient::Me], EnvelopePayload::WorkState(state(&work, status.clone(), failure.clone()))))?;
        if status == WorkStatus::Running {
            tx.execute("UPDATE work SET status='running',attempt=1,history_through=?,lease_owner='offline-fixture',lease_until='2027-01-01T00:00:00Z' WHERE work_id=?",
                [work.history_through.get().to_string(), work.work_id.to_string()])?;
        } else {
            squad_store::work::finish(tx, work.work_id, status, seq)?;
            tx.execute("UPDATE work SET error_json=?,attempt=1 WHERE work_id=?",
                [failure.map(|failure| serde_json::to_string(&failure)).transpose()?, Some(work.work_id.to_string())])?;
        }
        Ok(group.accepted(request))
    }).unwrap();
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
fn queued_independent_work(store: &Store, source: &Work) {
    let source = source.clone();
    let request = EventId::new();
    store
        .commit(
            request,
            "offline-independent-queue".into(),
            format!("queue-{request}"),
            move |tx, group| {
                let binding = squad_store::work::template(tx, source.work_id)?.unwrap().1;
                for _ in 0..2 {
                    let mut queued = source.clone();
                    queued.work_id = WorkId::new();
                    queued.message_id = MessageId::new();
                    queued.attempt = 1;
                    squad_store::work::insert(tx, &queued, &binding, None)?;
                    group.push(
                        tx,
                        squad_core::router::envelope(
                            queued.trigger_event_id,
                            Actor::System,
                            vec![Recipient::Me],
                            EnvelopePayload::WorkState(state(&queued, WorkStatus::Queued, None)),
                        ),
                    )?;
                }
                Ok(group.accepted(request))
            },
        )
        .unwrap();
}
fn assert_labels(
    app: &mut App,
    size: (u16, u16),
    ancestors: &[Work],
    current: &Work,
    status: &WorkStatus,
    restored: bool,
) {
    app.expire(Duration::ZERO);
    if restored {
        // Session.restore deliberately dismisses historical banners. Durable
        // successor errors remain in events/records; do not resurrect a banner.
        assert!(app.session.error_payload.is_none());
    } else if *status == WorkStatus::Failed {
        let active = app
            .session
            .error_payload
            .as_ref()
            .expect("live successor failure remains actionable");
        assert_eq!(active.work_id, Some(current.work_id));
        let mut expected = error(current.work_id).recovery;
        expected.as_mut().unwrap().details["recommendedIndex"] = serde_json::json!(1);
        assert_eq!(active.recovery, expected);
    } else {
        assert!(
            app.session.error_payload.is_none(),
            "replaced predecessor must not own recovery"
        );
    }
    let before = app.session.snapshot.participants.clone();
    app.participant_details = true;
    for (index, predecessor) in ancestors.iter().enumerate() {
        let Target::Member(nick) = &predecessor.target else {
            unreachable!()
        };
        app.composed.participants.focused = app
            .session
            .snapshot
            .context
            .roster
            .iter()
            .position(|candidate| candidate == nick)
            .unwrap();
        let screen = draw(app, size);
        assert!(screen.contains("Model details"), "{screen}");
        assert!(
            screen.contains(&format!("replaced by {}", current.target)),
            "{size:?}, {status:?}, restored={restored}: {nick} lost durable replacement label: {screen}"
        );
        if index == 0 {
            assert!(
                screen.contains("q2"),
                "replacement must retain unrelated queued work: {screen}"
            );
        }
    }
    if restored && *status == WorkStatus::Running {
        let Target::Member(nick) = &current.target else {
            unreachable!()
        };
        app.composed.participants.focused = app
            .session
            .snapshot
            .context
            .roster
            .iter()
            .position(|candidate| candidate == nick)
            .unwrap();
        let screen = draw(app, size);
        assert!(
            screen.contains("ready · q1"),
            "startup recovery queued the successor; stale Running history must not revive Thinking: {screen}"
        );
    }
    assert!(
        app.pending.is_none(),
        "reading lineage must never replay work"
    );
    assert_eq!(
        app.session.snapshot.participants, before,
        "rendering preserves authoritative queue/state data"
    );
}
async fn assert_checkpoint(
    room: &RoomHandle,
    launcher: &support::Launcher,
    size: (u16, u16),
    ancestors: &[Work],
    current: &Work,
    status: WorkStatus,
    restored: bool,
) {
    let store = support::store(launcher);
    let expected_links = ancestors
        .iter()
        .map(|work| work.work_id)
        .collect::<Vec<_>>();
    let current_id = current.work_id;
    let (actual_links, actual_record) = store
        .call(move |db| {
            let mut links = Vec::new();
            for work in expected_links {
                let id: String = db.query_row(
                    "SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",
                    [work.to_string()],
                    |row| row.get(0),
                )?;
                links.push(id.parse::<WorkId>().unwrap());
            }
            Ok((links, squad_store::work::record(db, current_id)?.unwrap()))
        })
        .unwrap();
    let expected = ancestors
        .iter()
        .skip(1)
        .map(|work| work.work_id)
        .chain(std::iter::once(current.work_id))
        .collect::<Vec<_>>();
    assert_eq!(
        actual_links, expected,
        "exact durable replacedBy links must survive reopen"
    );
    let durable_status = if restored && status == WorkStatus::Running {
        WorkStatus::Queued
    } else {
        status.clone()
    };
    assert_eq!(
        actual_record.status, durable_status,
        "real startup recovery requeues interrupted Running ownership without new provider calls"
    );
    if status == WorkStatus::Failed {
        assert_eq!(actual_record.error, Some(error(current.work_id)));
    }
    let public_state = room.try_state().await.unwrap();
    for (index, predecessor) in ancestors.iter().enumerate() {
        let Target::Member(nick) = &predecessor.target else {
            unreachable!()
        };
        let presence = public_state
            .participants
            .iter()
            .find(|presence| &presence.nick == nick)
            .unwrap();
        assert!(
            presence.work_id.is_none(),
            "Core has no failed predecessor work ID"
        );
        assert_ne!(
            presence.status,
            PresenceStatus::Error,
            "exercise real public snapshot projection, not retained error presence"
        );
        if index == 0 {
            assert_eq!(presence.queue_depth, 2);
        }
    }
    let Target::Member(current_nick) = &current.target else {
        unreachable!()
    };
    let current_presence = public_state
        .participants
        .iter()
        .find(|presence| &presence.nick == current_nick)
        .unwrap();
    if restored && status == WorkStatus::Running {
        assert!(current_presence.work_id.is_none());
        assert_eq!(
            current_presence.queue_depth, 1,
            "recovered successor is durably queued"
        );
    }
    let events = support::page_all(room, 2).await;
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(&event.content,
        EnvelopePayload::SystemNotice(notice) if notice.code.as_str() == "MODEL_FAILOVER"))
            .count(),
        ancestors.len()
    );
    if status == WorkStatus::Failed {
        assert!(events.iter().any(|event| matches!(&event.content,
            EnvelopePayload::WorkState(work) if work.work_id == current.work_id
                && work.status == WorkStatus::Failed && work.error == Some(error(current.work_id)))));
    }
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.screen = None;
    if restored {
        app.session.restore(squad_tui::room_adapter::snapshot(
            &public_state,
            events.clone(),
        ));
    } else {
        app.session.snapshot = squad_tui::room_adapter::snapshot(&public_state, vec![]);
        for event in &events {
            app.session.reduce(
                FeedItem::Committed(event.clone()),
                FeedOrigin::Live,
                Duration::ZERO,
                &mut FxQueue::new(),
            );
        }
        // Ephemeral executor observations belong to live delivery only. They
        // are never persisted or synthesized into the reopened snapshot.
        for work in ancestors.iter().chain(std::iter::once(current)) {
            let work_status = if work.work_id == current.work_id {
                status.clone()
            } else {
                WorkStatus::Failed
            };
            let Target::Member(nick) = &work.target else {
                unreachable!()
            };
            let queue_depth = public_state
                .participants
                .iter()
                .find(|presence| &presence.nick == nick)
                .unwrap()
                .queue_depth;
            app.session.reduce(
                FeedItem::Presence(squad_core::router::envelope(
                    EventId::new(),
                    Actor::System,
                    vec![Recipient::Me],
                    EnvelopePayload::Presence(Presence {
                        nick: nick.clone(),
                        status: match &work_status {
                            WorkStatus::Running => PresenceStatus::Thinking,
                            WorkStatus::Failed => PresenceStatus::Error,
                            _ => PresenceStatus::Idle,
                        },
                        work_id: Some(work.work_id),
                        queue_depth,
                        error_code: (work_status == WorkStatus::Failed)
                            .then_some(ErrorCode::MODE_INVALID_OUTPUT),
                        observed_at: std::time::SystemTime::now().into(),
                    }),
                )),
                FeedOrigin::Live,
                Duration::ZERO,
                &mut FxQueue::new(),
            );
        }
    }
    assert_labels(&mut app, size, ancestors, current, &status, restored);
    assert_eq!(
        app.session.snapshot.events, events,
        "viewing lineage preserves all committed failures"
    );
}
async fn restored_lineage(size: (u16, u16)) {
    for status in [
        WorkStatus::Completed,
        WorkStatus::Running,
        WorkStatus::Failed,
    ] {
        for chain in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let (room, launcher, _server) = open(root.path()).await;
            let store = support::store(&launcher);
            let a = original(&room, &store).await;
            let b = failover(&store, &a, "member4");
            transition(
                &store,
                &b,
                if chain {
                    WorkStatus::Running
                } else {
                    status.clone()
                },
            );
            queued_independent_work(&store, &a);
            assert_checkpoint(
                &room,
                &launcher,
                size,
                std::slice::from_ref(&a),
                &b,
                if chain {
                    WorkStatus::Running
                } else {
                    status.clone()
                },
                false,
            )
            .await;
            room.shutdown().await.unwrap();
            drop(store);
            let (room, launcher, _server) = open(root.path()).await;
            // A -> B checkpoint is tested even in the eventual three-hop case.
            assert_checkpoint(
                &room,
                &launcher,
                size,
                std::slice::from_ref(&a),
                &b,
                if chain {
                    WorkStatus::Running
                } else {
                    status.clone()
                },
                true,
            )
            .await;
            if chain {
                let store = support::store(&launcher);
                let c = failover(&store, &b, "member2");
                transition(&store, &c, status.clone());
                assert_checkpoint(
                    &room,
                    &launcher,
                    size,
                    &[a.clone(), b.clone()],
                    &c,
                    status.clone(),
                    false,
                )
                .await;
                room.shutdown().await.unwrap();
                drop(store);
                let (room, launcher, _server) = open(root.path()).await;
                assert_checkpoint(&room, &launcher, size, &[a, b], &c, status.clone(), true).await;
                room.shutdown().await.unwrap();
            } else {
                room.shutdown().await.unwrap();
            }
        }
    }
}
#[tokio::test]
async fn durable_ordinary_replacement_restore_80x24() {
    restored_lineage((80, 24)).await;
}
#[tokio::test]
async fn durable_ordinary_replacement_restore_120x36() {
    restored_lineage((120, 36)).await;
}

async fn live_app(room: &RoomHandle, size: (u16, u16)) -> App {
    let public = room.try_state().await.unwrap();
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.screen = None;
    app.session.snapshot = squad_tui::room_adapter::snapshot(&public, vec![]);
    for event in support::page_all(room, 2).await {
        app.session.reduce(
            FeedItem::Committed(event),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
    }
    app
}
fn member_details(app: &mut App, size: (u16, u16), nick: &str) -> String {
    app.participant_details = true;
    app.composed.participants.focused = app
        .session
        .snapshot
        .context
        .roster
        .iter()
        .position(|candidate| candidate.as_str() == nick)
        .unwrap();
    draw(app, size)
}
async fn resync_live_lineage(size: (u16, u16)) {
    let root = tempfile::tempdir().unwrap();
    let (room, launcher, _server) = open(root.path()).await;
    let store = support::store(&launcher);
    let a = original(&room, &store).await;
    let b = failover(&store, &a, "member4");
    transition(&store, &b, WorkStatus::Completed);
    queued_independent_work(&store, &a);
    let mut app = live_app(&room, size).await;
    let before = member_details(&mut app, size, "member3");
    assert!(
        before.contains("replaced by member4"),
        "live lineage missing: {before}"
    );
    let public = room.try_state().await.unwrap();
    let predecessor = public
        .participants
        .iter()
        .find(|presence| presence.nick.as_str() == "member3")
        .unwrap();
    assert!(predecessor.work_id.is_none());
    assert_ne!(predecessor.status, PresenceStatus::Error);
    let events = support::page_all(&room, 2).await;
    // Resync this exact App through the real adapter; do not replace it with a
    // new controller or retain the old ephemeral error-presence WorkId.
    app.session
        .restore(squad_tui::room_adapter::snapshot(&public, events.clone()));
    app.expire(Duration::ZERO);
    let after = member_details(&mut app, size, "member3");
    assert!(
        after.contains("replaced by member4"),
        "resync lost durable lineage: {after}"
    );
    assert!(
        after.contains("q2"),
        "resync lost independent queue: {after}"
    );
    assert!(app.session.error_payload.is_none());
    assert!(app.pending.is_none());
    assert_eq!(app.session.snapshot.events, events);
    room.shutdown().await.unwrap();
}
async fn newer_work_owns_replaced_seat(size: (u16, u16)) {
    let root = tempfile::tempdir().unwrap();
    let (room, launcher, _server) = open(root.path()).await;
    let store = support::store(&launcher);
    let a = original(&room, &store).await;
    let b = failover(&store, &a, "member4");
    transition(&store, &b, WorkStatus::Completed);
    let mut app = live_app(&room, size).await;
    assert!(member_details(&mut app, size, "member3").contains("replaced by member4"));
    // Submit a genuinely new question through the public admission API, then
    // start its independently persisted work on the original physical seat.
    original(&room, &store).await;
    let newer = store
        .call(|db| {
            let id: String = db.query_row(
                "SELECT work_id FROM work WHERE target='member3' ORDER BY rowid DESC LIMIT 1",
                [],
                |row| row.get(0),
            )?;
            Ok(squad_store::work::template(db, id.parse().unwrap())?
                .unwrap()
                .0)
        })
        .unwrap();
    assert_ne!(newer.work_id, a.work_id);
    assert_ne!(newer.trigger_event_id, a.trigger_event_id);
    transition(&store, &newer, WorkStatus::Running);
    queued_independent_work(&store, &newer);
    let public = room.try_state().await.unwrap();
    let presence = public
        .participants
        .iter()
        .find(|presence| presence.nick.as_str() == "member3")
        .unwrap();
    assert_eq!(presence.work_id, Some(newer.work_id));
    assert_eq!(presence.queue_depth, 2);
    let events = support::page_all(&room, 2).await;
    let seen = app.session.snapshot.cursor;
    for event in events
        .iter()
        .filter(|event| seen.is_none_or(|cursor| event.commit.seq > cursor))
    {
        app.session.reduce(
            FeedItem::Committed(event.clone()),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
    }
    // Use the actual Core presence projection: the new Running identity and
    // queued count, not a fabricated old-seat Presence override.
    app.session.snapshot.participants = public.participants.clone();
    let live = member_details(&mut app, size, "member3");
    assert!(
        live.contains("thinking · q2"),
        "new running work and queue must own the seat: {live}"
    );
    assert!(
        !live.contains("replaced by member4"),
        "obsolete lineage hid unrelated active work: {live}"
    );
    app.session
        .restore(squad_tui::room_adapter::snapshot(&public, events.clone()));
    let resynced = member_details(&mut app, size, "member3");
    assert!(
        resynced.contains("thinking · q2"),
        "resync lost current work/queue: {resynced}"
    );
    assert!(
        !resynced.contains("replaced by member4"),
        "resync revived obsolete seat label: {resynced}"
    );
    assert!(app.pending.is_none());
    assert_eq!(app.session.snapshot.events, events);
    let id = a.work_id;
    let link = store
        .call(move |db| {
            Ok(db.query_row(
                "SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",
                [id.to_string()],
                |row| row.get::<_, String>(0),
            )?)
        })
        .unwrap();
    assert_eq!(
        link,
        b.work_id.to_string(),
        "new seat activity must preserve historical lineage"
    );
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn durable_ordinary_replacement_resync_80x24() {
    resync_live_lineage((80, 24)).await;
}
#[tokio::test]
async fn durable_ordinary_replacement_resync_120x36() {
    resync_live_lineage((120, 36)).await;
}
#[tokio::test]
async fn unrelated_running_work_owns_replaced_seat_80x24() {
    newer_work_owns_replaced_seat((80, 24)).await;
}
#[tokio::test]
async fn unrelated_running_work_owns_replaced_seat_120x36() {
    newer_work_owns_replaced_seat((120, 36)).await;
}
