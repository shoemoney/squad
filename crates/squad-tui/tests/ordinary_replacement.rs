//! Neutral committed failover fixtures follow router/failover.rs ordering:
//! terminal predecessor, queued successor, MODEL_FAILOVER in one commit.
//! Patch changes physical target/context while retaining trigger identity.
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
};
use std::time::Duration;

fn feed_group(app: &mut App, payloads: Vec<EnvelopePayload>) {
    let correlation = EventId::new();
    let start = app.session.snapshot.cursor.map_or(1, |c| c.get() + 1);
    let size = payloads.len() as u32;
    for (index, content) in payloads.into_iter().enumerate() {
        let now = std::time::SystemTime::now().into();
        // Core queued() correlates to the original trigger; terminal() and
        // MODEL_FAILOVER correlate to the executor's completion request.
        let event_correlation = match &content {
            EnvelopePayload::WorkState(work) if work.status == WorkStatus::Queued => {
                work.trigger_event_id
            }
            _ => correlation,
        };
        app.session.reduce(
            FeedItem::Committed(CommittedEnvelope {
                base: EnvelopeBase {
                    version: 1,
                    id: EventId::new(),
                    room_id: MainRoom::Main,
                    correlation_id: event_correlation,
                    causation_id: None,
                    sender: Actor::System,
                    recipients: vec![Recipient::Me],
                    created_at: now,
                },
                commit: CommitFields {
                    seq: Cursor::new(start + index as i64).unwrap(),
                    accepted_at: now,
                    commit_index: index as u32,
                    commit_size: size,
                },
                content,
            }),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
    }
}
fn state(
    id: WorkId,
    trigger: EventId,
    nick: &str,
    status: WorkStatus,
    error: Option<ErrorPayload>,
) -> WorkStateEvent {
    WorkStateEvent {
        work_id: id,
        trigger_event_id: trigger,
        target: Target::Member(nick.parse().unwrap()),
        context_id: ContextId(format!("followup:{trigger}:{nick}")),
        attempt: if status == WorkStatus::Queued { 0 } else { 1 },
        status,
        error,
        debate_id: None,
        case_id: None,
        contest_id: None,
    }
}
fn patch_failure(work: WorkId) -> ErrorPayload {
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
                key: "e".into(),
                label: "Edit a fresh brief; keep the saved result".into(),
                selected: false,
                action: RecoveryAction::Edit,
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
        details: serde_json::json!({"patchFailedModel":"fixture/member3"}),
    });
    error
}
fn app(width: u16, height: u16) -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
    app.guided.screen = None;
    app.session.snapshot.context.roster = (0..5)
        .map(|i| format!("member{i}").parse().unwrap())
        .collect();
    app
}
fn presence(app: &mut App, nick: &str, work: WorkId, status: PresenceStatus) {
    feed_group(
        app,
        vec![EnvelopePayload::Presence(Presence {
            nick: nick.parse().unwrap(),
            status,
            work_id: Some(work),
            queue_depth: 0,
            error_code: (nick == "member3").then_some(ErrorCode::MODE_INVALID_OUTPUT),
            observed_at: std::time::SystemTime::now().into(),
        })],
    );
}
fn frame(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(width))
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn preserves_patch_decision(width: u16, height: u16) {
    let mut app = app(width, height);
    let work = WorkId::new();
    let error = patch_failure(work);
    let mut expected = error.recovery.clone();
    // UI presentation records its stable recommendation without replacing
    // any of the producer's Patch repair options or details.
    expected.as_mut().unwrap().details["recommendedIndex"] = serde_json::json!(2);
    feed_group(
        &mut app,
        vec![EnvelopePayload::WorkState(state(
            work,
            EventId::new(),
            "member3",
            WorkStatus::Failed,
            Some(error),
        ))],
    );
    presence(&mut app, "member3", work, PresenceStatus::Error);
    app.expire(Duration::ZERO);
    assert_eq!(
        app.session.error_payload.as_ref().unwrap().recovery,
        expected
    );
    let visible = frame(&mut app, width, height);
    assert!(
        !visible.contains("Reply failed · choose what to do"),
        "Patch was turned into ordinary retry: {visible}"
    );
    assert!(app.pending.is_none());
}
fn successor_retires_predecessor(width: u16, height: u16, complete: bool) {
    let mut app = app(width, height);
    let trigger = EventId::new();
    let predecessor = WorkId::new();
    let successor = WorkId::new();
    feed_group(
        &mut app,
        vec![EnvelopePayload::WorkState(state(
            predecessor,
            trigger,
            "member3",
            WorkStatus::Running,
            None,
        ))],
    );
    feed_group(
        &mut app,
        vec![
            EnvelopePayload::WorkState(state(
                predecessor,
                trigger,
                "member3",
                WorkStatus::Failed,
                Some(patch_failure(predecessor)),
            )),
            EnvelopePayload::WorkState(state(
                successor,
                trigger,
                "member4",
                WorkStatus::Queued,
                None,
            )),
            EnvelopePayload::SystemNotice(SystemNotice {
                code: "MODEL_FAILOVER".parse().unwrap(),
                text: "member3 could not answer. member4 is patching instead."
                    .parse()
                    .unwrap(),
                work_id: Some(predecessor),
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        ],
    );
    presence(&mut app, "member3", predecessor, PresenceStatus::Error);
    feed_group(
        &mut app,
        vec![EnvelopePayload::WorkState(state(
            successor,
            trigger,
            "member4",
            if complete {
                WorkStatus::Completed
            } else {
                WorkStatus::Running
            },
            None,
        ))],
    );
    presence(
        &mut app,
        "member4",
        successor,
        if complete {
            PresenceStatus::Idle
        } else {
            PresenceStatus::Thinking
        },
    );
    app.expire(Duration::ZERO);
    assert!(
        app.session.error_payload.is_none(),
        "replaced predecessor still owns live error"
    );
    let visible = frame(&mut app, width, height);
    assert!(visible.contains("replaced"), "{visible}");
    assert!(
        !visible.contains("Reply failed · choose what to do"),
        "{visible}"
    );
    assert!(app.pending.is_none());
    // The historical failure and its lineage remain available in saved events.
    assert!(app.session.snapshot.events.iter().any(|e| matches!(&e.content, EnvelopePayload::WorkState(s) if s.work_id == predecessor && s.error.is_some())));
}
#[test]
fn patch_recovery_is_not_overwritten_80x24() {
    preserves_patch_decision(80, 24);
}
#[test]
fn patch_recovery_is_not_overwritten_120x36() {
    preserves_patch_decision(120, 36);
}
#[test]
fn completed_patch_replacement_retires_predecessor_80x24() {
    successor_retires_predecessor(80, 24, true);
}
#[test]
fn completed_patch_replacement_retires_predecessor_120x36() {
    successor_retires_predecessor(120, 36, true);
}
#[test]
fn running_patch_replacement_retires_predecessor_80x24() {
    successor_retires_predecessor(80, 24, false);
}
#[test]
fn running_patch_replacement_retires_predecessor_120x36() {
    successor_retires_predecessor(120, 36, false);
}

#[test]
fn an_unrelated_completed_reply_does_not_retire_the_failure() {
    for (width, height) in [(80, 24), (120, 36)] {
        let mut app = app(width, height);
        let trigger = EventId::new();
        let failed = WorkId::new();
        feed_group(
            &mut app,
            vec![EnvelopePayload::WorkState(state(
                failed,
                trigger,
                "member3",
                WorkStatus::Failed,
                Some(patch_failure(failed)),
            ))],
        );
        // Same question and a later completed member are insufficient evidence:
        // there is no durable MODEL_FAILOVER link from this failed work.
        feed_group(
            &mut app,
            vec![EnvelopePayload::WorkState(state(
                WorkId::new(),
                trigger,
                "member4",
                WorkStatus::Completed,
                None,
            ))],
        );
        presence(&mut app, "member3", failed, PresenceStatus::Error);
        app.expire(Duration::ZERO);
        assert_eq!(
            app.session.error_payload.as_ref().unwrap().work_id,
            Some(failed)
        );
        assert!(!frame(&mut app, width, height).contains("(replaced)"));
    }
}

#[test]
fn ambiguous_queued_successors_cannot_retire_a_failure() {
    for (width, height) in [(80, 24), (120, 36)] {
        let mut app = app(width, height);
        let trigger = EventId::new();
        let failed = WorkId::new();
        feed_group(
            &mut app,
            vec![
                EnvelopePayload::WorkState(state(
                    failed,
                    trigger,
                    "member3",
                    WorkStatus::Failed,
                    Some(patch_failure(failed)),
                )),
                EnvelopePayload::WorkState(state(
                    WorkId::new(),
                    trigger,
                    "member4",
                    WorkStatus::Queued,
                    None,
                )),
                EnvelopePayload::WorkState(state(
                    WorkId::new(),
                    trigger,
                    "member2",
                    WorkStatus::Queued,
                    None,
                )),
                EnvelopePayload::SystemNotice(SystemNotice {
                    code: "MODEL_FAILOVER".parse().unwrap(),
                    text: "member3 could not answer. member4 is patching instead."
                        .parse()
                        .unwrap(),
                    work_id: Some(failed),
                    debate_id: None,
                    case_id: None,
                    contest_id: None,
                }),
            ],
        );
        presence(&mut app, "member3", failed, PresenceStatus::Error);
        app.expire(Duration::ZERO);
        assert_eq!(
            app.session.error_payload.as_ref().unwrap().work_id,
            Some(failed)
        );
        assert!(!frame(&mut app, width, height).contains("(replaced)"));
    }
}

#[test]
fn replaced_member_retains_other_queued_work_count_120x36() {
    let (width, height) = (120, 36);
    let mut app = app(width, height);
    let trigger = EventId::new();
    let predecessor = WorkId::new();
    let successor = WorkId::new();
    feed_group(
        &mut app,
        vec![
            EnvelopePayload::WorkState(state(
                predecessor,
                trigger,
                "member3",
                WorkStatus::Failed,
                Some(patch_failure(predecessor)),
            )),
            EnvelopePayload::WorkState(state(
                successor,
                trigger,
                "member4",
                WorkStatus::Queued,
                None,
            )),
            EnvelopePayload::SystemNotice(SystemNotice {
                code: "MODEL_FAILOVER".parse().unwrap(),
                text: "member3 could not answer. member4 is patching instead."
                    .parse()
                    .unwrap(),
                work_id: Some(predecessor),
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        ],
    );
    feed_group(
        &mut app,
        vec![EnvelopePayload::WorkState(state(
            successor,
            trigger,
            "member4",
            WorkStatus::Completed,
            None,
        ))],
    );
    // The predecessor's stale error presence can carry an authoritative queue
    // count for independent work on the same physical seat.
    for _ in 0..2 {
        feed_group(
            &mut app,
            vec![EnvelopePayload::WorkState(state(
                WorkId::new(),
                EventId::new(),
                "member3",
                WorkStatus::Queued,
                None,
            ))],
        );
    }
    feed_group(
        &mut app,
        vec![EnvelopePayload::Presence(Presence {
            nick: "member3".parse().unwrap(),
            status: PresenceStatus::Error,
            work_id: Some(predecessor),
            queue_depth: 2,
            error_code: Some(ErrorCode::MODE_INVALID_OUTPUT),
            observed_at: std::time::SystemTime::now().into(),
        })],
    );
    presence(&mut app, "member4", successor, PresenceStatus::Idle);
    app.expire(Duration::ZERO);
    let visible = frame(&mut app, width, height);
    assert!(visible.contains("replaced"), "{visible}");
    assert!(
        visible.contains("q2"),
        "independent queue depth was hidden: {visible}"
    );
    assert!(app.session.error_payload.is_none());
    assert!(app.pending.is_none());
}
