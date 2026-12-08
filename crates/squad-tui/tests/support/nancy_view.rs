#![allow(dead_code)]
use squad_protocol::{negative_nancy::*, *};
pub fn session(status: NegativeNancyStatus) -> squad_tui::session::Session {
    let id: ContestId = "01900000-0000-7000-8000-000000000001".parse().unwrap();
    let event: EventId = "01900000-0000-7000-8000-000000000002".parse().unwrap();
    let reason = RankedReason {
        reason_id: "R1".parse().unwrap(),
        title: "Capacity fails under bursts".parse().unwrap(),
        severity: Severity::High,
        occurrences: vec![
            ReasonOccurrence {
                member: "alpha".parse().unwrap(),
                round: 1,
                after_revision: false,
                evidence: "The plan has no peak-demand limit.".parse().unwrap(),
            },
            ReasonOccurrence {
                member: "beta".parse().unwrap(),
                round: 2,
                after_revision: true,
                evidence: "The revision still leaves overload unbounded."
                    .parse()
                    .unwrap(),
            },
        ],
        member_count: 2,
        already_raised: 1,
        status: ReasonStatus::Survived,
    };
    let finished = NancyFinished {
        saved_result_path: Some("plan-nancy.md".into()),
        revised_plan: "Authenticate requests; stage release; monitor capacity.".into(),
        surviving_reasons: vec![reason.clone()],
    };
    let report = NegativeNancyReport {
        reasons: vec![reason],
        revision: NegativeNancyRevision {
            plan: finished.revised_plan.parse().unwrap(),
            dispositions: vec![NancyDisposition {
                reason_id: "R1".parse().unwrap(),
                addressed: false,
                why: "Capacity evidence is not yet available.".parse().unwrap(),
            }],
        },
        labelled_replies: vec![],
        forfeits: vec![],
        summary: "1 failure reason remains. Review capacity before release.".into(),
        finished: finished.clone(),
    };
    let state = NegativeNancyState {
        contest_id: id,
        state_version: 12,
        state: status,
        step_id: None,
        round: 7,
        artifact_event_ids: vec![event],
        terminal_reason: status
            .is_terminal()
            .then(|| "Review capacity before release.".parse().unwrap()),
        finished: (status == NegativeNancyStatus::Complete).then_some(finished),
    };
    let mut view = squad_tui::session::ContestView {
        state: Some(ContestState::NegativeNancy(state.clone())),
        ..Default::default()
    };
    view.negative_nancy
        .apply(EventId::new(), &EnvelopePayload::NegativeNancyState(state));
    if status == NegativeNancyStatus::Complete {
        let a = ContestArtifact {
            kind: Some(ContestKind::NegativeNancy),
            round: Some(7),
            actor: Some(Actor::System),
            audience: Some(ArtifactAudience::Human),
            body: Some(serde_json::to_value(report).unwrap()),
            contest_id: id,
            step_id: StepId::new(),
            artifact_kind: "negative_nancy.report".parse().unwrap(),
            work_id: None,
            source_refs: vec![],
            data: serde_json::json!({}),
        };
        view.negative_nancy
            .apply(event, &EnvelopePayload::ContestArtifact(a.clone()));
        view.artifacts.insert(event, a);
    }
    let mut session = squad_tui::session::Session::default();
    session.contests.insert(id, view);
    session
}
pub fn capture(width: u16, height: u16) -> String {
    use ratatui::{Terminal, backend::TestBackend, layout::Size};
    let mut app = squad_tui::app::App::new(
        squad_tui::fx::TerminalCaps::resolve(|_| None, false, Size::new(width, height)).unwrap(),
    );
    app.session = session(NegativeNancyStatus::Complete);
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, std::time::Duration::ZERO))
        .unwrap();
    let b = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| b[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
