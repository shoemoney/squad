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
        assert!(visible.contains("Untested model procedure"), "{visible}");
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
    let mut view = squad_tui::widgets::debugging::View::default();
    view.state = Some(DebuggingState {
        contest_id: artifact.contest_id,
        state_version: 1,
        state: DebuggingStatus::Complete,
        step_id: None,
        round: 1,
        artifact_event_ids: vec![],
        terminal_reason: None,
    });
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
        "playbook":null,"counts":{"deal":1},"skipped":[],"noRehearsalEvidence":false
    })).unwrap();
    let full = squad_core::export::negotiate::report(&report);
    assert!(full.contains("Our-side limits may have been inferred"));
    assert!(full.contains("Pay in 30 days")); // Preserve the accepted wrong offer.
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
        .unwrap();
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
        &document.lines().skip(2).collect::<Vec<_>>().join("\n"),
        "tier: unknown",
    );
}

#[test]
fn rank4_tier_uses_retained_exact_slug_prices_and_never_billed_cost_or_nickname() {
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
    let base = squad_core::router::envelope(
        EventId::new(),
        Actor::System,
        vec![Recipient::Me],
        EnvelopePayload::SurveyReport(report.clone()),
    );
    let mut event = CommittedEnvelope {
        base: base.base,
        content: base.content,
        commit: CommitFields {
            seq: Cursor::new(1).unwrap(),
            accepted_at: "2026-12-04T00:00:00Z".parse().unwrap(),
            commit_index: 0,
            commit_size: 1,
        },
    };
    if let EnvelopePayload::SurveyReport(r) = &mut event.content {
        if let Some(usage) = &mut r.completed.usage {
            usage.cost_usd = Some(0.0);
        }
    }
    let mut model = Model {
        nick: Actor::Member("free_nickname".parse().unwrap()),
        requested_slug: "old/free:free".parse().unwrap(),
        resolved_slug: report.completed.model.clone(),
        roster_order: Some(0),
        context_length: 10000,
        pricing: serde_json::json!({"prompt":"0.001","completion":"0.002"}),
        resolved_at: "2020-01-01T00:00:00Z".parse().unwrap(),
    };
    let facts = |model: &Model| {
        squad_core::export::advice::provenance_with_models(
            std::slice::from_ref(&event),
            Some(report.contest_id),
            None,
            std::slice::from_ref(model),
        )
    };
    // The actual composed result card puts app metadata before its widget rows.
    let mut session = squad_tui::session::Session::default();
    let events = payloads
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let mut e = event.clone();
            e.base.id = EventId::new();
            e.content = p.clone();
            e.commit.seq = Cursor::new(i as i64 + 1).unwrap();
            e
        })
        .collect();
    session.restore(squad_tui::session::RoomSnapshot {
        events,
        models: vec![model.clone()],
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
        let visible = words(&screen(&buffer, width));
        assert!(
            visible.contains(&format!("Models: {}", report.completed.model)),
            "{visible}"
        );
        assert!(visible.contains("tier: paid"), "{visible}");
    }
    let paid = facts(&model).line();
    assert!(paid.contains("tier: paid"), "{paid}");
    assert!(!paid.contains("old/free") && !paid.contains("free_nickname"));
    visible_copy(&paid, "tier: paid");
    model.pricing = serde_json::json!({"prompt":"0","completion":"0"});
    visible_copy(&facts(&model).line(), "tier: free");
    model.resolved_at = "2099-01-01T00:00:00Z".parse().unwrap();
    assert!(facts(&model).line().contains("tier: unknown"));
    model.resolved_at = "2020-01-01T00:00:00Z".parse().unwrap();
    model.resolved_slug = "another/model".parse().unwrap();
    assert!(facts(&model).line().contains("tier: unknown"));
}
