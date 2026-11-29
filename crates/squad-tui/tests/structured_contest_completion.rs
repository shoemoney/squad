//! Structured judge work completes through contest artifacts, not standalone rulings.
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::{blow_it_up::*, tune::*, *};
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    session::{RoomSnapshot, Session},
    ui,
};
use std::time::Duration;

fn event(content: EnvelopePayload, seq: i64) -> CommittedEnvelope {
    let id = EventId::new();
    CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id,
            room_id: MainRoom::Main,
            correlation_id: id,
            causation_id: None,
            sender: Actor::System,
            recipients: vec![Recipient::Me],
            created_at: std::time::SystemTime::now().into(),
        },
        commit: CommitFields {
            seq: Cursor::new(seq).unwrap(),
            accepted_at: std::time::SystemTime::now().into(),
            commit_index: 0,
            commit_size: 1,
        },
        content,
    }
}
fn opened(contest: Option<ContestId>, material: CaseMaterial) -> EnvelopePayload {
    EnvelopePayload::CaseOpened(CaseOpened {
        case_id: CaseId::new(),
        judge_invocation_id: EventId::new(),
        work_id: Some(WorkId::new()),
        judge_model: Text::new("fixture/judge").unwrap(),
        material,
        debate_id: None,
        contest_id: contest,
    })
}
fn artifacts(
    kind: ContestKind,
    id: ContestId,
    name: &str,
    body: serde_json::Value,
) -> EnvelopePayload {
    EnvelopePayload::ContestArtifact(ContestArtifact {
        kind: Some(kind),
        round: Some(1),
        actor: Some(Actor::System),
        audience: Some(ArtifactAudience::Human),
        body: Some(body.clone()),
        contest_id: id,
        step_id: StepId::new(),
        artifact_kind: Text::new(name).unwrap(),
        work_id: None,
        source_refs: vec![],
        data: body,
    })
}
fn feed(session: &mut Session, e: CommittedEnvelope) {
    session.reduce(
        FeedItem::Committed(e),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
}
fn screen(session: Session, width: u16) -> String {
    let caps = TerminalCaps::resolve(
        |key| (key == "SQUAD_FX").then(|| "off".into()),
        true,
        (width, 24).into(),
    )
    .unwrap();
    let mut app = App::new(caps);
    app.session = session;
    let mut terminal = Terminal::new(TestBackend::new(width, 24)).unwrap();
    terminal
        .draw(|frame| ui::render(&mut app, frame, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect()
}

#[test]
fn tune_and_blow_it_up_reports_replace_internal_judging_in_live_and_restored_rooms() {
    for tune in [true, false] {
        let id = ContestId::new();
        let (state, done, material, report, expected) = if tune {
            let mut s = TuneState {
                contest_id: id,
                state_version: 1,
                state: TuneStatus::Scoring,
                step_id: Some(StepId::new()),
                round: 1,
                artifact_event_ids: vec![],
                terminal_reason: None,
            };
            let state = EnvelopePayload::TuneState(s.clone());
            s.state = TuneStatus::Complete;
            s.state_version = 2;
            s.step_id = None;
            let report = TuneReport {
                reason: "tuned".into(),
                result_line: "Tuned: 0.83 to 1.00".into(),
                winner: "c1".into(),
                prompt: "Be concise".into(),
                diff: "Added uncertainty".into(),
            };
            (
                state,
                EnvelopePayload::TuneState(s),
                CaseMaterial::Standalone {
                    messages: vec![ResolvedQuote {
                        event_id: EventId::new(),
                        author: Actor::System,
                        text: "{\"task\":\"Answer\",\"rubric\":[],\"cases\":[]}".into(),
                    }],
                    question: Text::new("tune.score").unwrap(),
                },
                artifacts(
                    ContestKind::Tune,
                    id,
                    "tune.report",
                    serde_json::to_value(report).unwrap(),
                ),
                "Tuned: 0.83 to 1.00",
            )
        } else {
            let mut s = BlowItUpState {
                contest_id: id,
                state_version: 1,
                state: BlowItUpStatus::Ruling,
                step_id: Some(StepId::new()),
                round: 1,
                artifact_event_ids: vec![],
                terminal_reason: None,
            };
            let state = EnvelopePayload::BlowItUpState(s.clone());
            s.state = BlowItUpStatus::Complete;
            s.state_version = 2;
            s.step_id = None;
            (
                state,
                EnvelopePayload::BlowItUpState(s),
                CaseMaterial::BlowItUp(BlowItUpCaseMaterial {
                    target: "Endpoint".into(),
                    scope: "Authentication".into(),
                    vectors: vec![],
                    tallies: BlowItUpTally { vectors: vec![] },
                    challenges: vec![],
                }),
                artifacts(
                    ContestKind::BlowItUp,
                    id,
                    "blow_it_up.report",
                    serde_json::json!({
                        "findings":[],"killed":[],"additions":[],"unchallenged":[],"skipped":[]
                    }),
                ),
                "No surviving findings were reported.",
            )
        };
        let events = vec![
            event(state, 1),
            event(opened(Some(id), material), 2),
            event(report, 3),
            event(done, 4),
        ];
        let mut session = Session::default();
        feed(&mut session, events[0].clone());
        assert!(session.active_contest(), "running mode must be active");
        for e in &events[1..] {
            feed(&mut session, e.clone());
        }
        assert!(
            !session.active_contest(),
            "terminal mode must release the room"
        );
        assert!(
            session.cases.is_empty(),
            "structured judges must use their mode view"
        );
        let snapshot = RoomSnapshot {
            events: events.clone(),
            ..Default::default()
        };
        for width in [80, 120] {
            let mut restored = Session::default();
            restored.restore(snapshot.clone());
            assert!(restored.cases.is_empty());
            assert!(!restored.active_contest());
            let text = screen(restored, width);
            assert!(text.contains(expected), "missing report at {width}: {text}");
            assert!(
                !text.contains("awaiting ruling"),
                "stale judging at {width}: {text}"
            );
        }
        let text = screen(session, 80);
        assert!(text.contains(expected), "missing live report: {text}");
        assert!(!text.contains("awaiting ruling"));
    }
}

#[test]
fn standalone_judges_still_wait_for_a_ruling() {
    let mut session = Session::default();
    feed(
        &mut session,
        event(
            opened(
                None,
                CaseMaterial::Standalone {
                    messages: vec![],
                    question: Text::new("Is this supported?").unwrap(),
                },
            ),
            1,
        ),
    );
    assert_eq!(session.cases.len(), 1);
    assert!(screen(session, 80).contains("awaiting ruling"));
}

#[test]
fn older_mode_states_cannot_clear_running_or_reopen_completed_contests() {
    let id = ContestId::new();
    let mut state = TuneState {
        contest_id: id,
        state_version: 2,
        state: TuneStatus::Scoring,
        step_id: None,
        round: 1,
        artifact_event_ids: vec![],
        terminal_reason: None,
    };
    let mut session = Session::default();
    feed(
        &mut session,
        event(EnvelopePayload::TuneState(state.clone()), 1),
    );
    state.state_version = 1;
    state.state = TuneStatus::Complete;
    feed(
        &mut session,
        event(EnvelopePayload::TuneState(state.clone()), 2),
    );
    assert!(session.active_contest());
    assert_eq!(
        session.contests[&id]
            .tune
            .state
            .as_ref()
            .unwrap()
            .state_version,
        2
    );
    state.state_version = 3;
    feed(
        &mut session,
        event(EnvelopePayload::TuneState(state.clone()), 3),
    );
    assert!(!session.active_contest());
    state.state_version = 2;
    state.state = TuneStatus::Scoring;
    feed(&mut session, event(EnvelopePayload::TuneState(state), 4));
    assert!(!session.active_contest());
    assert_eq!(
        session.contests[&id]
            .tune
            .state
            .as_ref()
            .unwrap()
            .state_version,
        3
    );
    assert_eq!(
        session.snapshot.events.len(),
        4,
        "stale state events remain in history"
    );
}

#[test]
fn wrapped_tune_states_preserve_versions_history_and_newer_updates() {
    let id = ContestId::new();
    let mut state = TuneState {
        contest_id: id,
        state_version: 2,
        state: TuneStatus::Scoring,
        step_id: None,
        round: 1,
        artifact_event_ids: vec![],
        terminal_reason: None,
    };
    let mut session = Session::default();
    feed(
        &mut session,
        event(EnvelopePayload::TuneState(state.clone()), 1),
    );

    for version in [1, 2] {
        let mut stale = state.clone();
        stale.state_version = version;
        stale.state = TuneStatus::Complete;
        feed(
            &mut session,
            event(
                EnvelopePayload::ContestState(ContestState::Tune(stale)),
                version as i64 + 1,
            ),
        );
        assert_eq!(
            session.contests[&id].tune.state.as_ref(),
            Some(&state),
            "stale or equal-version wrappers must not replace the typed widget"
        );
        assert_eq!(
            session.snapshot.context.active_contest,
            Some(ContestState::Tune(state.clone()))
        );
    }
    assert_eq!(
        session.snapshot.events.len(),
        3,
        "ignored wrappers stay in history"
    );

    for (seq, status) in [(4, TuneStatus::Mutating), (5, TuneStatus::Complete)] {
        state.state_version = seq as u64 - 1;
        state.state = status;
        feed(
            &mut session,
            event(
                EnvelopePayload::ContestState(ContestState::Tune(state.clone())),
                seq,
            ),
        );
        assert_eq!(session.contests[&id].tune.state.as_ref(), Some(&state));
        assert_eq!(
            session.contests[&id].state,
            Some(ContestState::Tune(state.clone()))
        );
        assert_eq!(session.active_contest(), status != TuneStatus::Complete);
    }
    assert_eq!(session.snapshot.events.len(), 5);
    assert_eq!(session.snapshot.cursor, Some(Cursor::new(5).unwrap()));
    assert!(screen(session, 80).contains("Complete"));
}

#[test]
fn restored_tune_uses_newer_authoritative_state_before_live_delivery() {
    for terminal in [false, true] {
        let id = ContestId::new();
        let mut state = TuneState {
            contest_id: id,
            state_version: 1,
            state: TuneStatus::Scoring,
            step_id: None,
            round: 1,
            artifact_event_ids: vec![],
            terminal_reason: None,
        };
        let mut snapshot = RoomSnapshot {
            events: vec![event(EnvelopePayload::TuneState(state.clone()), 1)],
            ..Default::default()
        };
        state.state_version = 2;
        state.state = if terminal {
            TuneStatus::Complete
        } else {
            TuneStatus::Mutating
        };
        snapshot.context.active_contest = Some(ContestState::Tune(state.clone()));

        let mut session = Session::default();
        session.restore(snapshot);
        assert_eq!(session.contests[&id].tune.state.as_ref(), Some(&state));
        assert_eq!(session.active_contest(), !terminal);

        // The event committed between the history and state reads arrives
        // after restore. Rejecting it must leave the already-updated widget.
        feed(
            &mut session,
            event(EnvelopePayload::TuneState(state.clone()), 2),
        );
        assert_eq!(session.contests[&id].tune.state.as_ref(), Some(&state));
        assert_eq!(session.active_contest(), !terminal);
        let text = screen(session, 80);
        assert!(
            text.contains(if terminal { "Complete" } else { "GENERATION 1" }),
            "stale restored Tune card: {text}"
        );
    }
}

#[test]
fn catch_up_for_an_older_contest_cannot_replace_the_restored_active_contest() {
    let mut old = TuneState {
        contest_id: ContestId::new(),
        state_version: 1,
        state: TuneStatus::Scoring,
        step_id: None,
        round: 1,
        artifact_event_ids: vec![],
        terminal_reason: None,
    };
    let mut active = old.clone();
    active.contest_id = ContestId::new();
    let mut snapshot = RoomSnapshot {
        events: vec![event(EnvelopePayload::TuneState(old.clone()), 1)],
        ..Default::default()
    };
    snapshot.context.active_contest = Some(ContestState::Tune(active.clone()));
    let mut session = Session::default();
    session.restore(snapshot);

    old.state_version = 2;
    old.state = TuneStatus::Mutating;
    feed(
        &mut session,
        event(EnvelopePayload::TuneState(old.clone()), 2),
    );
    assert_eq!(
        session.contests[&old.contest_id].tune.state.as_ref(),
        Some(&old)
    );
    assert_eq!(
        session.snapshot.context.active_contest,
        Some(ContestState::Tune(active.clone())),
        "catch-up progress must not take ownership from the restored contest"
    );

    old.state_version = 3;
    old.state = TuneStatus::Complete;
    feed(
        &mut session,
        event(EnvelopePayload::TuneState(old.clone()), 3),
    );
    assert_eq!(
        session.contests[&old.contest_id].tune.state.as_ref(),
        Some(&old)
    );
    // The restored version's delayed event is legitimately ignored. The old
    // contest's completion must not have cleared the authoritative owner.
    feed(
        &mut session,
        event(EnvelopePayload::TuneState(active.clone()), 4),
    );
    assert_eq!(
        session.snapshot.context.active_contest,
        Some(ContestState::Tune(active.clone()))
    );

    active.state_version = 2;
    active.state = TuneStatus::Mutating;
    feed(
        &mut session,
        event(EnvelopePayload::TuneState(active.clone()), 5),
    );
    assert_eq!(
        session.snapshot.context.active_contest,
        Some(ContestState::Tune(active.clone()))
    );
    active.state_version = 3;
    active.state = TuneStatus::Complete;
    feed(&mut session, event(EnvelopePayload::TuneState(active), 6));
    assert!(!session.active_contest());
}
