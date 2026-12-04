#[path = "support/nancy_view.rs"]
mod nancy_view;
#[test]
fn result_screen_80x24_and_140x42() {
    for (w, h) in [(80, 24), (140, 42)] {
        let screen = nancy_view::capture(w, h);
        assert!(screen.contains("capacity"), "{screen}");
        assert!(screen.contains("/save"), "{screen}");
        assert!(screen.contains("Ctrl+C"), "{screen}");
        assert!(screen.contains("when idle"), "{screen}");
        assert!(screen.contains("leave"), "{screen}");
        assert!(!screen.contains("/quit"), "{screen}");
        insta::assert_snapshot!(format!("nancy_{w}x{h}"), screen);
    }
}
#[test]
fn registered_result_wraps_every_row_at_80_columns() {
    use squad_protocol::*;
    use squad_tui::{
        composed::Composed,
        fx::{ColorTier, Palette, ThemeMode},
    };
    let session = nancy_view::session(NegativeNancyStatus::Complete);
    let id = *session.contests.keys().next().unwrap();
    for mode in [ThemeMode::Dark, ThemeMode::Light, ThemeMode::Mono] {
        let mut composed = Composed::default();
        composed.prepare(
            &session,
            80,
            &Palette::with_mode(ColorTier::TrueColor, mode),
        );
        let card = composed
            .transcript
            .message(id.to_string().parse().unwrap())
            .unwrap();
        assert!(card.widget_rows.iter().all(|l| l.width() <= 80));
        let text = card
            .widget_rows
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(!text.contains("/quit"), "{text}");
        for needle in [
            "Capacity fails",
            "round 1",
            "round 2",
            "REVISED PLAN",
            "Reasons this will fail",
            "What the author proposes to address",
            "Authenticate requests",
            "/save",
            "Ctrl+C when idle: leave",
        ] {
            assert!(text.contains(needle), "missing {needle}: {text}");
        }
    }
}

#[test]
fn saved_report_locator_hides_internal_uuid_directories_in_compact_view() {
    use squad_protocol::*;
    use squad_tui::{
        composed::Composed,
        fx::{ColorTier, Palette},
    };
    let path = "/tmp/sessions/01900000-0000-7000-8000-000000000009/results/01900000-0000-7000-8000-000000000010-nancy.md";
    let mut session = nancy_view::session(NegativeNancyStatus::Complete);
    let id = *session.contests.keys().next().unwrap();
    let view = session.contests.get_mut(&id).unwrap();
    for a in view
        .artifacts
        .values_mut()
        .chain(view.negative_nancy.artifacts.values_mut())
    {
        a.body.as_mut().unwrap()["finished"]["savedResultPath"] = serde_json::json!(path);
    }
    let artifact = session.contests[&id]
        .negative_nancy
        .artifacts
        .values()
        .next()
        .unwrap();
    let report: squad_protocol::negative_nancy::NegativeNancyReport =
        serde_json::from_value(artifact.body.clone().unwrap()).unwrap();
    let canonical = squad_core::export::negative_nancy::report_text(&report, true);
    assert!(canonical.contains(path), "{canonical}");
    let compact_report = squad_core::export::negative_nancy::report_text(&report, false);
    assert!(!compact_report.contains(path), "{compact_report}");
    assert!(!compact_report.contains("01900000-"), "{compact_report}");
    assert!(
        compact_report.contains("session folder"),
        "{compact_report}"
    );
    let mut composed = Composed::default();
    composed.prepare(&session, 80, &Palette::new(ColorTier::TrueColor));
    let card = composed
        .transcript
        .message(id.to_string().parse().unwrap())
        .unwrap();
    assert!(card.widget_rows.iter().all(|row| row.width() <= 80));
    let compact = card
        .widget_rows
        .iter()
        .map(|row| row.to_string().trim_end().to_owned())
        .collect::<Vec<_>>()
        .join("");
    assert!(
        compact.contains("Saved report: session folder"),
        "{compact}"
    );
    assert!(!compact.contains("01900000-"), "{compact}");
    assert!(!compact.contains("/tmp/sessions/"), "{compact}");
    assert!(
        !compact.contains("01900000-0000-7000-8000-000000000009"),
        "{compact}"
    );
}

#[test]
fn revision_failure_stays_visible_while_retry_timer_restarts() {
    use squad_protocol::*;
    use squad_tui::{
        fx::{FeedOrigin, FxQueue},
        session::Session,
    };
    use std::time::Duration;
    fn deliver(session: &mut Session, payload: EnvelopePayload, seq: i64) {
        let event = EventId::new();
        let now = DateTime::from(std::time::SystemTime::now());
        session.reduce(
            FeedItem::Committed(CommittedEnvelope {
                base: EnvelopeBase {
                    version: 1,
                    id: event,
                    room_id: MainRoom::Main,
                    correlation_id: event,
                    causation_id: None,
                    sender: Actor::System,
                    recipients: vec![],
                    created_at: now,
                },
                commit: CommitFields {
                    seq: Cursor::new(seq).unwrap(),
                    accepted_at: now,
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
    for (phase, code, message, reason) in [
        (
            NegativeNancyStatus::Revising,
            "NANCY_REVISION_RETRY",
            "ultra revision attempt 1 failed: timed out; retrying attempt 2. /stop cancels.",
            "timed out",
        ),
        (
            NegativeNancyStatus::Attacking,
            "NANCY_ATTACK_RETRY",
            "ultra critique attempt 1 failed: unknown repeated reason; retrying attempt 2. /stop cancels.",
            "unknown repeated reason",
        ),
        (
            NegativeNancyStatus::Attacking,
            "PROVIDER_RETRY",
            "Nancy critique ultra: attempt 1 failed because the reply included praise; reminder attempt 2 requests concrete failure reasons. /stop cancels.",
            "reply included praise",
        ),
    ] {
        for (width, height) in [(80, 24), (120, 36)] {
            use ratatui::{Terminal, backend::TestBackend, layout::Size};
            let mut app = squad_tui::app::App::new(
                squad_tui::fx::TerminalCaps::resolve(|_| None, false, Size::new(width, height))
                    .unwrap(),
            );
            app.session = nancy_view::session(phase);
            let id = *app.session.contests.keys().next().unwrap();
            app.session.snapshot.context.active_contest = app.session.contests[&id].state.clone();
            let work = WorkId::new();
            let mut state = WorkStateEvent {
                work_id: work,
                trigger_event_id: EventId::new(),
                target: Target::Member("ultra".parse().unwrap()),
                context_id: ContextId("main".into()),
                attempt: 0,
                status: WorkStatus::Queued,
                contest_id: Some(id),
                debate_id: None,
                case_id: None,
                error: None,
            };
            // Actual runtime lifecycle: the work remains queued/in flight while a
            // causal notice describes the retry; claims do not emit Running events.
            deliver(
                &mut app.session,
                EnvelopePayload::WorkState(state.clone()),
                1,
            );
            deliver(
                &mut app.session,
                EnvelopePayload::SystemNotice(SystemNotice {
                    code: code.parse().unwrap(),
                    text: message.parse().unwrap(),
                    work_id: Some(work),
                    debate_id: None,
                    case_id: None,
                    contest_id: Some(id),
                }),
                2,
            );
            deliver(&mut app.session, EnvelopePayload::SystemNotice(SystemNotice {
            code: "PROVIDER_LIMITS".parse().unwrap(),
            text: "each model has up to 3 min\nEach attempt: up to 180 s total.\nModel cooldown can add up to 180 s per attempt; generation remains capped at 180 s.".parse().unwrap(),
            work_id: Some(work), debate_id: None, case_id: None, contest_id: Some(id),
        }), 3);
            app.session.phase_notice = Some((id, "Nancy phase in progress".into()));
            assert!(app.session.error_payload.is_none());
            assert!(app.session.work_in_flight(work));
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal
                .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
                .unwrap();
            let buffer = terminal.backend().buffer();
            let text = (0..height)
                .map(|y| {
                    (0..width)
                        .map(|x| buffer[(x, y)].symbol())
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("\n");
            let compact = text.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(compact.contains("ultra"), "{text}");
            assert!(compact.contains(reason), "{text}");
            assert!(compact.contains("attempt 2"), "{text}");
            assert!(
                compact.contains("3 min") || compact.contains("180 s"),
                "{text}"
            );
            assert!(!compact.contains("10 min"), "{text}");
            assert!(compact.contains("/stop cancels"), "{text}");
            state.attempt = 2;
            state.status = WorkStatus::Completed;
            deliver(&mut app.session, EnvelopePayload::WorkState(state), 4);
            assert!(app.session.error_payload.is_none());
            assert!(
                squad_tui::widgets::negative_nancy::revision_retry_notice(&app.session).is_none()
            );
        }
    }
}
