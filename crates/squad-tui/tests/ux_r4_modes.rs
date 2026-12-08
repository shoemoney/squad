use ratatui::{buffer::Buffer, layout::Rect};
use serde_json::json;
use squad_protocol::*;
use squad_tui::{
    fx::{ColorTier, Palette},
    widgets::{bass_ackwards_prd, debate, forecast, forge, grill, negotiate, probe},
};
fn screen(buf: &Buffer) -> String {
    (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn state_json(status: &str) -> serde_json::Value {
    json!({"contestId": ContestId::new(), "stateVersion": 2, "state": status, "stepId": StepId::new(), "round": 1, "artifactEventIds": [], "terminalReason": null})
}
fn artifact(id: ContestId, kind: &str, body: serde_json::Value) -> ContestArtifact {
    ContestArtifact {
        kind: None,
        round: Some(1),
        actor: None,
        audience: Some(ArtifactAudience::Human),
        body: Some(body),
        contest_id: id,
        step_id: StepId::new(),
        artifact_kind: Text::new(kind).unwrap(),
        work_id: None,
        source_refs: vec![],
        data: json!({}),
    }
}
fn debate_state() -> DebateState {
    DebateState {
        debate_id: DebateId::new(),
        state: DebateStatus::RoundRunning,
        debaters: ["alpha".parse().unwrap(), "beta".parse().unwrap()],
        round: 1,
        total_rounds: 2,
        judge_model: "fixture/judge".into(),
        judge_requested: true,
        state_version: 1,
        terminal_reason: None,
        case_id: Some(CaseId::new()),
        case_ids: vec![],
    }
}
fn committed(content: EnvelopePayload) -> CommittedEnvelope {
    CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
            causation_id: None,
            sender: Actor::Judge,
            recipients: vec![Recipient::Me],
            created_at: std::time::SystemTime::now().into(),
        },
        content,
        commit: CommitFields {
            seq: Cursor::new(1).unwrap(),
            accepted_at: "2026-11-29T00:00:00Z".parse().unwrap(),
            commit_index: 0,
            commit_size: 1,
        },
    }
}
fn completed() -> CompletedGeneration {
    CompletedGeneration {
        generation: GenerationIdentity {
            message_id: MessageId::new(),
            work_id: WorkId::new(),
            trigger_event_id: EventId::new(),
            attempt: 1,
        },
        model: Text::new("fixture/judge").unwrap(),
        finish_reason: FinishReason::Stop,
        usage: None,
    }
}
#[test]
fn debate_pending_requires_completed_round_and_live_score_wait() {
    let mut s = debate_state();
    let v = debate::DebateView::from(&s);
    assert_ne!(v.rounds[0].scoring, debate::Scoring::Pending);
    s.state = DebateStatus::Completed;
    let v = debate::DebateView::from(&s);
    assert_ne!(v.rounds[0].scoring, debate::Scoring::Pending);
}
#[test]
fn grill_missing_turn_does_not_suppress_survival_and_bad_answer_does_not_drop_later_answers() {
    let mut v = grill::GrillView::new("leader", vec![]);
    let id = ContestId::new();
    let s = GrillState {
        contest_id: id,
        state: GrillStatus::Complete,
        state_version: 1,
        round: 1,
        total_rounds: 1,
        leader: "leader".parse().unwrap(),
        griller_order: vec![],
        turn: 9,
        plan_version: 1,
        questions_asked: 1,
        passed: 0,
        terminal_reason: Some("survived".into()),
    };
    assert!(matches!(
        v.apply_event(&committed(EnvelopePayload::GrillState(s))),
        Some(squad_tui::fx::FxCue::GrillSurvived { .. })
    ));
    let question = committed(EnvelopePayload::GrillQuestion(GrillQuestion {
        contest_id: id,
        round: 1,
        turn: 0,
        griller: "asker".parse().unwrap(),
        leader: "leader".parse().unwrap(),
        plan_version: 1,
        angle: "cost".into(),
        questions: vec!["Who pays?".into()],
    }));
    v.apply_event(&question);
    v.apply_event(&committed(EnvelopePayload::GrillAnswer(GrillAnswer {
        contest_id: id,
        round: 1,
        turn: 0,
        leader: "leader".parse().unwrap(),
        question_event_id: question.base.id,
        answers: vec![
            GrillAnswerItem {
                question_index: 99,
                answer: "bad".into(),
                plan_changes: "bad".into(),
            },
            GrillAnswerItem {
                question_index: 0,
                answer: "users".into(),
                plan_changes: "price".into(),
            },
        ],
    })));
    match &v.turns[0].content {
        grill::TurnContent::Questions(items) => assert_eq!(items[0].answer, "users"),
        _ => panic!("questions lost"),
    }
}
#[test]
fn prd_omits_empty_sections_and_ignores_stale_state() {
    assert!(
        bass_ackwards_prd::render(&Default::default())
            .iter()
            .all(
                |s| !["DONE FIRST", "MERGED PRD", "CHECKS", "0 trees (collapsed)"]
                    .contains(&s.as_str())
            )
    );
    let s: BassAckwardsPrdState = serde_json::from_value(state_json("PREFLIGHT")).unwrap();
    let mut v = bass_ackwards_prd::View::default();
    v.apply(
        EventId::new(),
        &EnvelopePayload::BassAckwardsPrdState(s.clone()),
    );
    let mut old = s.clone();
    old.state_version = 1;
    v.apply(EventId::new(), &EnvelopePayload::BassAckwardsPrdState(old));
    assert_eq!(v.state.unwrap().state_version, 2);
}
#[test]
fn prd_unknown_decision_is_not_a_rejection() {
    let mut v = bass_ackwards_prd::View::default();
    v.artifacts.insert(
        EventId::new(),
        artifact(
            ContestId::new(),
            "bass_ackwards_prd.revise",
            json!({"decisions":[{"verdict":"defer","ref":"R1","reason":"unsure"}]}),
        ),
    );
    let rows = bass_ackwards_prd::render(&v).join("\n");
    assert!(rows.contains("unknown"));
    assert!(!rows.contains('✗'));
}
#[test]
fn forecast_bar_handles_reversed_and_nonfinite_ranges() {
    let mut a = squad_protocol::forecast::ForecastAggregate {
        probabilities_pct: vec![40],
        sorted_log_odds: vec![],
        k: 0,
        trimmed_log_odds: vec![],
        l: 0.,
        p: 0.4,
        s: 0.,
        low: 1.2,
        high: -0.3,
        minimum_pct: 40,
        maximum_pct: 40,
        split: None,
    };
    assert!(forecast::bar(&a).contains('█'));
    a.low = f64::NAN;
    a.high = f64::INFINITY;
    assert!(!forecast::bar(&a).contains('░'));
}
#[test]
fn probe_replay_dedupes_by_event_and_missing_tree_is_explicit() {
    let mut v = probe::ProbeView::default();
    let e = committed(EnvelopePayload::ProbeExplanation(ProbeOutput {
        contest_id: ContestId::new(),
        step_id: StepId::new(),
        completed: completed(),
        data: ProbeExplanation {
            explanation: Text::new("idea").unwrap(),
            key_assumption: Text::new("assumption").unwrap(),
            limitations: vec![],
        },
    }));
    v.apply(&e);
    v.apply(&e);
    assert_eq!(v.explanations.len(), 1);
    let check = committed(EnvelopePayload::ProbeCheck(ProbeOutput {
        contest_id: ContestId::new(),
        step_id: StepId::new(),
        completed: completed(),
        data: ProbeCheck {
            check: Text::new("inspect").unwrap(),
            procedure: Text::new("look").unwrap(),
            measurement: Text::new("signal").unwrap(),
            outcomes: vec![],
            effort: Text::new("minute").unwrap(),
            safety_notes: vec![],
        },
    }));
    let prediction = committed(EnvelopePayload::ProbePrediction(ProbeOutput {
        contest_id: ContestId::new(),
        step_id: StepId::new(),
        completed: completed(),
        data: ProbePrediction {
            predictions: vec![],
        },
    }));
    for event in [&check, &prediction] {
        v.apply(event);
        v.apply(event);
    }
    assert_eq!(v.checks.len(), 1);
    assert_eq!(v.predictions.len(), 1);
    v.report=Some(serde_json::from_value(json!({"decisionTree":{"root":"missing","nodes":{}},"predictionMatrix":{},"discardedChecks":[],"inseparableGroups":[],"limitations":[]})).unwrap());
    v.banner_mode = Some(squad_core::banner::BannerMode::Off);
    let area = Rect::new(0, 0, 80, 50);
    let mut b = Buffer::empty(area);
    probe::render(&v, area, &mut b, &Palette::new(ColorTier::NoColor));
    assert!(screen(&b).contains("Decision tree incomplete"));
}
#[test]
fn forge_no_judge_means_no_fusion_claim() {
    let mut v = forge::View::default();
    let body = json!({"winner":"alpha","reason":"unjudged","body":"Draft retained","tally":{"scores":[],"bestOriginal":"alpha","fusers":[],"maxWords":200},"provenance":[],"sources":{},"handledFlaws":[],"notes":[],"verdict":null,"skipped":[],"ballotMaps":{}});
    let report = validation::decode::<squad_protocol::forge::ForgeReport>(&body);
    assert!(report.is_ok(), "{report:?}");
    v.artifacts.insert(
        EventId::new(),
        artifact(ContestId::new(), "forge.report", body),
    );
    let text = forge::render(&v).join("\n");
    assert!(text.contains("Draft retained"));
    assert!(!text.contains("No fusion beat it"));
}
#[test]
fn leftover_negotiate_terminal_report_does_not_lose_first_rows_without_state() {
    let mut v = negotiate::View::default();
    let a = artifact(
        ContestId::new(),
        "negotiate.report",
        json!({"setup":{"packVersion":"v1","ourSide":"us","counterpart":"them","participants":[],"models":{},"prompts":{},"rounds":1,"tables":[],"roomWords":100,"planWords":100,"redactionTokens":[]},"tables":[],"skipped":["keep this row"], "maps":{}, "brief":null,"packages":{},"playbook":null,"counts":{},"noRehearsalEvidence":true}),
    );
    v.artifacts.insert(EventId::new(), a);
    // A terminal report API must preserve its first evidence row without a state header.
    let narrow = negotiate::terminal_report(&v, 10).join(" ");
    assert!(narrow.contains("Rehearsal: 0 tables"), "{narrow}");
    assert!(
        negotiate::terminal_report(&v, 80)
            .iter()
            .any(|s| s == "Rehearsal: 0 tables")
    );
    assert!(
        negotiate::terminal_report(&v, 80)
            .iter()
            .any(|s| s == "Skipped: keep this row")
    );
}

#[test]
fn leftover_census_report_does_not_schedule_an_unavailable_estimate_overlay() {
    use squad_tui::{
        fx::{FeedOrigin, FxQueue},
        session::Session,
    };
    let report = CensusReport {
        contest_id: ContestId::new(),
        pass: 1,
        plan_version: 1,
        gaps: vec![],
        additions: vec![],
        missing: vec![],
        input_gap_ids: vec![],
        f1: 0,
        f2: 0,
        formula_branch: Text::new("zero_doubletons").unwrap(),
        unseen: 0.,
        estimate_low: Some(0.),
        estimate_high: Some(0.),
        discovery: vec![],
    };
    let mut session = Session::default();
    let mut queue = FxQueue::new();
    session.reduce(
        FeedItem::Committed(committed(EnvelopePayload::CensusReport(report.clone()))),
        FeedOrigin::Live,
        std::time::Duration::ZERO,
        &mut queue,
    );
    assert!(
        queue.pop_front().is_none(),
        "the widget already renders the accepted estimate"
    );
    assert_eq!(
        session.census[&report.contest_id].reports[0].estimate_low,
        Some(0.)
    );
}
