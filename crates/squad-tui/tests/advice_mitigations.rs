use ratatui::{buffer::Buffer, layout::Rect};
use squad_core::export::result::{self, ResultMeta};
use squad_protocol::ContestKind;
use squad_tui::{
    fx::ColorTier,
    widgets::grill::{GrillView, PlanVersion},
};

fn saved(raw: &str, kind: ContestKind) -> String {
    result::render(
        raw,
        kind,
        &ResultMeta {
            label: kind.as_str().into(),
            scope: kind.as_str().into(),
            topic: "Fixture advice".into(),
            ..Default::default()
        },
    )
}
fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn screen(buffer: &Buffer, width: u16) -> String {
    buffer
        .content
        .chunks(width as usize)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
#[test]
fn rank1_grill_procedures_are_unverified_in_summary_sources_and_live_plans() {
    let raw = include_str!("../../squad-core/tests/fixtures/results/grill.healthy.md");
    let document = saved(raw, ContestKind::Grill);
    assert!(
        result::outcome_summary(&document)
            .unwrap()
            .contains("Untested model procedure")
    );
    assert!(document.contains("Unselected source proposal"));
    assert!(document.contains("Selected final plan"));
    assert!(
        document.matches("Untested model procedure").count() >= 8,
        "{document}"
    );
    for (width, height) in [(80, 24), (120, 36)] {
        let mut view = GrillView::new("member0", vec!["member1".into()]);
        view.plans.push(PlanVersion {
            version: 1,
            text: "Copy the live database.".into(),
            expanded: Some(true),
        });
        view.final_plan = Some("Inspect and rehearse restore.".into());
        view.state = "COMPLETE".into();
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        squad_tui::widgets::grill::render(
            &view,
            area,
            &mut buffer,
            &squad_tui::fx::Palette::new(ColorTier::NoColor),
        );
        let visible = words(&screen(&buffer, width));
        assert!(
            visible.matches("Untested model procedure").count() >= 3,
            "{visible}"
        );
        assert!(visible.contains("SELECTED FINAL PLAN"), "{visible}");
    }
}

fn artifact_fixture(mode: &str, kind: &str) -> squad_protocol::ContestArtifact {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../squad-core/tests/fixtures/live_modes/{mode}.headless.json"
    ));
    let records: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    serde_json::from_value(
        records
            .iter()
            .rev()
            .find(|r| r["payload"]["artifactKind"] == kind)
            .unwrap()["payload"]
            .clone(),
    )
    .unwrap()
}
fn visible_copy(text: &str, needle: &str) {
    use ratatui::widgets::{Paragraph, Widget, Wrap};
    for (width, height) in [(80, 24), (120, 36)] {
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .render(area, &mut buffer);
        let rendered = words(&screen(&buffer, width));
        assert!(rendered.contains(needle), "{width}x{height}: {rendered}");
    }
}
#[test]
fn rank2_debug_discloses_unrun_model_procedure_and_original_limits() {
    use squad_protocol::*;
    let artifact = artifact_fixture("debug", "debug.report");
    let mut report: debugging::DebuggingReport =
        serde_json::from_value(artifact.body.clone().unwrap()).unwrap();
    report.limits = "No data changes. No external services.".into();
    let full = squad_core::export::debugging::report_text(&report, true);
    let document = saved(&full, ContestKind::Debugging);
    assert!(
        result::outcome_summary(&document)
            .unwrap()
            .contains("Model procedure; not run or safety-verified")
    );
    assert!(document.contains("Model summary; not checked against the recorded procedure"));
    assert!(
        full.find("No data changes. No external services.").unwrap()
            < full.find("RUN THE TEST").unwrap()
    );
    let mut view = squad_tui::widgets::debugging::View {
        state: Some(DebuggingState {
            contest_id: artifact.contest_id,
            state_version: 1,
            state: DebuggingStatus::Complete,
            step_id: None,
            round: 1,
            artifact_event_ids: vec![],
            terminal_reason: None,
        }),
        ..Default::default()
    };
    let mut artifact = artifact;
    artifact.body = Some(serde_json::to_value(report).unwrap());
    view.artifacts.insert(EventId::new(), artifact);
    visible_copy(
        &squad_tui::widgets::debugging::render(&view).join("\n"),
        "Model procedure; not run or safety-verified",
    );
    let prompt = squad_core::export::debugging::action_prompt(
        "No data changes. No external services.",
        "SELECT status FROM tasks",
        "short",
        "read only",
    );
    assert!(prompt.find("No data changes").unwrap() < prompt.find("RUN THE TEST").unwrap());
    visible_copy(&prompt, "No data changes. No external services.");
    visible_copy(
        &prompt,
        "have not been run or independently checked by Squad",
    );
}

fn captured_payloads(mode: &str) -> Vec<squad_protocol::EnvelopePayload> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../squad-core/tests/fixtures/live_modes/{mode}.headless.json"
    ));
    let records: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    records
        .into_iter()
        .map(|r| serde_json::from_value(r).unwrap())
        .collect()
}
fn document_from_events(
    payloads: &[squad_protocol::EnvelopePayload],
    scope: squad_protocol::ExportScope,
    id: squad_protocol::ContestId,
) -> String {
    use squad_protocol::*;
    struct Source(squad_core::export::ExportSnapshot);
    impl squad_core::export::ExportSource for Source {
        fn snapshot(
            &self,
        ) -> Result<squad_core::export::ExportSnapshot, squad_core::export::ExportError> {
            Ok(self.0.clone())
        }
    }
    let events = payloads
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let base = squad_core::router::envelope(
                EventId::new(),
                Actor::System,
                vec![Recipient::Me],
                p.clone(),
            );
            CommittedEnvelope {
                base: base.base,
                content: base.content,
                commit: CommitFields {
                    seq: Cursor::new(i as i64 + 1).unwrap(),
                    accepted_at: "2026-12-04T00:00:00Z".parse().unwrap(),
                    commit_index: 0,
                    commit_size: 1,
                },
            }
        })
        .collect();
    squad_core::export::saved_document(
        &Source(squad_core::export::ExportSnapshot {
            events,
            ..Default::default()
        }),
        scope,
        Some(id),
    )
    .unwrap()
}
#[test]
fn rank3_survey_explanation_keeps_canonical_ballot_and_reason_beside_it() {
    use squad_protocol::*;
    let mut payloads = captured_payloads("survey");
    let report = payloads
        .iter_mut()
        .find_map(|p| {
            if let EnvelopePayload::SurveyReport(r) = p {
                Some(r)
            } else {
                None
            }
        })
        .unwrap();
    let entry = report
        .report
        .consensus
        .iter_mut()
        .chain(&mut report.report.contested)
        .chain(&mut report.report.lone_insights)
        .chain(&mut report.report.lone_dissents)
        .next()
        .unwrap();
    entry.explanation = "Alpha gave no reason for dissent.".into();
    let vote:SurveyVote=serde_json::from_value(serde_json::json!({"contestId":report.contest_id,"stepId":report.step_id,"completed":report.completed,"voter":"alpha","ballot":{"votes":[{"claimId":entry.claim_id,"vote":"DISAGREE","reason":"An offline write was lost in the stated scenario.","confidence":4,"changeEvidence":null}]}})).unwrap();
    let id = report.contest_id;
    payloads.insert(payloads.len() - 1, EnvelopePayload::SurveyVote(vote));
    let document = document_from_events(&payloads, ExportScope::Survey, id);
    assert!(
        result::outcome_summary(&document)
            .unwrap()
            .contains("Model interpretation")
    );
    for text in [
        "Alpha gave no reason for dissent.",
        "Recorded first ballot @alpha: DISAGREE",
        "An offline write was lost in the stated scenario.",
    ] {
        assert!(document.contains(text), "{document}");
    }
    let view = squad_tui::widgets::survey::SurveyView {
        artifacts: payloads,
        collapsed: true,
        ..Default::default()
    };
    let live = view.text();
    visible_copy(&live, "Model interpretation");
    let at = live.find("Recorded first ballot @alpha").unwrap();
    visible_copy(
        &live[at..],
        "An offline write was lost in the stated scenario.",
    );
}

#[test]
fn rank5_negotiate_limits_and_unchecked_compliance_survive_summary_and_screen() {
    use squad_protocol::*;
    let raw = include_str!("../../squad-core/tests/fixtures/results/negotiate.healthy.md");
    let document = saved(raw, ContestKind::Negotiate);
    assert!(
        result::outcome_summary(&document)
            .unwrap()
            .contains("Compliance with your limits is unverified")
    );
    let report: negotiate::NegotiateReport = serde_json::from_value(serde_json::json!({
        "setup":{"packVersion":"fixture","ourSide":"Pay within 15 days","counterpart":"Predictable payment","participants":["a","b","c","d"],"models":{},"prompts":{},"rounds":1,"tables":[],"roomWords":500,"planWords":1200,"redactionTokens":[]},
        "maps":{},"brief":null,"packages":{},
        "tables":[{"table":1,"negotiator":"a","counterpart":"b","roundsUsed":1,"outcome":"deal","turns":[{"table":1,"round":1,"actor":"b","counterpart":true,"body":{"message":"Pay in 30 days","response":"accept","counterOffer":null,"violatedInterest":null}}]}],
        "playbook":{"opening":"Ask for the delivery date","walkAwayLine":"Prefer fallback","anchors":[],"concessionLadder":[],"objections":[],"zopaMap":[],"questionsToAsk":[],"dependsOnAssumptions":[],"tableNotes":[]},"counts":{"deal":1},"skipped":[],"noRehearsalEvidence":false
    })).unwrap();
    let full = squad_core::export::negotiate::report(&report);
    assert!(full.contains("Our-side limits may have been inferred"));
    assert!(full.contains("Pay in 30 days")); // Preserve the accepted wrong offer.
    let shareable = saved(&full, ContestKind::Negotiate);
    assert!(shareable.contains("Pay in 30 days"), "{shareable}");
    assert!(shareable.contains("Pay within 15 days"), "{shareable}");
    assert!(full.find("Pay within 15 days").unwrap() < full.find("Pay in 30 days").unwrap());
    let mut artifact = artifact_fixture("debug", "debug.report");
    artifact.kind = Some(ContestKind::Negotiate);
    artifact.artifact_kind = "negotiate.report".parse().unwrap();
    artifact.body = Some(serde_json::to_value(report).unwrap());
    let mut view = squad_tui::widgets::negotiate::View::default();
    view.artifacts.insert(EventId::new(), artifact);
    for width in [80, 120] {
        let text = squad_tui::widgets::negotiate::render_width(&view, width).join("\n");
        visible_copy(&text, "Compliance with your limits is unverified");
        visible_copy(&text, "Pay within 15 days");
    }
}

#[test]
fn rank8_crosscheck_retains_source_plan_and_qualifies_coverage() {
    use squad_protocol::*;
    let mut payloads = captured_payloads("crosscheck");
    let report = payloads
        .iter()
        .find_map(|p| {
            if let EnvelopePayload::CrosscheckReport(r) = p {
                Some(r)
            } else {
                None
            }
        })
        .unwrap()
        .clone();
    let setup = CrosscheckSetup {
        contest_id: report.contest_id,
        plan_id: report.plan_id,
        plan_version: report.plan_version,
        plan: "Backups on another directory of the same host."
            .parse()
            .unwrap(),
        participants: vec![],
        goal: None,
    };
    payloads.insert(0, EnvelopePayload::CrosscheckSetup(setup.clone()));
    let document = document_from_events(&payloads, ExportScope::Crosscheck, setup.contest_id);
    assert!(
        result::outcome_summary(&document)
            .unwrap()
            .contains("Model-inferred coverage")
    );
    assert!(document.contains("Backups on another directory of the same host."));
    assert!(document.contains("Coverage ledger"));
    let view = squad_tui::widgets::crosscheck::CrosscheckView {
        setup: Some(setup),
        report: Some(report),
        ..Default::default()
    };
    for (width, height) in [(80, 24), (120, 36)] {
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        squad_tui::widgets::crosscheck::render(
            &view,
            area,
            &mut buffer,
            &squad_tui::fx::Palette::new(ColorTier::NoColor),
        );
        let text = words(&screen(&buffer, width));
        assert!(text.contains("Model-inferred coverage"), "{text}");
        assert!(
            text.contains("Backups on another directory of the same host."),
            "{text}"
        );
    }
}

#[test]
fn rank4_committed_model_and_unknown_tier_precede_advice() {
    use squad_protocol::*;
    let payloads = captured_payloads("survey");
    let report = payloads
        .iter()
        .find_map(|p| {
            if let EnvelopePayload::SurveyReport(r) = p {
                Some(r)
            } else {
                None
            }
        })
        .unwrap();
    let document = document_from_events(&payloads, ExportScope::Survey, report.contest_id);
    assert!(
        document.contains(&format!("Models: {}", report.completed.model)),
        "{document}"
    );
    assert!(document.contains("tier: unknown"));
    assert!(document.find("Models:").unwrap() < document.find("Model interpretation").unwrap());
    visible_copy(
        &document.lines().skip(1).collect::<Vec<_>>().join("\n"),
        "tier: unknown",
    );
}

#[test]
fn rank4_tier_uses_only_exact_work_and_model_frozen_prices() {
    use squad_core::export::advice::{WorkPrice, provenance_with_prices};
    use squad_protocol::*;
    let payloads = captured_payloads("survey");
    let report = payloads
        .iter()
        .find_map(|p| {
            if let EnvelopePayload::SurveyReport(r) = p {
                Some(r)
            } else {
                None
            }
        })
        .unwrap();
    let prices = payloads
        .iter()
        .filter_map(|p| match p {
            EnvelopePayload::SurveyClaims(r) => Some(WorkPrice {
                work_id: r.completed.generation.work_id,
                model: r.completed.model.to_string(),
                free: false,
            }),
            EnvelopePayload::SurveyReport(r) => Some(WorkPrice {
                work_id: r.completed.generation.work_id,
                model: r.completed.model.to_string(),
                free: false,
            }),
            _ => None,
        })
        .collect::<Vec<_>>();
    let events = payloads
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let source = squad_core::router::envelope(
                EventId::new(),
                Actor::System,
                vec![Recipient::Me],
                p.clone(),
            );
            CommittedEnvelope {
                base: source.base,
                content: source.content,
                commit: CommitFields {
                    seq: Cursor::new(i as i64 + 1).unwrap(),
                    accepted_at: "2026-12-04T00:00:00Z".parse().unwrap(),
                    commit_index: 0,
                    commit_size: 1,
                },
            }
        })
        .collect::<Vec<_>>();
    let facts = |prices: &[WorkPrice]| {
        provenance_with_prices(&events, Some(report.contest_id), None, prices).line()
    };
    visible_copy(&facts(&prices), "tier: paid");
    let mut free = prices.clone();
    free.iter_mut().for_each(|p| p.free = true);
    visible_copy(&facts(&free), "tier: free");
    let mut wrong = prices.clone();
    wrong.iter_mut().for_each(|p| p.work_id = WorkId::new());
    assert!(facts(&wrong).contains("tier: unknown"));
    wrong = prices.clone();
    wrong
        .iter_mut()
        .for_each(|p| p.model = "another/model".into());
    assert!(facts(&wrong).contains("tier: unknown"));
    let mut session = squad_tui::session::Session::default();
    session.restore(squad_tui::session::RoomSnapshot {
        events,
        document_prices: prices,
        ..Default::default()
    });
    for (width, height) in [(80, 24), (120, 36)] {
        let palette = squad_tui::fx::Palette::new(ColorTier::NoColor);
        let mut composed = squad_tui::composed::Composed::default();
        composed.prepare(&session, width, &palette);
        let id: MessageId = report.contest_id.to_string().parse().unwrap();
        let top = composed.transcript.start_row(id).unwrap();
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        squad_tui::widgets::transcript::render(
            &composed.transcript,
            top,
            area,
            &mut buffer,
            &palette,
        );
        let text = screen(&buffer, width);
        let normalized = words(&text);
        assert!(
            normalized.contains(&format!("Models: {}", report.completed.model)),
            "{text}"
        );
        assert!(normalized.contains("tier: paid"), "{text}");
        let card = composed.transcript.message(id).unwrap();
        if let Some((row, line)) = card
            .widget_rows
            .iter()
            .enumerate()
            .find(|(_, line)| !line.to_string().trim().is_empty())
        {
            let rect = composed.graphic_rect(id, Rect::new(0, row as u16, 1, 1), top, area);
            assert!(
                words(text.lines().nth(rect.y as usize).unwrap())
                    .contains(&words(&line.to_string())),
                "graphic points at metadata instead of its widget: {text}"
            );
        }
    }
}
#[test]
fn rank4_all_nineteen_saved_writers_include_provenance_before_outcome() {
    for mode in [
        "debate",
        "tournament",
        "grill",
        "census",
        "crosscheck",
        "survey",
        "probe",
        "forge",
        "tune",
        "bass_ackwards_prd",
        "forecast",
        "decide",
        "negotiate",
        "blow_it_up",
        "negative_nancy",
        "readback",
        "debug",
        "trace",
        "rank",
    ] {
        let kind: ContestKind =
            serde_json::from_value(serde_json::Value::String(mode.into())).unwrap();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "../squad-core/tests/fixtures/results/{mode}.healthy.md"
        ));
        let document = saved(&std::fs::read_to_string(path).unwrap(), kind);
        let resaved = result::render(&document, kind, &ResultMeta::default());
        assert_eq!(
            resaved
                .lines()
                .filter(|line| line.starts_with("Models: "))
                .count(),
            1,
            "{mode}: {resaved}"
        );
        assert!(document.contains("Models: "), "{mode}: {document}");
        assert!(
            document.find("Models: ").unwrap()
                < document
                    .find(
                        &result::outcome_summary(&document)
                            .unwrap()
                            .split_whitespace()
                            .take(3)
                            .collect::<Vec<_>>()
                            .join(" ")
                    )
                    .unwrap_or(usize::MAX),
            "{mode}: {document}"
        );
    }
}
#[test]
fn rank4_unscored_round_does_not_claim_a_model_review() {
    use squad_protocol::*;
    let mut facts = squad_core::export::advice::Provenance::default();
    facts.observe(&EnvelopePayload::DebateRoundScore(DebateRoundScore {
        debate_id: ContestId::new(),
        case_id: CaseId::new(),
        round: 1,
        scores: None,
        tally: Default::default(),
        reason: Some("Judge unavailable".parse().unwrap()),
    }));
    assert!(facts.line().contains("Cross-check: unknown"));
}

#[test]
fn rank1_live_source_selection_uses_its_own_grill_not_an_older_run() {
    use squad_protocol::*;
    let captured = captured_payloads("survey");
    let completed = captured
        .iter()
        .find_map(|p| {
            if let EnvelopePayload::SurveyReport(r) = p {
                Some(r.completed.clone())
            } else {
                None
            }
        })
        .unwrap();
    let source_id = completed.generation.message_id;
    let question = MessageId::new();
    let contest = ContestId::new();
    let nick: MemberNick = "member0".parse().unwrap();
    let setup = |contest_id, source_message_id| {
        EnvelopePayload::GrillSetup(GrillSetup {
            contest_id,
            source_message_id,
            leader: nick.clone(),
            grillers: vec!["member1".parse().unwrap()],
            initial_plan: "Propose a restore drill.".into(),
            focus: String::new(),
            total_rounds: 1,
        })
    };
    let payloads = [
        setup(ContestId::new(), MessageId::new()),
        EnvelopePayload::MessageFinal(Completion {
            completed,
            in_reply_to_message_id: question,
            content: "Propose a restore drill.".into(),
        }),
        EnvelopePayload::ContestState(ContestState::Selection(ContestSelectionState {
            contest_id: contest,
            kind: ContestKind::Grill,
            state: ContestSelectionStatus::AwaitingPick,
            state_version: 1,
            question_message_id: question,
            addressed: vec![nick.clone()],
            answers: vec![ContestAnswer {
                nick: nick.clone(),
                message_id: source_id,
                text: "Propose a restore drill.".into(),
            }],
            required_picks: 1,
        })),
        setup(contest, source_id),
    ];
    let events = payloads
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            let actor = if matches!(p, EnvelopePayload::MessageFinal(_)) {
                Actor::Member(nick.clone())
            } else {
                Actor::System
            };
            let e = squad_core::router::envelope(EventId::new(), actor, vec![Recipient::Me], p);
            CommittedEnvelope {
                base: e.base,
                content: e.content,
                commit: CommitFields {
                    seq: Cursor::new(i as i64 + 1).unwrap(),
                    accepted_at: "2026-12-04T00:00:00Z".parse().unwrap(),
                    commit_index: 0,
                    commit_size: 1,
                },
            }
        })
        .collect();
    let mut session = squad_tui::session::Session::default();
    session.restore(squad_tui::session::RoomSnapshot {
        events,
        ..Default::default()
    });
    for (width, height) in [(80, 24), (120, 36)] {
        let palette = squad_tui::fx::Palette::new(ColorTier::NoColor);
        let mut composed = squad_tui::composed::Composed::default();
        composed.prepare(&session, width, &palette);
        let card = composed.transcript.message(source_id).unwrap();
        assert_eq!(card.source, "Propose a restore drill.");
        let labels = card
            .before_body
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(labels.contains("Selected source proposal"), "{labels}");
        assert!(!labels.contains("Unselected source proposal"), "{labels}");
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        squad_tui::widgets::transcript::render(
            &composed.transcript,
            composed.transcript.start_row(source_id).unwrap(),
            area,
            &mut buffer,
            &palette,
        );
        assert!(words(&screen(&buffer, width)).contains("Selected source proposal"));
    }
}
