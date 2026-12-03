use serde_json::json;
use squad_protocol::*;
use squad_tui::{
    composed::Composed,
    fx::{ColorTier, Palette},
    session::{FakeRoom, RoomPort, Session},
};

const MODES: [&str; 19] = [
    "negative_nancy",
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
    "readback",
    "debug",
    "trace",
    "rank",
];

fn state(mode: &str, id: ContestId, status: &str, version: u64) -> ContestState {
    let reason = match status {
        "CANCELLED" => Some("cancelled"),
        "FAILED" => Some("insufficient_comparisons"),
        "STOPPED" => Some("stopped"),
        "COMPLETE" => Some("complete"),
        _ => None,
    };
    let mut fields = json!({"contestId": id, "stateVersion": version, "state": status, "stepId": null, "round": 0, "artifactEventIds": [], "terminalReason": reason});
    // Modes without a cancelled enum persist cancellation as STOPPED with a reason.
    if status == "CANCELLED" && mode != "debate" {
        fields["state"] = json!("STOPPED");
    }
    match mode {
        "crosscheck" => {
            return ContestState::Generic(GenericContestState {
                contest_id: id,
                kind: ContestKind::Crosscheck,
                state_version: version,
                status: status.parse().unwrap(),
                step_id: None,
                artifact_event_ids: vec![],
                terminal_reason: reason.map(|r| r.parse().unwrap()),
            });
        }
        "debate" => {
            fields = json!({"debateId": id, "state": if status == "COMPLETE" { "COMPLETED" } else { status }, "debaters": ["a","b"], "round": 0, "totalRounds": 2, "judgeModel": "fixture/judge", "judgeRequested": true, "stateVersion": version, "terminalReason": reason, "caseId": null, "caseIds": []});
        }
        "tournament" => {
            fields.as_object_mut().unwrap().remove("stepId");
            fields.as_object_mut().unwrap().remove("artifactEventIds");
            fields["replay"] = json!(0);
            fields["survivors"] = json!([]);
            fields["eliminated"] = json!([]);
        }
        "grill" => {
            fields.as_object_mut().unwrap().remove("stepId");
            fields.as_object_mut().unwrap().remove("artifactEventIds");
            for (k, v) in [
                ("totalRounds", json!(2)),
                ("leader", json!("a")),
                ("grillerOrder", json!(["b"])),
                ("turn", json!(0)),
                ("planVersion", json!(0)),
                ("questionsAsked", json!(0)),
                ("passed", json!(0)),
            ] {
                fields[k] = v;
            }
        }
        "survey" => {
            fields.as_object_mut().unwrap().remove("round");
        }
        "probe" => {
            fields.as_object_mut().unwrap().remove("round");
            fields["skippedWorkIds"] = json!([]);
            fields["skippedMembers"] = json!([]);
        }
        "census" => {
            let status = fields.as_object_mut().unwrap().remove("state").unwrap();
            fields["status"] = status;
            fields.as_object_mut().unwrap().remove("round");
            fields["pass"] = json!(0);
            fields["planVersion"] = json!(0);
            fields["unfinishedWorkIds"] = json!([]);
        }
        _ => {}
    }
    serde_json::from_value(json!({"kind":mode,"state":fields}))
        .unwrap_or_else(|e| panic!("{mode}/{status}: {e}"))
}

fn artifact(
    id: ContestId,
    kind: ContestKind,
    name: &str,
    body: serde_json::Value,
) -> EnvelopePayload {
    EnvelopePayload::ContestArtifact(ContestArtifact {
        contest_id: id,
        step_id: StepId::new(),
        artifact_kind: name.parse().unwrap(),
        work_id: None,
        source_refs: vec![],
        data: json!({}),
        kind: Some(kind),
        round: Some(0),
        actor: Some(Actor::Judge),
        audience: Some(ArtifactAudience::Human),
        body: Some(body),
    })
}
async fn bar(mode: &str, status: &str, report: Option<EnvelopePayload>) -> String {
    let room = FakeRoom::new();
    let id = match &report {
        Some(EnvelopePayload::ContestArtifact(a)) => a.contest_id,
        _ => ContestId::new(),
    };
    if let Some(report) = report {
        room.commit(Actor::System, report);
    }
    room.commit(
        Actor::System,
        EnvelopePayload::ContestState(state(mode, id, status, 2)),
    );
    let mut session = Session::default();
    session.restore(room.state().await);
    let mut composed = Composed::default();
    composed.set_outcome_width(140);
    composed.prepare(&session, 140, &Palette::new(ColorTier::TrueColor));
    composed.outcome_bar.join("\n")
}
#[tokio::test]
async fn every_mode_without_accepted_results_is_explicit_in_all_terminal_states() {
    for mode in MODES {
        for status in ["COMPLETE", "FAILED", "STOPPED", "CANCELLED"] {
            let text = bar(mode, status, None).await;
            assert!(text.contains("No "), "{mode}/{status}: {text}");
            assert!(!text.contains("Top choice:"), "{text}");
        }
    }
    let text = bar("debate", "COMPLETE_UNJUDGED", None).await;
    assert!(text.contains("No verdict"), "{text}");
}
fn rank_report() -> squad_protocol::rank::RankReport {
    use squad_protocol::rank::*;
    let participants = vec![
        "a".parse().unwrap(),
        "b".parse().unwrap(),
        "c".parse().unwrap(),
    ];
    let (pairs, votes_per_pair, deal) = squad_core::orchestrator::rank::design(3, &participants, 2);
    RankReport {
        setup: RankSetup {
            criterion: "prioritize by user impact".into(),
            items: ["Repair data loss", "Improve search", "Refresh icons"]
                .iter()
                .enumerate()
                .map(|(i, t)| RankItem {
                    item_id: format!("I{}", i + 1),
                    text: (*t).into(),
                })
                .collect(),
            participants,
            pairs,
            votes_per_pair,
            deal,
            models: Default::default(),
            prompt_refs: Default::default(),
            room_words: 500,
        },
        batches: Default::default(),
        tally: None,
        explanation: None,
        skipped: vec![],
        reason: "insufficient_comparisons".into(),
    }
}
#[tokio::test]
async fn rank_requires_fitted_order_and_names_winner_or_tie() {
    let mut r = rank_report();
    for status in ["COMPLETE", "FAILED", "STOPPED", "CANCELLED"] {
        let text = bar(
            "rank",
            status,
            Some(artifact(
                ContestId::new(),
                ContestKind::Rank,
                "rank.report",
                serde_json::to_value(&r).unwrap(),
            )),
        )
        .await;
        assert!(text.contains("No ranking produced"), "{text}");
        assert!(!text.contains("Top choice"), "{text}");
    }
    r.tally = Some(squad_core::orchestrator::rank::fit(
        &[vec![0, 3, 3], vec![0, 0, 1], vec![0, 1, 0]],
        &r.setup.pairs,
    ));
    let text = bar(
        "rank",
        "COMPLETE",
        Some(artifact(
            ContestId::new(),
            ContestKind::Rank,
            "rank.report",
            serde_json::to_value(&r).unwrap(),
        )),
    )
    .await;
    assert!(text.contains("Top choice: Repair data loss"), "{text}");
    r.tally.as_mut().unwrap().scores = vec![1.0 / 3.0; 3];
    let text = bar(
        "rank",
        "STOPPED",
        Some(artifact(
            ContestId::new(),
            ContestKind::Rank,
            "rank.report",
            serde_json::to_value(&r).unwrap(),
        )),
    )
    .await;
    assert!(
        text.contains("Partial: Tied top choices: Repair data loss, Improve search, Refresh icons"),
        "{text}"
    );
}
#[tokio::test]
async fn trace_counts_supported_ledger_entries_not_topic_or_empty_headings() {
    let report = json!({"question":"Retention", "sources":[], "extractions":{}, "provenance":{}, "quoteChecks":[], "claims":{"claims":[]}, "assignments":{}, "verifications":{}, "ledger":{"claims":[
        {"claimId":"C1","text":"Records retained", "status":"supported", "quotes":[], "independentSources":1,"contributingMembers":3,"verdicts":{}},
        {"claimId":"C2","text":"Unverified claim", "status":"unverified", "quotes":[], "independentSources":0,"contributingMembers":0,"verdicts":{}}
    ]}, "brief":null,"skipped":[],"reason":"complete"});
    let _: squad_protocol::trace::TraceReport = serde_json::from_value(report.clone()).unwrap();
    let text = bar(
        "trace",
        "COMPLETE",
        Some(artifact(
            ContestId::new(),
            ContestKind::Trace,
            "trace.report",
            report,
        )),
    )
    .await;
    assert!(text.contains("Supported claims: 1 of 2"), "{text}");
    assert!(
        !text.contains("Retention") && !text.contains("Quotes not found"),
        "{text}"
    );
}

#[tokio::test]
async fn older_mode_result_actions_include_the_owning_id() {
    use squad_tui::widgets::contest_status::action_row;
    let room = FakeRoom::new();
    let older = state("rank", ContestId::new(), "FAILED", 1);
    let newer = state("rank", ContestId::new(), "FAILED", 1);
    room.commit(Actor::System, EnvelopePayload::ContestState(older.clone()));
    room.commit(Actor::System, EnvelopePayload::ContestState(newer.clone()));
    let mut session = Session::default();
    session.restore(room.state().await);
    let old_id = squad_tui::widgets::contest_status::identity(&older).0;
    assert!(action_row(&session, &older).contains(&format!("/export rank {old_id}")));
    assert!(action_row(&session, &newer).contains("/export rank · F7"));
}

#[test]
fn rank_details_have_one_mode_heading_and_readable_score_precision() {
    use squad_tui::widgets::contest_status::terminal_report_details;
    let mut report = rank_report();
    report.tally = Some(squad_core::orchestrator::rank::fit(
        &[vec![0, 3, 3], vec![0, 0, 1], vec![0, 1, 0]],
        &report.setup.pairs,
    ));
    let a = artifact(
        ContestId::new(),
        ContestKind::Rank,
        "rank.report",
        serde_json::to_value(report).unwrap(),
    );
    for details in [false, true] {
        let text = terminal_report_details(&a, details).unwrap();
        assert!(
            !text.contains("# RANK"),
            "shared card owns the mode title: {text}"
        );
        for line in text.lines().filter(|l| l.contains("; strength ")) {
            let values = line.split("; strength ").nth(1).unwrap();
            for number in values.split("; ln strength ") {
                let mantissa = number.split('e').next().unwrap();
                assert!(
                    mantissa
                        .split_once('.')
                        .is_none_or(|(_, fraction)| fraction.len() <= 2),
                    "{line}"
                );
            }
        }
        for line in text.lines().filter(|l| l.contains("(score ")) {
            let number = line
                .split("(score ")
                .nth(1)
                .unwrap()
                .split(';')
                .next()
                .unwrap();
            assert!(
                number
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .split('.')
                    .nth(1)
                    .unwrap()
                    .len()
                    <= 2,
                "{line}"
            );
        }
    }
}

#[test]
fn terminal_debug_uses_final_differential_once() {
    use squad_tui::widgets::debugging::{View, terminal_report};
    let id = ContestId::new();
    let mut view = View::default();
    view.apply(
        EventId::new(),
        &EnvelopePayload::ContestState(state("debug", id, "STOPPED", 2)),
    );
    view.apply(
        EventId::new(),
        &artifact(
            id,
            ContestKind::Debugging,
            "debug.merge",
            json!({"hypotheses":[]}),
        ),
    );
    view.apply(EventId::new(), &artifact(id, ContestKind::Debugging, "debug.report", json!({
        "brief":"A failure","limits":"Read only","differential":[],"tables":{},"provenance":{},"rounds":[],"quotes":[],"skipped":[],"rawAnswers":[],"reason":"stopped","patchAllowed":false,"narrative":null
    })));
    let text = terminal_report(&view)
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(text.matches("DIFFERENTIAL").count(), 1, "{text}");
    assert!(!text.contains("# DEBUG"), "{text}");
}

#[tokio::test]
async fn stopped_forecast_reports_partial_probability_without_duplicate_pool() {
    use squad_tui::widgets::contest_status::terminal_report_details;
    let aggregate = json!({"probabilitiesPct":[55],"sortedLogOdds":[],"k":0,"trimmedLogOdds":[],"l":0.2,"p":0.55,"s":0.0,"low":0.55,"high":0.55,"minimumPct":55,"maximumPct":55,"split":null});
    let body = json!({"contestId":ContestId::new(),"frame":{"question":"Launch?","resolutionCriteria":"Launch","resolutionDate":"2027-12-31","resolutionSource":"Release log","voidRule":"None","forecastable":true,"reason":"Observable"},"firstAggregate":aggregate,"finalAggregate":aggregate,"members":[],"cruxes":null,"skipped":[]});
    let a = artifact(
        ContestId::new(),
        ContestKind::Forecast,
        "forecast.report",
        body,
    );
    let text = terminal_report_details(&a, true).unwrap();
    assert_eq!(text.matches("Pooled probability:").count(), 1, "{text}");
    let text = bar("forecast", "STOPPED", Some(a)).await;
    assert!(
        text.contains("Partial: Pooled probability: 55.0%"),
        "{text}"
    );
}

#[tokio::test]
async fn report_shaped_private_and_malformed_artifacts_cannot_claim_a_result() {
    for body in [
        json!({"question":"Supported claims: Fake winner"}),
        serde_json::to_value(rank_report()).unwrap(),
    ] {
        let mut a = artifact(ContestId::new(), ContestKind::Rank, "rank.report", body);
        if let EnvelopePayload::ContestArtifact(a) = &mut a {
            a.audience = Some(ArtifactAudience::Case);
        }
        let text = bar("rank", "FAILED", Some(a)).await;
        assert!(
            text.contains("No ranking produced") && !text.contains("Top choice"),
            "{text}"
        );
    }
}

#[test]
fn report_presentation_removes_repeated_topic_headings_and_negative_zero() {
    use squad_tui::widgets::contest_status::presentation_report;
    let text = presentation_report(
        "# TRACE\n\nRetention\n\n## BRIEF\n\n### Retention\n\nRecords persist thirty days.\n\n1. Repair (score -0.000000001; 3–3)",
    );
    assert_eq!(text.matches("Retention").count(), 1, "{text}");
    assert!(text.contains("score 0.00;"), "{text}");
}

#[tokio::test]
async fn cached_older_card_refreshes_export_target_without_resize_or_details_toggle() {
    let room = FakeRoom::new();
    let older = ContestId::new();
    room.commit(
        Actor::System,
        EnvelopePayload::ContestState(state("rank", older, "FAILED", 1)),
    );
    let mut session = Session::default();
    session.restore(room.state().await);
    let mut composed = Composed::default();
    let palette = Palette::new(ColorTier::TrueColor);
    composed.prepare(&session, 80, &palette);
    let card_id = older.to_string().parse().unwrap();
    assert!(
        composed
            .transcript
            .message(card_id)
            .unwrap()
            .source
            .contains("/export rank ·")
    );
    room.commit(
        Actor::System,
        EnvelopePayload::ContestState(state("rank", ContestId::new(), "PREFLIGHT", 1)),
    );
    session.reduce(
        FeedItem::Committed(room.state().await.events.last().unwrap().clone()),
        squad_tui::fx::FeedOrigin::Live,
        std::time::Duration::ZERO,
        &mut squad_tui::fx::FxQueue::new(),
    );
    composed.prepare(&session, 80, &palette);
    let text = &composed.transcript.message(card_id).unwrap().source;
    assert!(
        text.contains("F7 details: export this earlier result"),
        "{text}"
    );
    assert!(!text.contains(&older.to_string()), "{text}");
    let exports = composed.terminal_exports;
    composed.prepare(&session, 80, &palette);
    assert_eq!(
        composed.terminal_exports, exports,
        "unchanged cards remain cached"
    );
    composed.toggle_verdict();
    composed.prepare(&session, 80, &palette);
    let details = &composed.transcript.message(card_id).unwrap().source;
    assert!(
        details.contains(&format!("/export rank {older}")),
        "{details}"
    );
}

#[tokio::test]
async fn accepted_interim_results_survive_interruptions_without_a_final_report() {
    let h = json!({"hypothesisId":"H1","cause":"DNS","sources":["A:a"],"supporting":[],"contradicting":[],"priorSpread":["high"]});
    let r = rank_report();
    let tally = squad_core::orchestrator::rank::fit(
        &[vec![0, 3, 3], vec![0, 0, 1], vec![0, 1, 0]],
        &r.setup.pairs,
    );
    let cases = [
        (
            ContestKind::Forecast,
            "forecast.aggregate",
            json!({"probabilitiesPct":[55],"sortedLogOdds":[],"k":0,"trimmedLogOdds":[],"l":0.2,"p":0.55,"s":0.0,"low":0.55,"high":0.55,"minimumPct":55,"maximumPct":55,"split":null}),
            "Pooled probability: 55.0% (interim)",
        ),
        (
            ContestKind::Trace,
            "trace.ledger",
            json!({"claims":[{"claimId":"C1","text":"Retained","status":"supported","quotes":[],"independentSources":1,"contributingMembers":2,"verdicts":{}}]}),
            "Supported claims: 1 of 1 (interim ledger)",
        ),
        (
            ContestKind::Rank,
            "rank.tally",
            serde_json::to_value(tally).unwrap(),
            "Fitted ranking: 3 items (interim)",
        ),
        (
            ContestKind::Debugging,
            "debug.merge",
            json!({"hypotheses":[h]}),
            "Candidate causes: 1",
        ),
        (
            ContestKind::Debugging,
            "debug.elimination",
            json!({"round":1,"hypotheses":[{"hypothesis":h,"status":"live","consistentResults":1,"failedPrediction":null}]}),
            "Differential: 1 live causes",
        ),
        (
            ContestKind::Decide,
            "decide.matrix",
            json!({"cells":[],"ranking":[{"optionId":"O1","total":0.7}],"margin":0.2,"winner":"O1","leaveOneOut":[],"flips":[],"robust":true,"memberSupport":3}),
            "Decision matrix: 1 ranked options (interim)",
        ),
        (
            ContestKind::BassAckwardsPrd,
            "bass_ackwards_prd.saved",
            json!({"filename":"spec.md","path":"/tmp/spec.md","bytes":100,"sha256":"fixture"}),
            "Saved spec available",
        ),
        (
            ContestKind::Negotiate,
            "negotiate.playbook",
            json!({"opening":"Offer a trial","anchors":[],"concessionLadder":[],"objections":[],"walkAwayLine":"Decline","zopaMap":[],"questionsToAsk":[],"tableNotes":[],"dependsOnAssumptions":[]}),
            "Opening: Offer a trial",
        ),
    ];
    for (kind, name, body, expected) in cases {
        for status in ["FAILED", "STOPPED", "CANCELLED"] {
            let room = FakeRoom::new();
            let id = ContestId::new();
            room.commit(Actor::System, artifact(id, kind, name, body.clone()));
            room.commit(
                Actor::System,
                EnvelopePayload::ContestState(state(kind.as_str(), id, status, 2)),
            );
            let mut session = Session::default();
            session.restore(room.state().await);
            let mut composed = Composed::default();
            composed.set_outcome_width(140);
            composed.prepare(&session, 140, &Palette::new(ColorTier::TrueColor));
            for expanded in [false, true] {
                composed.verdict_expanded = expanded;
                composed.prepare(&session, 140, &Palette::new(ColorTier::TrueColor));
                let text = composed.outcome_bar.join("\n");
                assert!(
                    text.contains(&format!("Partial: {expected}")),
                    "{name}/{status}: {text}"
                );
                let card = composed
                    .transcript
                    .message(id.to_string().parse().unwrap())
                    .unwrap();
                let body_text = format!(
                    "{}\n{}",
                    card.source,
                    card.widget_rows
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("\n")
                );
                let body_evidence = match kind {
                    ContestKind::Debugging => "H1",
                    ContestKind::BassAckwardsPrd => {
                        let saved = session.contests[&id]
                            .artifacts
                            .values()
                            .find(|a| a.artifact_kind.as_str() == "bass_ackwards_prd.saved")
                            .unwrap();
                        assert_eq!(saved.body.as_ref().unwrap()["path"], "/tmp/spec.md");
                        "PRD saved to spec.md · in this session's folder"
                    }
                    _ => expected,
                };
                assert!(
                    body_text.contains(body_evidence),
                    "interim evidence remains in the card: {body_text}"
                );
            }
        }
    }
}

#[test]
fn decide_report_does_not_repeat_the_matrix_and_winner() {
    let matrix = json!({"cells":[],"ranking":[{"optionId":"O1","total":0.7}],"margin":0.2,"winner":"O1","leaveOneOut":[],"flips":[],"robust":true,"memberSupport":3});
    let report = json!({"proposers":{},"options":[],"rubric":{"kept":[],"dropped":[]},"matrix":matrix,"explanation":null,"skipped":[]});
    let a = artifact(
        ContestId::new(),
        ContestKind::Decide,
        "decide.report",
        report,
    );
    for details in [false, true] {
        let text =
            squad_tui::widgets::contest_status::terminal_report_details(&a, details).unwrap();
        assert_eq!(text.matches("Winner: Option 1").count(), 1, "{text}");
    }
}

#[test]
fn shared_reports_remove_each_modes_redundant_title() {
    use squad_tui::widgets::contest_status::presentation_report;
    for mode in MODES {
        let title = mode.replace('_', " ").to_uppercase();
        let text = presentation_report(&format!("# {title}\n\nAccepted evidence"));
        assert_eq!(text, "Accepted evidence", "{mode}");
    }
}

#[test]
fn report_titles_do_not_erase_another_modes_name_inside_the_evidence() {
    let custom = squad_tui::widgets::contest_status::presentation_report(
        "# Custom report\n\nDetails\n\n## RANK\n\nA ranked component",
    );
    assert!(custom.contains("## RANK"), "{custom}");
    let nested = squad_tui::widgets::contest_status::presentation_report(
        "# Custom report\n\n## RANK\n\nA ranked component",
    );
    assert!(
        nested.contains("# Custom report") && nested.contains("## RANK"),
        "{nested}"
    );

    let report = json!({"brief":"# TRACE\nInspect the tracing component\n1. A source metric (score 0.123456789; exact quote)\n#trace", "limits":"Read only","differential":[],"tables":{},"provenance":{},"rounds":[],"quotes":[],"skipped":[],"rawAnswers":[],"reason":"stopped","patchAllowed":false,"narrative":null});
    let a = artifact(
        ContestId::new(),
        ContestKind::Debugging,
        "debug.report",
        report,
    );
    let text = squad_tui::widgets::contest_status::terminal_report_details(&a, true).unwrap();
    assert!(text.contains("# TRACE"), "{text}");
    assert!(
        text.contains("0.123456789") && text.contains("#trace"),
        "{text}"
    );

    assert!(!text.contains("# DEBUG"), "{text}");
}

#[test]
fn partial_debug_keeps_only_the_latest_accepted_differential() {
    use squad_tui::widgets::debugging::{View, terminal_report};
    let id = ContestId::new();
    let mut view = View::default();
    view.apply(
        EventId::new(),
        &EnvelopePayload::ContestState(state("debug", id, "STOPPED", 4)),
    );
    let h = json!({"hypothesisId":"H1","cause":"DNS","sources":["A:a"],"supporting":[],"contradicting":[],"priorSpread":["high"]});
    view.apply(
        EventId::new(),
        &artifact(
            id,
            ContestKind::Debugging,
            "debug.merge",
            json!({"hypotheses":[h]}),
        ),
    );
    for (round, status) in [(1, "live"), (2, "eliminated")] {
        view.apply(EventId::new(), &artifact(id, ContestKind::Debugging, "debug.elimination", json!({"round":round,"hypotheses":[{"hypothesis":h,"status":status,"consistentResults":round,"failedPrediction":null}]})));
    }
    let text = terminal_report(&view)
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(text.matches("DIFFERENTIAL").count(), 1, "{text}");
    assert!(
        text.contains("eliminated") && !text.contains("live"),
        "{text}"
    );
}

#[tokio::test]
async fn typed_legacy_reports_do_not_require_optional_kind_metadata() {
    let mut r = rank_report();
    r.reason = "ranked".into();
    r.tally = Some(squad_core::orchestrator::rank::fit(
        &[vec![0, 3, 3], vec![0, 0, 1], vec![0, 1, 0]],
        &r.setup.pairs,
    ));
    let mut a = artifact(
        ContestId::new(),
        ContestKind::Rank,
        "rank.report",
        serde_json::to_value(r).unwrap(),
    );
    if let EnvelopePayload::ContestArtifact(a) = &mut a {
        a.kind = None;
    }
    let text = bar("rank", "COMPLETE", Some(a)).await;
    assert!(text.contains("Top choice: Repair data loss"), "{text}");
}

#[tokio::test]
async fn leftover_f7_admission_and_hints_match_capabilities_for_all_nineteen_modes() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use squad_tui::{app::App, fx::TerminalCaps};
    for mode in MODES {
        let room = FakeRoom::new();
        room.commit(
            Actor::System,
            EnvelopePayload::ContestState(state(mode, ContestId::new(), "COMPLETE", 2)),
        );
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        app.session.restore(room.state().await);
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        let expected = !matches!(mode, "forecast" | "crosscheck" | "tune" | "negotiate");
        assert_eq!(
            app.composed.verdict_expanded, expected,
            "{mode}: {:?}",
            app.notice
        );
        let state = app
            .session
            .contests
            .values()
            .next()
            .unwrap()
            .state
            .as_ref()
            .unwrap();
        assert_eq!(
            squad_tui::widgets::contest_status::action_row(&app.session, state)
                .contains("F7 details"),
            expected,
            "{mode}"
        );
        assert_eq!(
            squad_tui::help::task_context(&app)
                .unwrap()
                .1
                .contains("F7 details"),
            expected,
            "{mode} help"
        );
    }
}

#[tokio::test]
async fn leftover_terminal_tournament_keeps_champion_and_placements_in_card_and_export() {
    let room = FakeRoom::new();
    let id = ContestId::new();
    room.commit(
        Actor::System,
        EnvelopePayload::TournamentChampion(TournamentChampion {
            contest_id: id,
            champion: "a".parse().unwrap(),
            trophies: 3,
            placements: vec![
                TournamentPlacement {
                    nick: "a".parse().unwrap(),
                    placement: 1,
                },
                TournamentPlacement {
                    nick: "b".parse().unwrap(),
                    placement: 2,
                },
            ],
        }),
    );
    room.commit(
        Actor::System,
        EnvelopePayload::ContestState(state("tournament", id, "COMPLETE", 2)),
    );
    let mut session = Session::default();
    session.restore(room.state().await);
    let mut composed = Composed::default();
    composed.prepare(&session, 80, &Palette::new(ColorTier::NoColor));
    let card = composed
        .transcript
        .message(id.to_string().parse().unwrap())
        .unwrap();
    let text = format!(
        "{}\n{}",
        card.source,
        card.widget_rows
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(text.contains("Champion: @a"), "{text}");
    assert!(text.contains("Final placements"), "{text}");
    assert!(text.contains("1. @a") && text.contains("2. @b"), "{text}");
    let export = squad_core::export::render(
        &squad_core::export::ExportSnapshot {
            events: session.snapshot.events.clone(),
            ..Default::default()
        },
        ExportScope::Tournament,
        Some(id),
    )
    .unwrap();
    assert!(export.contains("Champion: a"), "{export}");
    assert!(
        export.contains("1. a") && export.contains("2. b"),
        "{export}"
    );
}

#[tokio::test]
async fn leftover_invalid_verdict_is_visible_and_known_substitution_reaches_card() {
    let room = FakeRoom::new();
    let id = ContestId::new();
    let nicks: [MemberNick; 2] = ["a".parse().unwrap(), "b".parse().unwrap()];
    let judge = JudgeVerdict {
        winner: nicks[0].clone(),
        scores: nicks
            .iter()
            .map(|nick| JudgeScore {
                nick: nick.clone(),
                criteria: [
                    CriterionId::Fit,
                    CriterionId::Feasibility,
                    CriterionId::Originality,
                    CriterionId::SurvivedAttacks,
                ]
                .into_iter()
                .map(|criterion_id| CriterionScore {
                    criterion_id,
                    score: 8,
                    reasoning: "Reason".into(),
                })
                .collect(),
            })
            .collect(),
        reasoning: "Reason".into(),
        what_to_steal_from_loser: vec![],
        tally_override_reason: None,
    };
    let verdict = verdict::assemble_verdict(
        judge,
        &nicks,
        &[(nicks[0].clone(), 0), (nicks[1].clone(), 0)].into(),
    )
    .unwrap();
    let completed = CompletedGeneration {
        generation: GenerationIdentity {
            message_id: MessageId::new(),
            work_id: WorkId::new(),
            trigger_event_id: EventId::new(),
            attempt: 1,
        },
        model: "fixture/replacement".parse().unwrap(),
        finish_reason: FinishReason::Stop,
        usage: None,
    };
    room.commit(
        Actor::System,
        EnvelopePayload::DebatePreflight(DebatePreflight {
            judge_only: false,
            debate_id: id,
            plan_id: PlanId::new(),
            expires_at: "2026-11-29T00:00:00Z".parse().unwrap(),
            estimate: DebateEstimate {
                estimated_usd: 0.,
                reserved_usd: 0.,
                remaining_usd: 1.,
                model_calls: 0,
            },
            judge_model: Some("fixture/replacement".into()),
            warning: Some(
                Text::new("Judge model changed to fixture/replacement because @a is debating.")
                    .unwrap(),
            ),
            confirmation_required: false,
            debaters: nicks.clone(),
            rounds: 2,
            judge_requested: true,
            opening_round_required: false,
        }),
    );
    room.commit(
        Actor::System,
        EnvelopePayload::ContestState(state("debate", id, "COMPLETE", 2)),
    );
    let mut session = Session::default();
    session.restore(room.state().await);
    let value = DebateVerdict {
        debate_id: id,
        case_id: CaseId::new(),
        judge_invocation_id: EventId::new(),
        rubric_version: Text::new("v1").unwrap(),
        completed,
        verdict,
    };
    session.snapshot.models.push(Model {
        nick: Actor::Member("ultra".parse().unwrap()),
        requested_slug: Text::new("fixture/replacement").unwrap(),
        resolved_slug: Text::new("fixture/replacement").unwrap(),
        roster_order: None,
        context_length: 1000,
        pricing: serde_json::json!({"prompt":"0", "completion":"0"}),
        resolved_at: "2026-11-29T00:00:00Z".parse().unwrap(),
    });
    session.contests.get_mut(&id).unwrap().verdict = Some(value.clone());
    let summary = squad_tui::widgets::contest_status::result_summary(
        &session,
        &state("debate", id, "COMPLETE", 2),
    );
    assert!(
        summary.contains("Tie on score · judge picked @a"),
        "{summary}"
    );
    let mut composed = Composed::default();
    composed.prepare(&session, 80, &Palette::new(ColorTier::NoColor));
    let card = composed
        .transcript
        .message(value.completed.generation.message_id)
        .unwrap();
    assert!(
        card.widget_rows
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
            .contains("Judge model changed to ultra because @a is debating.")
    );
    let visible = card
        .widget_rows
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(visible.contains("Judge: ultra"), "{visible}");
    assert!(!visible.contains("fixture/replacement"), "{visible}");
    session
        .contests
        .get_mut(&id)
        .unwrap()
        .verdict
        .as_mut()
        .unwrap()
        .verdict
        .weighted_totals[0]
        .total += 1.;
    // Force the same revalidation the restored committed history receives.
    let mut composed = Composed::default();
    composed.prepare(&session, 80, &Palette::new(ColorTier::NoColor));
    let card = composed
        .transcript
        .message(value.completed.generation.message_id)
        .expect("invalid verdict remains visible");
    assert!(card.source.contains("Verdict could not be verified"));
    assert!(card.source.contains("/export debate"));
    assert!(card.source.contains("$debate"));
}
