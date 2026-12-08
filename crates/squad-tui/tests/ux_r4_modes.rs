use ratatui::{buffer::Buffer, layout::Rect};
use serde_json::json;
use squad_protocol::*;
use squad_tui::{
    fx::{ColorTier, Palette},
    widgets::{
        bass_ackwards_prd, blow_it_up, census, crosscheck, debate, decide, forecast, forge, grill,
        negotiate, probe, readback, survey, tune,
    },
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
fn census_has_no_invented_estimate_or_viewport_height() {
    let v = census::CensusView::default();
    let area = Rect::new(0, 0, 80, 24);
    let mut b = Buffer::empty(area);
    let r = census::render(&v, area, &mut b, &Palette::new(ColorTier::NoColor));
    assert!(!screen(&b).contains("Estimate unavailable"));
    assert_eq!(r.content_height, 1);
}
#[test]
fn census_sources_are_counts_and_height_tracks_wrapping() {
    let id = EventId::new();
    let mut v = census::CensusView::default();
    v.plans.push(CensusPlan {
        contest_id: ContestId::new(),
        version: 1,
        text: Text::new("a longer word ".repeat(30)).unwrap(),
        source_event_ids: vec![id],
    });
    assert!(v.text().contains("Sources: 1 committed events"));
    assert!(!v.text().contains(&id.to_string()));
    for width in [40, 80] {
        let area = Rect::new(0, 0, width, 100);
        let mut b = Buffer::empty(area);
        let r = census::render(&v, area, &mut b, &Palette::new(ColorTier::NoColor));
        let expected = ratatui::widgets::Paragraph::new(v.text())
            .wrap(ratatui::widgets::Wrap { trim: false })
            .line_count(width);
        assert_eq!(r.content_height, expected);
    }
    let mut buffer = Buffer::empty(Rect::new(0, 0, 80, 24));
    for cell in &mut buffer.content {
        cell.set_symbol("x");
    }
    let original = buffer.clone();
    census::render(
        &v,
        Rect::new(0, 10, 80, 0),
        &mut buffer,
        &Palette::new(ColorTier::NoColor),
    );
    assert_eq!(
        buffer, original,
        "an empty viewport must not paint above its origin"
    );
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
fn debate_missing_scores_are_dashes_and_score_columns_are_padded() {
    let s = debate_state();
    let mut v = debate::DebateView::from(&s);
    v.banner_mode = squad_core::banner::BannerMode::Off;
    v.rounds[0].scoring = debate::Scoring::Accepted(DebateRoundScore {
        debate_id: s.debate_id,
        case_id: s.case_id.unwrap(),
        round: 1,
        scores: Some(std::collections::BTreeMap::from([(
            s.debaters[0].clone(),
            RoundScore {
                score: 9,
                reason: "why".into(),
            },
        )])),
        tally: Default::default(),
        reason: None,
    });
    let area = Rect::new(0, 0, 80, 80);
    let mut b = Buffer::empty(area);
    debate::render(&v, area, &mut b, &Palette::new(ColorTier::NoColor));
    let text = screen(&b);
    assert!(text.contains("alpha  9 :  — beta · tally — : —"));
}
#[test]
fn debate_tug_bar_is_omitted_when_labels_cannot_fit() {
    let mut s = debate_state();
    s.debaters = [
        "averylongmembername".parse().unwrap(),
        "anotherlongmembername".parse().unwrap(),
    ];
    let mut v = debate::DebateView::from(&s);
    v.banner_mode = squad_core::banner::BannerMode::Off;
    v.tally = Some(std::collections::BTreeMap::from([
        (s.debaters[0].clone(), 9),
        (s.debaters[1].clone(), 10),
    ]));
    let area = Rect::new(0, 0, 40, 100);
    let mut b = Buffer::empty(area);
    let r = debate::render(&v, area, &mut b, &Palette::new(ColorTier::NoColor));
    assert!(r.tug_bar.is_empty());
    assert!(screen(&b).contains("9 : 10"));
}
#[test]
fn grill_generic_fallback_does_not_invent_typed_facts() {
    let mut v = grill::GrillView::new("", vec![]);
    v.state = "WAITING_FOR_PARTICIPANTS".into();
    let area = Rect::new(0, 0, 80, 24);
    let mut b = Buffer::empty(area);
    grill::render(&v, area, &mut b, &Palette::new(ColorTier::NoColor));
    let text = screen(&b);
    assert!(!text.contains("WAITING_FOR_PARTICIPANTS"));
    assert!(!text.contains("Leader @ ·"));
    assert!(!text.contains("questions asked 0"));
    assert!(!text.contains("plan v0"));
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
fn tune_counts_current_step_and_does_not_claim_result_while_reporting() {
    let s: TuneState = serde_json::from_value(state_json("EXECUTING")).unwrap();
    let mut v = tune::View {
        state: Some(s.clone()),
        ..Default::default()
    };
    let mut a = artifact(s.contest_id, "tune.execute", json!({}));
    a.step_id = s.step_id.unwrap();
    v.artifacts.insert(EventId::new(), a);
    v.artifacts.insert(
        EventId::new(),
        artifact(s.contest_id, "tune.execute", json!({})),
    );
    assert!(tune::render(&v).contains(&"Executions complete: 1".into()));
    v.state.as_mut().unwrap().state = TuneStatus::Reporting;
    assert!(!tune::render(&v).contains(&"RESULT".into()));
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
fn crosscheck_empty_state_has_no_accept_hint_and_body_uses_default_foreground() {
    let mut v = crosscheck::CrosscheckView::default();
    assert!(!v.lines().iter().any(|l| l.to_string().contains("/accept")));
    let area = Rect::new(0, 0, 80, 24);
    let mut b = Buffer::empty(area);
    crosscheck::render(&v, area, &mut b, &Palette::new(ColorTier::TrueColor));
    assert!(
        b.content
            .iter()
            .all(|c| c.fg == ratatui::style::Color::Reset)
    );
    let contest_id = ContestId::new();
    let plan_id = PlanId::new();
    let cell = CrosscheckCell {
        cell_id: CellId::new(),
        key: "single:one".into(),
        items: vec![Text::new("one").unwrap()],
        originators: vec![],
        reviewer: None,
    };
    v.grid = Some(CrosscheckGrid {
        contest_id,
        plan_id,
        plan_version: 1,
        grid_version: 1,
        items: vec![],
        cells: vec![cell.clone()],
        omitted: vec![],
    });
    assert!(
        v.lines()
            .iter()
            .any(|l| l.to_string().contains(" · open · "))
    );
    v.reviews.insert(
        cell.cell_id,
        CrosscheckCellReview {
            cell_id: cell.cell_id,
            status: CrosscheckDisposition::Inapplicable,
            citation: None,
            reason: Text::new("not relevant").unwrap(),
            proposed_fix: None,
        },
    );
    assert!(
        v.lines()
            .iter()
            .any(|l| l.to_string().contains(" · inapplicable · "))
    );
    v.report = Some(CrosscheckReport {
        contest_id,
        plan_id,
        plan_version: 1,
        grid_version: 1,
        ledger: vec![CrosscheckLedgerCell {
            cell,
            review: None,
            challenges: vec![],
            ruling: None,
            acceptance_event_id: Some(EventId::new()),
        }],
        omitted: vec![],
        residual_risks: vec![],
        failed_inventories: vec![],
        failed_reviewers: vec![],
        failed_auditors: vec![],
        audits_complete: true,
        audit_clean: true,
        bounded_stop: true,
    });
    assert!(
        v.lines()
            .iter()
            .any(|l| l.to_string().contains(" · human accepted · "))
    );
}
#[test]
fn crosscheck_samples_and_stop_facts_use_words() {
    let id = ContestId::new();
    let plan = PlanId::new();
    let nick: MemberNick = "auditor".parse().unwrap();
    let mut v = crosscheck::CrosscheckView::default();
    v.audits.insert(
        nick.clone(),
        CrosscheckAudit {
            contest_id: id,
            work_id: WorkId::new(),
            auditor: nick,
            sample: vec![CellId::new()],
            response: CrosscheckAuditResponse {
                audits: vec![],
                missed_case: CrosscheckMissedCase {
                    case: Text::new("none").unwrap(),
                    reason: Text::new("none").unwrap(),
                    proposed_fix: Text::new("none").unwrap(),
                },
            },
        },
    );
    v.report = Some(CrosscheckReport {
        contest_id: id,
        plan_id: plan,
        plan_version: 1,
        grid_version: 1,
        ledger: vec![],
        omitted: vec![],
        residual_risks: vec![],
        failed_inventories: vec![],
        failed_reviewers: vec![],
        failed_auditors: vec![],
        audits_complete: true,
        audit_clean: false,
        bounded_stop: true,
    });
    let text = v
        .lines()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("1 sampled closures"));
    assert!(!text.contains("/5"));
    assert!(text.contains("not clean"));
    assert!(text.contains("bounded stop: reached"));
    assert!(!text.contains("false"));
    assert!(!text.contains("true"));
    assert!(!text.contains("/accept"));
    v.state = Some(CrosscheckState {
        contest_id: id,
        plan_id: plan,
        plan_version: 1,
        grid_version: 1,
        state_version: 1,
        status: CrosscheckStatus::Complete,
        step_id: None,
        terminal_reason: None,
    });
    assert!(v.lines().iter().any(|l| l.to_string().contains("/accept")));
}
#[test]
fn survey_graphics_follow_real_wrapped_text_at_80_and_40() {
    let mut v = survey::SurveyView::default();
    let tally = SurveyTally {
        agree: 2,
        disagree: 1,
        unsure: 1,
        missing: 0,
    };
    v.apply(&EnvelopePayload::SurveySelection(SurveySelection{contest_id:ContestId::new(),step_id:StepId::new(), tallies:vec![SurveyClaimMap{claim_id:"c1".into(),first:tally.clone(),final_tally:tally,not_revoted:vec![],switches:vec![],bands:vec![]}],claims:vec![serde_json::from_value(json!({"claimId":"c1","claim":("w".repeat(29)+" ").repeat(22),"agreeReasons":[],"disagreeReasons":[],"unsureReasons":[]})).unwrap()]}));
    for width in [80, 40] {
        let area = Rect::new(0, 0, width, 200);
        let mut b = Buffer::empty(area);
        let palette = Palette::new(ColorTier::NoColor);
        let (_, banner, graphics) =
            survey::render_geometry_with_palette(&v, area, &mut b, &palette);
        let rows = squad_tui::markdown::rendered_lines(&v.text(), usize::from(width));
        let expected = rows.len() as u16;
        assert_eq!(graphics[0].1.y, banner.height + expected + 1);
        let mut expected_buf = Buffer::empty(area);
        use ratatui::widgets::Widget;
        for (i, row) in rows.into_iter().enumerate() {
            row.render(
                Rect::new(0, banner.height + i as u16, width, 1),
                &mut expected_buf,
            );
        }
        for y in banner.height..banner.height + expected {
            for x in 0..width {
                assert_eq!(b[(x, y)].symbol(), expected_buf[(x, y)].symbol());
            }
        }
    }
}
#[test]
fn survey_palette_honors_mono_and_light_and_retains_vote_labels() {
    let tally = SurveyTally {
        agree: 2,
        disagree: 1,
        unsure: 1,
        missing: 0,
    };
    let mut v = survey::SurveyView::default();
    v.apply(&EnvelopePayload::SurveySelection(SurveySelection {
        contest_id: ContestId::new(),
        step_id: StepId::new(),
        claims: vec![],
        tallies: vec![SurveyClaimMap {
            claim_id: "c1".into(),
            first: tally.clone(),
            final_tally: tally,
            not_revoted: vec![],
            switches: vec![],
            bands: vec![],
        }],
    }));
    for mode in [
        squad_tui::fx::ThemeMode::Mono,
        squad_tui::fx::ThemeMode::Light,
    ] {
        let p = Palette::with_mode(ColorTier::TrueColor, mode);
        let area = Rect::new(0, 0, 80, 50);
        let mut b = Buffer::empty(area);
        survey::render_geometry_with_palette(&v, area, &mut b, &p);
        let colors = [
            ratatui::style::Color::Reset,
            p.role(squad_tui::fx::Role::Success),
            p.role(squad_tui::fx::Role::Error),
            p.role(squad_tui::fx::Role::Warning),
        ];
        assert!(b.content.iter().all(|c| colors.contains(&c.fg)));
        for label in ["AGREE 2", "DISAGREE 1", "UNSURE 1", "MISSING 0"] {
            assert!(screen(&b).contains(label));
        }
    }
}
#[test]
fn blow_it_up_has_no_empty_headings_or_pending_survivors() {
    assert_eq!(blow_it_up::render(&Default::default()), vec!["BLOW IT UP"]);
}
#[test]
fn blow_it_up_latest_report_and_palette_roles() {
    use squad_protocol::blow_it_up::Severity;
    for mode in [
        squad_tui::fx::ThemeMode::Light,
        squad_tui::fx::ThemeMode::Dark,
        squad_tui::fx::ThemeMode::Mono,
    ] {
        let p = Palette::with_mode(ColorTier::TrueColor, mode);
        assert_eq!(
            blow_it_up::severity_color_with_palette(Severity::High, &p),
            p.role(squad_tui::fx::Role::Warning)
        );
    }
    let mut v = blow_it_up::View::default();
    for (n, title) in [(1, "old"), (2, "new")] {
        let a = artifact(
            ContestId::new(),
            "blow_it_up.report",
            json!({"findings":[],"additions":[{"vectorId":"v1","title":title,"targetQuote":"quote","exploit":"path","severity":"high","likelihood":"likely","blastRadius":"service","addition":true}],"unchallenged":[],"killed":[],"skipped":[]}),
        );
        v.artifacts.insert(
            format!("01900000-0000-7000-8000-{n:012}").parse().unwrap(),
            a,
        );
    }
    let text = blow_it_up::render(&v).join("\n");
    assert!(text.contains("new"));
    assert!(!text.contains("old"));
    assert_eq!(text.matches("BLOW IT UP").count(), 1);
    assert!(text.contains("WHAT SURVIVED"));
    assert!(
        blow_it_up::terminal_report(&v)
            .iter()
            .any(|l| l.to_string().contains("new"))
    );
}
#[test]
fn negotiate_wraps_words_newlines_and_graphemes_in_both_layouts() {
    let mut v = negotiate::View::default();
    for table in 1..=2 {
        v.artifacts.insert(EventId::new(),artifact(ContestId::new(),"negotiate.turn",json!({"table":table,"round":1,"counterpart":false,"actor":"alpha","body":{"message":"alpha bravo charlie\nnext 👩‍👩‍👧‍👦 family message with several ordinary words repeated repeatedly"}})));
    }
    for width in [80, 140] {
        let rows = negotiate::render_width(&v, width);
        assert!(!rows.contains(&"PREP".into()));
        assert!(rows.iter().all(|s| !s.contains('\n')));
        assert!(
            rows.iter()
                .all(|s| unicode_width::UnicodeWidthStr::width(s.as_str()) <= width)
        );
    }
}
#[test]
fn negotiate_empty_messages_and_wide_words_remain_readable() {
    let mut v = negotiate::View::default();
    for table in 1..=2 {
        v.artifacts.insert(EventId::new(),artifact(ContestId::new(),"negotiate.turn",json!({"table":table,"round":1,"actor":"alpha","counterpart":false,"body":{"message":if table==1 {"".into()} else {"abcdefghij ".repeat(30)}}})));
    }
    let rows = negotiate::render_width(&v, 140);
    assert!(rows.iter().any(|s| s.contains("(no message)")));
    assert!(
        rows.iter()
            .filter(|s| s.contains("│"))
            .all(|s| s.split('│').all(|cell| cell
                .split_whitespace()
                .all(|word| !word.starts_with("abc") || word == "abcdefghij")))
    );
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
fn forecast_heading_and_actor_are_evidence_based() {
    let s: ForecastState = serde_json::from_value(state_json("AGGREGATING")).unwrap();
    let mut v = forecast::View {
        state: Some(s.clone()),
        ..Default::default()
    };
    v.artifacts.insert(EventId::new(),artifact(s.contest_id,"forecast.estimate",json!({"probabilityPct":40,"rationale":"reason","baseRate":{"referenceClass":"rate","ratePct":null},"factors":[{"direction":"up","text":"one"},{"direction":"down","text":"two"},{"direction":"up","text":"three"}]})));
    assert!(!forecast::render(&v).contains(&"POOLED".into()));
    assert!(forecast::render(&v).contains(&"Estimate: 40%".into()));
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
fn probe_check_precedes_its_result_rows() {
    let mut v = probe::ProbeView {
        banner_mode: Some(squad_core::banner::BannerMode::Off),
        ..Default::default()
    };
    v.report=Some(serde_json::from_value(json!({"decisionTree":{"root":"root","nodes":{"root":{"kind":"check","checkId":CellId::new(),"measurement":"signal","branches":{"yes":"missing"},"unexpected":"other"}}},"predictionMatrix":{},"discardedChecks":[],"inseparableGroups":[],"limitations":[]})).unwrap());
    let area = Rect::new(0, 0, 80, 50);
    let mut b = Buffer::empty(area);
    probe::render(&v, area, &mut b, &Palette::new(ColorTier::NoColor));
    let text = screen(&b);
    assert!(text.find("check ").unwrap() < text.find("Result yes").unwrap());
}
#[test]
fn forge_does_not_call_unordered_receipts_ranking_or_show_empty_sections() {
    assert_eq!(
        forge::render(&Default::default()),
        ["FORGE", "Waiting for committed state"]
    );
    let mut v = forge::View::default();
    v.artifacts.insert(
        EventId::new(),
        artifact(ContestId::new(), "forge.rank", json!({})),
    );
    let rows = forge::render(&v);
    assert!(!rows.contains(&"RANKING".into()));
    assert!(rows.contains(&"BALLOTS".into()));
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
fn readback_rewrites_need_changes_and_identify_round() {
    let s: ReadbackState = serde_json::from_value(state_json("REWRITING")).unwrap();
    let mut v = readback::View {
        state: Some(s.clone()),
        ..Default::default()
    };
    v.artifacts.insert(
        EventId::new(),
        artifact(
            s.contest_id,
            "readback.rewrite",
            json!({"spec":"unchanged","changes":[]}),
        ),
    );
    assert!(!readback::render(&v).contains(&"REWRITE".into()));
    v.artifacts.insert(
        EventId::new(),
        artifact(
            s.contest_id,
            "readback.rewrite",
            json!({"spec":"new","changes":[{"entryId":"1","before":"old","after":"new"}]}),
        ),
    );
    assert!(readback::render(&v).contains(&"REWRITE · ROUND 1".into()));
}
#[test]
fn decide_has_no_empty_row_or_phantom_matrix_toggle() {
    let s: DecideState = serde_json::from_value(state_json("PREFLIGHT")).unwrap();
    let mut v = decide::View {
        state: Some(s),
        ..Default::default()
    };
    let before = decide::render(&v);
    assert!(!before.iter().any(String::is_empty));
    assert!(!before.contains(&"OPTIONS".into()));
    v.toggle();
    assert_eq!(before, decide::render(&v));
}
#[test]
fn loading_modes_have_visible_content_at_80_columns() {
    let rows = [
        tune::render(&Default::default()),
        bass_ackwards_prd::render(&Default::default()),
        forecast::render(&Default::default()),
        forge::render(&Default::default()),
        decide::render(&Default::default()),
        readback::render(&Default::default()),
        negotiate::render(&Default::default()),
        blow_it_up::render(&Default::default()),
    ];
    for lines in rows {
        assert!(!lines.is_empty());
        assert!(lines.iter().all(|s| !s.trim().is_empty()));
    }
    let area = Rect::new(0, 0, 80, 24);
    let palette = Palette::new(ColorTier::NoColor);
    for name in ["census", "debate", "grill", "survey", "probe", "crosscheck"] {
        let mut b = Buffer::empty(area);
        match name {
            "census" => {
                census::render(&Default::default(), area, &mut b, &palette);
            }
            "debate" => {
                let mut v = debate::DebateView::from(&debate_state());
                v.banner_mode = squad_core::banner::BannerMode::Off;
                debate::render(&v, area, &mut b, &palette);
            }
            "grill" => {
                grill::render(&Default::default(), area, &mut b, &palette);
            }
            "survey" => {
                survey::render(&Default::default(), area, &mut b);
            }
            "probe" => {
                probe::render(&Default::default(), area, &mut b, &palette);
            }
            _ => crosscheck::render(&Default::default(), area, &mut b, &palette),
        }
        assert!(!screen(&b).trim().is_empty(), "{name}");
    }
}

#[test]
fn leftover_human_step_reports_progress_and_readable_title() {
    let p = parser::PendingHuman {
        contest_id: ContestId::new(),
        kind: ContestKind::Readback,
        state_version: 1,
        choices: vec![],
        outcome_labels: vec![],
        step_id: StepId::new(),
        prompt: "Choose readings".into(),
        items: vec!["one".into(), "two".into(), "three".into()],
        answers: [(1, "a".into()), (2, "b".into())].into(),
    };
    let rows = squad_tui::widgets::human_step::lines(&p);
    assert!(rows.contains(&"2 of 3 answered".into()));
    let mut p = p;
    p.kind = ContestKind::BassAckwardsPrd;
    assert_eq!(
        squad_tui::widgets::human_step::lines(&p)[0],
        "BASS ACKWARDS PRD"
    );
}

#[test]
fn leftover_tournament_unknown_fields_are_absent() {
    let v = squad_tui::widgets::tournament::TournamentView::new(
        "",
        vec![squad_tui::widgets::tournament::Entrant {
            nick: "a".into(),
            ..Default::default()
        }],
    );
    let mut b = Buffer::empty(Rect::new(0, 0, 80, 24));
    squad_tui::widgets::tournament::render(&v, b.area, &mut b, &Palette::new(ColorTier::NoColor));
    let text = screen(&b);
    assert!(!text.contains("Judge "));
    assert!(!text.contains("round 0"));
    assert!(!text.contains("survivors "));
    assert!(!text.contains("trophies 0"));
}

#[test]
fn leftover_forge_without_judge_names_ballot_fallback() {
    let mut r: squad_protocol::forge::ForgeReport = serde_json::from_value(json!({
        "winner":"a", "reason":"original_won", "body":"Draft", "tally":{"scores":[],"bestOriginal":"a","fusers":[],"maxWords":100},
        "sources":{}, "provenance":[], "notes":[], "handledFlaws":[], "verdict":null,
        "skipped":[], "ballotMaps":{}
    })).unwrap();
    for reason in ["original_won", "no_fusion"] {
        r.reason = reason.into();
        let text = squad_core::export::forge::report(&r);
        assert!(text.contains("No judge ruling"));
        assert!(text.contains("highest-ballot draft by @a"));
        assert!(!text.contains("No fusion beat it"));
        let a = artifact(
            ContestId::new(),
            "forge.report",
            serde_json::to_value(&r).unwrap(),
        );
        assert!(
            squad_tui::widgets::contest_status::terminal_report(&EnvelopePayload::ContestArtifact(
                a
            ))
            .unwrap()
            .contains("No judge ruling")
        );
    }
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
fn leftover_readback_uses_one_phase_and_report_title() {
    let s: ReadbackState = serde_json::from_value(state_json("INTERPRETING")).unwrap();
    let rows = readback::lines(&s);
    assert_eq!(rows.len(), 2);
    assert!(rows[1].contains("READINGS"));
    assert!(!rows.join("\n").contains("interpreting"));
}

#[test]
fn leftover_readback_report_has_one_title() {
    let s: ReadbackState = serde_json::from_value(state_json("COMPLETE")).unwrap();
    let mut v = readback::View {
        state: Some(s.clone()),
        ..Default::default()
    };
    v.artifacts.insert(EventId::new(), artifact(s.contest_id, "readback.report", json!({"rounds":[],"rawAnswers":[],"finalSpec":"Spec","reason":"converged","lastRewriteNotReadBack":false,"convergence":[]})));
    let rows = readback::render(&v);
    assert_eq!(
        rows.iter()
            .filter(|s| s.trim_start_matches('#').trim() == "READBACK")
            .count(),
        1
    );
}

#[test]
fn leftover_tune_phase_is_not_repeated_for_generation_or_stop() {
    let s: TuneState = serde_json::from_value(state_json("SCORING")).unwrap();
    let mut v = tune::View {
        state: Some(s.clone()),
        ..Default::default()
    };
    v.artifacts.insert(EventId::new(), artifact(s.contest_id, "tune.generation", json!({"generation":1,"scores":{"P1":8.0},"best":"P1","champion":"P1","promoted":false})));
    assert_eq!(
        tune::render(&v)
            .iter()
            .filter(|s| s.to_uppercase().starts_with("GENERATION 1"))
            .count(),
        1
    );
    v.state.as_mut().unwrap().state = TuneStatus::Stopped;
    assert!(!tune::render(&v).contains(&"Stopped".into()));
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

#[test]
fn leftover_decide_report_has_one_title() {
    let s: DecideState = serde_json::from_value(state_json("COMPLETE")).unwrap();
    let mut v = decide::View {
        state: Some(s.clone()),
        ..Default::default()
    };
    v.artifacts.insert(EventId::new(),artifact(s.contest_id,"decide.report",json!({"proposers":{},"options":[],"rubric":{"kept":[],"dropped":[]},"matrix":{"cells":[],"ranking":[],"margin":0.,"winner":"O1","leaveOneOut":[],"flips":[],"robust":true,"memberSupport":0},"explanation":null,"skipped":[]})));
    let rows = decide::render(&v);
    assert!(
        rows.iter().any(|s| s == "OPTIONS"),
        "report must be decoded"
    );
    assert_eq!(rows.iter().filter(|s| s.as_str() == "DECIDE").count(), 1);
}
