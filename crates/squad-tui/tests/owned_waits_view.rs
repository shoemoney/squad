use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    session::Session,
    widgets::owned_waits,
};
use std::time::Duration;

fn deliver(session: &mut Session, payload: EnvelopePayload, at: DateTime) {
    let id = EventId::new();
    let seq = session.snapshot.events.len() as i64 + 1;
    session.reduce(
        FeedItem::Committed(CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id,
                room_id: MainRoom::Main,
                correlation_id: id,
                causation_id: None,
                sender: Actor::System,
                recipients: vec![],
                created_at: at,
            },
            commit: CommitFields {
                seq: Cursor::new(seq).unwrap(),
                accepted_at: at,
                commit_index: 0,
                commit_size: 1,
            },
            content: payload,
        }),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
}
fn setup(nancy: bool, waiting: bool, at: DateTime) -> (Session, ContestId) {
    let mut session = Session::default();
    let id = ContestId::new();
    let state = if nancy {
        ContestState::NegativeNancy(NegativeNancyState {
            contest_id: id,
            state_version: 1,
            state: if waiting {
                NegativeNancyStatus::WaitingForParticipants
            } else {
                NegativeNancyStatus::Attacking
            },
            step_id: None,
            round: 1,
            artifact_event_ids: vec![],
            terminal_reason: None,
            finished: None,
        })
    } else {
        ContestState::BassAckwardsPrd(BassAckwardsPrdState {
            contest_id: id,
            state_version: 1,
            state: if waiting {
                BassAckwardsPrdStatus::WaitingForParticipants
            } else {
                BassAckwardsPrdStatus::BuildingTrees
            },
            step_id: None,
            round: 0,
            artifact_event_ids: vec![],
            terminal_reason: None,
        })
    };
    deliver(
        &mut session,
        EnvelopePayload::ContestState(state.clone()),
        at,
    );
    session.snapshot.context.active_contest = Some(state);
    (session, id)
}
fn work(session: &mut Session, contest: ContestId, at: DateTime) -> WorkStateEvent {
    let work = WorkStateEvent {
        work_id: WorkId::new(),
        trigger_event_id: EventId::new(),
        target: Target::Member("super".parse().unwrap()),
        context_id: ContextId("main".into()),
        attempt: 0,
        status: WorkStatus::Queued,
        contest_id: Some(contest),
        debate_id: None,
        case_id: None,
        error: None,
    };
    deliver(session, EnvelopePayload::WorkState(work.clone()), at);
    work
}
fn notice(
    session: &mut Session,
    contest: ContestId,
    work: Option<WorkId>,
    code: &str,
    text: &str,
    at: DateTime,
) {
    deliver(
        session,
        EnvelopePayload::SystemNotice(SystemNotice {
            code: code.parse().unwrap(),
            text: text.parse().unwrap(),
            work_id: work,
            contest_id: Some(contest),
            case_id: None,
            debate_id: None,
        }),
        at,
    );
}
fn capture(session: &mut Session, w: u16, h: u16) -> String {
    use ratatui::{Terminal, backend::TestBackend, layout::Size};
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(w, h)).unwrap());
    app.session = std::mem::take(session);
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    let text = (0..h)
        .map(|y| {
            (0..w)
                .map(|x| terminal.backend().buffer()[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    *session = app.session;
    text
}
#[test]
fn owned_cost_receipt_wait_has_actor_elapsed_limit_and_clears() {
    let base = DateTime::from(std::time::SystemTime::now()) - Duration::from_secs(35);
    let now = base + Duration::from_secs(35);
    for nancy in [false, true] {
        for (w, h) in [(80, 24), (120, 36)] {
            let (mut session, id) = setup(nancy, false, base);
            let mut current = work(&mut session, id, base);
            notice(
                &mut session,
                id,
                Some(current.work_id),
                "COST_RECEIPT_WAIT",
                "Waiting for cost receipt from super (generation finished; lookup limit 15 s). /stop cancels.",
                base + Duration::from_secs(25),
            );
            let text = owned_waits::receipt_notice(&session, now).unwrap();
            assert!(text.contains("0:10 / 15s"), "{text}");
            let screen = capture(&mut session, w, h);
            assert!(
                screen.contains("super: waiting for cost receipt")
                    && screen.contains("15s")
                    && screen.contains("/stop cancels"),
                "{screen}"
            );
            notice(
                &mut session,
                id,
                Some(current.work_id),
                "COST_RECEIPT_DONE",
                "Cost receipt lookup finished for super: charge recorded.",
                now,
            );
            assert!(owned_waits::receipt_notice(&session, now).is_none());
            current.status = WorkStatus::Completed;
            deliver(&mut session, EnvelopePayload::WorkState(current), now);
            assert!(owned_waits::receipt_notice(&session, now).is_none());
        }
    }
}
#[test]
fn owned_participant_barrier_names_work_and_keeps_total_wait_age() {
    let base = DateTime::from(std::time::SystemTime::now()) - Duration::from_secs(35);
    let now = base + Duration::from_secs(35);
    for nancy in [false, true] {
        for (w, h) in [(80, 24), (120, 36)] {
            let (mut session, id) = setup(nancy, true, base);
            notice(
                &mut session,
                id,
                None,
                "PARTICIPANTS_WAIT",
                "Waiting for earlier replies: super (queued; no deadline until it starts). No overall time limit; /stop cancels.",
                base + Duration::from_secs(2),
            );
            notice(
                &mut session,
                id,
                None,
                "PARTICIPANTS_WAIT",
                "Waiting for earlier replies: super (running; deadline 09:45:00 UTC). No overall time limit; /stop cancels.",
                base + Duration::from_secs(30),
            );
            assert!(
                owned_waits::participant_notice(&session, now)
                    .unwrap()
                    .starts_with("Waiting 0:35")
            );
            let screen = capture(&mut session, w, h);
            assert!(
                screen.contains("earlier replies: super")
                    && screen.contains("No overall time limit")
                    && screen.contains("/stop cancels"),
                "{screen}"
            );
        }
    }
}
#[test]
fn owned_retry_clock_uses_durable_attempt_not_progress_tick_or_late_receipt() {
    let base = DateTime::from(std::time::SystemTime::now());
    let (mut session, id) = setup(false, false, base);
    let current = work(&mut session, id, base);
    let record = |attempt, start| UsageRecord {
        provider_metadata: Default::default(),
        work_id: current.work_id,
        attempt,
        target: current.target.clone(),
        context_id: current.context_id.clone(),
        provider_request_id: None,
        model: "fixture/free".parse().unwrap(),
        started_at: start,
        ended_at: None,
        outcome: UsageOutcome::Unknown,
        usage: None,
        estimated_cost_usd: None,
        debate_id: None,
        case_id: None,
        contest_id: Some(id),
        response_model: None,
        day: "2026-12-04".into(),
    };
    notice(
        &mut session,
        id,
        Some(current.work_id),
        "PRD_STEP_RETRY",
        "super: PRD tree repair attempt 2; invalid node. /stop cancels.",
        base + Duration::from_secs(20),
    );
    deliver(
        &mut session,
        EnvelopePayload::UsageRecord(record(2, base + Duration::from_secs(21))),
        base + Duration::from_secs(21),
    );
    notice(
        &mut session,
        id,
        Some(current.work_id),
        "PROVIDER_LIMITS",
        "each model has up to 3 min\nEach attempt: up to 180 s total",
        base + Duration::from_secs(21),
    );
    notice(
        &mut session,
        id,
        Some(current.work_id),
        "PROVIDER_LIMITS",
        "super: no response for 10s\nEach attempt: up to 180 s total",
        base + Duration::from_secs(30),
    );
    deliver(
        &mut session,
        EnvelopePayload::UsageRecord(record(1, base)),
        base + Duration::from_secs(33),
    );
    let text = owned_waits::timed_work_notice(
        &session,
        current.work_id,
        "PRD tree repair".into(),
        base + Duration::from_secs(35),
    );
    assert!(text.starts_with("0:14 / 3 min"), "{text}");
    session.snapshot.events.retain(|event| !matches!(&event.content,EnvelopePayload::SystemNotice(notice) if notice.code.as_str()=="PRD_STEP_RETRY"));
    let normal = owned_waits::generation_notice(&session, base + Duration::from_secs(35)).unwrap();
    assert!(
        normal.starts_with("0:14 / 3 min")
            && normal.contains("PRD building trees")
            && normal.contains("super"),
        "{normal}"
    );
}

#[test]
fn long_owned_wait_keeps_details_and_stop_controls_visible() {
    let base = DateTime::from(std::time::SystemTime::now()) - Duration::from_secs(35);
    for (w, h) in [(80, 24), (120, 36)] {
        let (mut session, id) = setup(false, false, base);
        let current = work(&mut session, id, base);
        notice(
            &mut session,
            id,
            Some(current.work_id),
            "PROVIDER_LIMITS",
            "each model has up to 3 min\nEach attempt: up to 180 s total",
            base,
        );
        notice(
            &mut session,
            id,
            Some(current.work_id),
            "PRD_STEP_RETRY",
            &format!(
                "super: PRD tree repair attempt 2; {}",
                "unknown source reference; ".repeat(15)
            ),
            base + Duration::from_secs(2),
        );
        let screen = capture(&mut session, w, h);
        assert!(
            screen.contains("super: PRD tree repair")
                && screen.contains("F7 details")
                && screen.contains("/stop cancels"),
            "{screen}"
        );
    }
}

fn f7_details(session: Session, width: u16, height: u16) -> (String, String) {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
    app.guided.enabled = false;
    app.session = session;
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let details = app
        .transient
        .clone()
        .expect("F7 must open details for the current call");
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content
        .chunks(width as usize)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    (details, screen)
}
#[test]
fn review_tie_provider_retry_f7_shows_full_cause_and_private_evidence_path() {
    for (width, height) in [(80, 24), (120, 36)] {
        let at = DateTime::from(std::time::SystemTime::now());
        let (mut session, id) = setup(false, false, at);
        let work = work(&mut session, id, at);
        notice(
            &mut session,
            id,
            Some(work.work_id),
            "PROVIDER_RETRY",
            "PRD merge: reply ended before completion; trying a repair. Full cause and reply: /tmp/rejections/prd/rejected.json",
            at,
        );
        let (details, screen) = f7_details(session, width, height);
        let visible = screen
            .replace('│', " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for text in [
            "reply ended before completion",
            "/tmp/rejections/prd/rejected.json",
        ] {
            assert!(details.contains(text), "{details}");
            assert!(visible.contains(text), "{screen}");
        }
    }
}
#[test]
fn review_tie_provider_terminal_f7_names_private_archive_failure() {
    for (width, height) in [(80, 24), (120, 36)] {
        let at = DateTime::from(std::time::SystemTime::now());
        let (mut session, id) = setup(false, false, at);
        let mut work = work(&mut session, id, at);
        work.attempt = 2;
        work.status = WorkStatus::Failed;
        work.error=Some(serde_json::from_value(serde_json::json!({"code":"JUDGE_INVALID_MODE_OUTPUT","text":"The reply ended before completion. Private rejection evidence could not be saved (PermissionDenied).","retryable":false,"workId":work.work_id,"contestId":id})).unwrap());
        deliver(&mut session, EnvelopePayload::WorkState(work), at);
        let (details, screen) = f7_details(session, width, height);
        let visible = screen
            .replace('│', " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for text in ["reply ended before completion", "PermissionDenied"] {
            assert!(details.contains(text), "{details}");
            assert!(visible.contains(text), "{screen}");
        }
    }
}
