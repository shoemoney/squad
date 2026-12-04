use serde_json::json;
use squad_protocol::*;
use squad_tui::{
    composed::Composed,
    fx::{ColorTier, FeedOrigin, FxQueue, Palette},
    session::{FakeRoom, RoomPort, Session},
};
use std::time::Duration;

const MODES: [&str; 19] = [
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

fn payload(state: ContestState) -> EnvelopePayload {
    match state {
        ContestState::Debate(s) => EnvelopePayload::DebateState(s),
        ContestState::Tournament(s) => EnvelopePayload::TournamentState(s),
        ContestState::Grill(s) => EnvelopePayload::GrillState(s),
        ContestState::Census(s) => EnvelopePayload::CensusState(s),
        ContestState::Survey(s) => EnvelopePayload::SurveyState(s),
        ContestState::Probe(s) => EnvelopePayload::ProbeState(s),
        ContestState::Forge(s) => EnvelopePayload::ForgeState(s),
        ContestState::Tune(s) => EnvelopePayload::TuneState(s),
        ContestState::BassAckwardsPrd(s) => EnvelopePayload::BassAckwardsPrdState(s),
        ContestState::Forecast(s) => EnvelopePayload::ForecastState(s),
        ContestState::Decide(s) => EnvelopePayload::DecideState(s),
        ContestState::Negotiate(s) => EnvelopePayload::NegotiateState(s),
        ContestState::BlowItUp(s) => EnvelopePayload::BlowItUpState(s),
        ContestState::NegativeNancy(s) => EnvelopePayload::NegativeNancyState(s),
        ContestState::Readback(s) => EnvelopePayload::ReadbackState(s),
        ContestState::Debugging(s) => EnvelopePayload::DebuggingState(s),
        ContestState::Trace(s) => EnvelopePayload::TraceState(s),
        ContestState::Rank(s) => EnvelopePayload::RankState(s),
        ContestState::Generic(s) if s.kind == ContestKind::Crosscheck => {
            let status = if s.status.as_str() == "CANCELLED" {
                "STOPPED"
            } else {
                s.status.as_str()
            };
            EnvelopePayload::CrosscheckState(CrosscheckState {
                contest_id: s.contest_id,
                plan_id: s.contest_id.to_string().parse().unwrap(),
                plan_version: 1,
                grid_version: 1,
                state_version: s.state_version,
                status: serde_json::from_value(json!(status)).unwrap(),
                step_id: s.step_id,
                terminal_reason: s.terminal_reason,
            })
        }
        other => EnvelopePayload::ContestState(other),
    }
}

fn check(session: &Session, composed: &mut Composed, id: ContestId, heading: &str) {
    composed.prepare(session, 100, &Palette::new(ColorTier::TrueColor));
    let card = composed
        .transcript
        .message(id.to_string().parse().unwrap())
        .expect("terminal card");
    let text = [
        card.source.clone(),
        card.widget_rows
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n"),
    ]
    .into_iter()
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join("\n");
    assert_eq!(text.lines().next().map(str::trim), Some(heading), "{text}");
    assert!(
        text.contains(if heading == "Complete" {
            "/save"
        } else {
            "New request (recommended)"
        }),
        "missing action: {text}"
    );
    for forbidden in [
        "awaiting",
        "waiting",
        "COMPARING",
        "explaining",
        "reporting",
        "insufficient_comparisons",
        "Topic unavailable",
        "preflight",
        "queued",
        "BACKWARD TREES",
        "LAST MUST-HAVES",
        "framing",
        "forecasting",
        "aggregating",
        "extracting",
        "revoting",
        "selecting",
        "judging",
        "collecting",
        "hypothesizing",
        "mutating",
        "scoring",
    ] {
        assert!(!text.contains(forbidden), "{forbidden}: {text}");
    }
    if heading == "Failed" {
        assert!(
            text.contains("Too few valid comparisons"),
            "missing readable reason: {text}"
        );
    }
    assert!(
        text.contains(&squad_tui::widgets::contest_status::action_row(
            session,
            session.contests[&id].state.as_ref().unwrap()
        )),
        "terminal action row: {text}"
    );
    // Every mode's offline terminal fixture is measured at both release viewports.
    for (width, height) in [(80, 24), (120, 36)] {
        let mut fixture = Composed::default();
        fixture.prepare(session, width, &Palette::new(ColorTier::TrueColor));
        let card = fixture
            .transcript
            .message(id.to_string().parse().unwrap())
            .unwrap();
        for line in card
            .before_body
            .iter()
            .chain(&card.widget_rows)
            .chain(&card.after_body)
        {
            assert!(
                line.width() < width as usize,
                "{width}x{height} row overruns: {line}"
            );
            let line = line.to_string();
            assert!(
                !line.trim_start().starts_with("# ") && !line.contains("**"),
                "unrendered Markdown: {line}"
            );
        }
        let area = ratatui::layout::Rect::new(0, 0, width, height);
        let source = format!("{} {} {}", card.source, card.author, card.status);
        let words = source
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect::<std::collections::BTreeSet<_>>();
        for top in (0..fixture.transcript.total_rows()).step_by(height as usize) {
            let mut b = ratatui::buffer::Buffer::empty(area);
            squad_tui::widgets::transcript::render(
                &fixture.transcript,
                top,
                area,
                &mut b,
                &Palette::new(ColorTier::TrueColor),
            );
            for row in b.content.chunks(width as usize) {
                let text = row.iter().map(|c| c.symbol()).collect::<String>();
                if text.chars().last().is_some_and(char::is_alphanumeric) {
                    let end = text.rsplit(|c: char| !c.is_alphanumeric()).next().unwrap();
                    assert!(
                        words.contains(end),
                        "{width}x{height} clips a word without ellipsis: {text}"
                    );
                }
            }
        }
    }
    assert_eq!(composed.outcome_bar.len(), 2);
    assert!(composed.outcome_bar[0].contains(heading));
    assert!(!session.active_contest());
    assert!(
        session
            .cases
            .values()
            .all(|c| c.opened.contest_id != Some(id))
    );
}

#[tokio::test]
async fn all_modes_terminal_cards_live_restore_and_replay() {
    for mode in MODES {
        for (status, heading) in [
            ("COMPLETE", "Complete"),
            ("STOPPED", "Stopped"),
            ("FAILED", "Failed"),
            ("CANCELLED", "Cancelled"),
        ] {
            let room = FakeRoom::new();
            let id = ContestId::new();
            // An internal case can arrive before the first owner state, and again after termination.
            let case = CaseOpened {
                case_id: CaseId::new(),
                judge_invocation_id: EventId::new(),
                work_id: None,
                judge_model: "fixture/judge".parse().unwrap(),
                material: CaseMaterial::Standalone {
                    messages: vec![],
                    question: "fixture question".parse().unwrap(),
                },
                debate_id: None,
                contest_id: Some(id),
            };
            room.commit(Actor::System, EnvelopePayload::CaseOpened(case.clone()));
            let active = match mode {
                "debate" => "JUDGING",
                "tournament" => "JUDGING",
                "grill" => "PREFLIGHT",
                "census" | "survey" | "probe" | "crosscheck" => "PREFLIGHT",
                "rank" => "COMPARING",
                "forecast" => "EXPLAINING",
                _ => "PREFLIGHT",
            };
            room.commit(Actor::System, payload(state(mode, id, active, 1)));
            room.commit(
                Actor::System,
                EnvelopePayload::WorkState(WorkStateEvent {
                    work_id: WorkId::new(),
                    trigger_event_id: EventId::new(),
                    target: Target::Member("a".parse().unwrap()),
                    context_id: ContextId("fixture".into()),
                    attempt: 1,
                    status: WorkStatus::Queued,
                    error: None,
                    debate_id: None,
                    case_id: None,
                    contest_id: Some(id),
                }),
            );
            room.commit(Actor::System, payload(state(mode, id, status, 2)));
            room.commit(
                Actor::System,
                EnvelopePayload::CaseOpened(CaseOpened {
                    case_id: CaseId::new(),
                    ..case
                }),
            );
            let snapshot = room.state().await;
            let mut live = Session::default();
            let mut composed = Composed::default();
            for event in &snapshot.events {
                live.reduce(
                    FeedItem::Committed(event.clone()),
                    FeedOrigin::Live,
                    Duration::ZERO,
                    &mut FxQueue::new(),
                );
                composed.prepare(&live, 100, &Palette::new(ColorTier::TrueColor));
            }
            check(&live, &mut composed, id, heading);
            let mut replay = Session::default();
            for event in &snapshot.events {
                replay.reduce(
                    FeedItem::Committed(event.clone()),
                    FeedOrigin::Replay,
                    Duration::ZERO,
                    &mut FxQueue::new(),
                );
            }
            check(&replay, &mut Composed::default(), id, heading);
            let mut restored = Session::default();
            restored.restore(snapshot);
            check(&restored, &mut Composed::default(), id, heading);
        }
    }
}

#[tokio::test]
async fn terminal_rank_keeps_report_without_comparison_phase() {
    use squad_protocol::rank::*;
    use std::collections::BTreeMap;
    let room = FakeRoom::new();
    let id = ContestId::new();
    let participants = vec![
        "a".parse().unwrap(),
        "b".parse().unwrap(),
        "c".parse().unwrap(),
    ];
    let (pairs, votes_per_pair, deal) = squad_core::orchestrator::rank::design(3, &participants, 2);
    let mut report = RankReport {
        setup: RankSetup {
            criterion: "Impact".into(),
            items: (1..=3)
                .map(|i| RankItem {
                    item_id: format!("I{i}"),
                    text: format!("Proposal {i}"),
                })
                .collect(),
            participants,
            pairs,
            votes_per_pair,
            deal,
            models: BTreeMap::new(),
            prompt_refs: BTreeMap::new(),
            room_words: 500,
        },
        batches: BTreeMap::new(),
        tally: None,
        explanation: None,
        skipped: vec![],
        reason: "ranked".into(),
    };
    for (nick, deals) in &report.setup.deal {
        report.batches.insert(
            nick.clone(),
            RankBatch {
                choices: deals
                    .iter()
                    .map(|deal| RankChoice {
                        pair_id: deal.pair_id.clone(),
                        winner: if deal.a < deal.b {
                            RankWinner::A
                        } else {
                            RankWinner::B
                        },
                        reason: "Lower numbered proposal has more impact".into(),
                    })
                    .collect(),
            },
        );
    }
    report.tally = Some(squad_core::orchestrator::rank::aggregate(
        &report.setup,
        &report.batches,
    ));
    room.commit(Actor::System, payload(state("rank", id, "COMPARING", 1)));
    room.commit(
        Actor::System,
        EnvelopePayload::ContestArtifact(ContestArtifact {
            contest_id: id,
            step_id: StepId::new(),
            artifact_kind: "rank.report".parse().unwrap(),
            work_id: None,
            source_refs: vec![],
            data: json!({}),
            kind: Some(ContestKind::Rank),
            round: Some(0),
            actor: Some(Actor::Judge),
            audience: Some(ArtifactAudience::Human),
            body: Some(serde_json::to_value(report).unwrap()),
        }),
    );
    room.commit(Actor::System, payload(state("rank", id, "COMPLETE", 2)));
    let mut session = Session::default();
    session.restore(room.state().await);
    let mut composed = Composed::default();
    check(&session, &mut composed, id, "Complete");
    let card = composed
        .transcript
        .message(id.to_string().parse().unwrap())
        .unwrap();
    assert!(
        card.source
            .contains("Result: ranked by the accepted pairwise comparisons."),
        "{}",
        card.source
    );
    assert!(!card.source.contains("Result: ranked\n"));
    for order in ["1. Proposal 1", "2. Proposal 2", "3. Proposal 3"] {
        assert!(card.source.contains(order), "{}", card.source);
    }
    assert!(!card.source.contains("No fitted order"));
    assert!(!card.source.contains("## COMPARISONS"));
    let exports = composed.terminal_exports;
    composed.invalidate_artifacts();
    composed.prepare(&session, 100, &Palette::new(ColorTier::TrueColor));
    assert_eq!(
        composed.terminal_exports, exports,
        "unchanged contest re-exported"
    );
    let old_revision = composed
        .transcript
        .message(id.to_string().parse().unwrap())
        .unwrap()
        .presentation
        .report_revision;
    session.contests.get_mut(&id).unwrap().state = Some(state("rank", id, "FAILED", 3));
    composed.prepare(&session, 100, &Palette::new(ColorTier::TrueColor));
    assert!(
        composed.terminal_exports > exports,
        "state version must invalidate cache without changing event count"
    );
    let card = composed
        .transcript
        .message(id.to_string().parse().unwrap())
        .unwrap();
    assert!(card.source.contains("Failed"));
    assert_ne!(card.presentation.report_revision, old_revision);
    let exports = composed.terminal_exports;
    composed.prepare(&session, 100, &Palette::new(ColorTier::NoColor));
    assert!(
        composed.terminal_exports > exports,
        "palette must invalidate cache"
    );
    let exports = composed.terminal_exports;
    composed.toggle_verdict();
    composed.prepare(&session, 100, &Palette::new(ColorTier::TrueColor));
    assert!(
        composed.terminal_exports > exports,
        "details must refresh report"
    );
}

#[test]
fn failed_rank_report_explains_insufficient_comparisons() {
    use squad_tui::widgets::contest_status::terminal_report;
    // Reuse a public serialized report with no accepted batches; no engine or API needed.
    let participants = vec![
        "a".parse().unwrap(),
        "b".parse().unwrap(),
        "c".parse().unwrap(),
    ];
    let (pairs, votes_per_pair, deal) = squad_core::orchestrator::rank::design(3, &participants, 2);
    let body = json!({"setup":{"criterion":"Impact", "items":[], "participants":participants, "pairs":pairs,"votesPerPair":votes_per_pair,"deal":deal,"models":{},"promptRefs":{},"roomWords":500},"batches":{},"tally":null,"explanation":null,"skipped":[],"reason":"insufficient_comparisons"});
    let artifact = EnvelopePayload::ContestArtifact(ContestArtifact {
        contest_id: ContestId::new(),
        step_id: StepId::new(),
        artifact_kind: "rank.report".parse().unwrap(),
        work_id: None,
        source_refs: vec![],
        data: json!({}),
        kind: Some(ContestKind::Rank),
        round: Some(0),
        actor: Some(Actor::Judge),
        audience: Some(ArtifactAudience::Human),
        body: Some(body),
    });
    let text = terminal_report(&artifact).expect("rank report");
    assert!(text.contains("Too few valid comparisons"), "{text}");
    assert!(!text.contains("insufficient_comparisons"));
}

#[tokio::test]
async fn terminal_debate_preserves_committed_arguments() {
    let room = FakeRoom::new();
    let id = ContestId::new();
    room.commit(Actor::System, payload(state("debate", id, "JUDGING", 1)));
    room.commit(
        Actor::Member("a".parse().unwrap()),
        EnvelopePayload::DebateTurn(DebateTurn {
            generation: GenerationIdentity {
                message_id: MessageId::new(),
                work_id: WorkId::new(),
                trigger_event_id: EventId::new(),
                attempt: 1,
            },
            debate_id: id,
            round: 1,
            speaker: "a".parse().unwrap(),
            outcome: DebateTurnOutcome::Completed {
                content: "Preserve durable receipts.".into(),
                model: "fixture/member".parse().unwrap(),
                finish_reason: FinishReason::Stop,
                usage: None,
            },
        }),
    );
    room.commit(Actor::System, payload(state("debate", id, "COMPLETE", 2)));
    let mut session = Session::default();
    session.restore(room.state().await);
    let mut composed = Composed::default();
    check(&session, &mut composed, id, "Complete");
    assert!(
        composed
            .transcript
            .message(id.to_string().parse().unwrap())
            .unwrap()
            .source
            .contains("Preserve durable receipts.")
    );
}

#[test]
fn unjudged_debate_is_complete_and_offers_save() {
    let state = state("debate", ContestId::new(), "COMPLETE_UNJUDGED", 2);
    let lines = squad_tui::widgets::contest_status::terminal_lines(&state).unwrap();
    assert_eq!(lines[0], "Complete · unjudged");
    assert!(lines[2].contains("/save"));
}

#[test]
fn a_debate_with_no_judge_outside_it_says_so_in_plain_words() {
    let failed = state("debate", ContestId::new(), "FAILED", 2);
    let mut value = serde_json::to_value(&failed).unwrap();
    value["state"]["terminalReason"] = json!("MODEL_UNAVAILABLE");
    let failed: ContestState = serde_json::from_value(value).unwrap();
    let lines = squad_tui::widgets::contest_status::terminal_lines(&failed).unwrap();
    assert_eq!(lines[0], "Failed");
    for (width, height) in [(80, 24), (160, 50)] {
        use ratatui::{
            buffer::Buffer,
            layout::Rect,
            widgets::{Paragraph, Widget, Wrap},
        };
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        Paragraph::new(lines.join("\n"))
            .wrap(Wrap { trim: false })
            .render(area, &mut buffer);
        let screen = buffer
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        if width == 80 {
            let rows = buffer
                .content
                .chunks(80)
                .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n");
            insta::assert_snapshot!("retained_failure_card_80x24", rows);
        }
        assert!(
            !screen.contains("Enter: send"),
            "retained card cannot claim input ownership: {screen}"
        );
    }
    // Keep the cause, then offer recovery that works with this small roster.
    assert!(squad_core::orchestrator::judge::NO_ELIGIBLE_JUDGE.starts_with(&lines[1]));
    assert_eq!(
        lines[2],
        "Draft kept for editing.\n\n> New chat (recommended): in input, type @all and your edited question. F6 switches focus.\n\nModels: /models opens setup and scan choices.\n\nCredits: open openrouter.ai/credits.\n\nExit: Ctrl+C quit options."
    );
    assert!(
        !lines.join(" ").contains("MODEL UNAVAILABLE")
            && !lines[2].contains("New request (recommended)")
    );
    // Another reason on the same kind of card is unchanged.
    let other = state("debate", ContestId::new(), "FAILED", 2);
    let other = squad_tui::widgets::contest_status::terminal_lines(&other).unwrap();
    assert!(other[2].starts_with("> New request (recommended)"));
}

#[tokio::test]
async fn terminal_cleanup_preserves_explicit_judge_conversations() {
    use squad_tui::widgets::case::CaseEntry;
    for timing in ["before", "after", "followup"] {
        let room = FakeRoom::new();
        let id = ContestId::new();
        room.commit(Actor::System, payload(state("debate", id, "JUDGING", 1)));
        let opened = CaseOpened {
            case_id: CaseId::new(),
            judge_invocation_id: EventId::new(),
            work_id: None,
            judge_model: "fixture/judge".parse().unwrap(),
            material: CaseMaterial::Standalone {
                messages: vec![],
                question: "Explain the result".parse().unwrap(),
            },
            debate_id: Some(id),
            contest_id: Some(id),
        };
        room.commit(Actor::System, EnvelopePayload::CaseOpened(opened.clone()));
        let invocation = if timing == "followup" {
            EventId::new()
        } else {
            opened.judge_invocation_id
        };
        let ruling = CaseRuling {
            completed: CompletedGeneration {
                generation: GenerationIdentity {
                    message_id: MessageId::new(),
                    work_id: WorkId::new(),
                    trigger_event_id: EventId::new(),
                    attempt: 1,
                },
                model: opened.judge_model.clone(),
                finish_reason: FinishReason::Stop,
                usage: None,
            },
            case_id: opened.case_id,
            judge_invocation_id: invocation,
            in_reply_to_event_id: EventId::new(),
            content: "Accepted judge answer.".parse().unwrap(),
        };
        if timing == "before" {
            room.commit(Actor::Judge, EnvelopePayload::CaseRuling(ruling.clone()));
        }
        room.commit(Actor::System, payload(state("debate", id, "COMPLETE", 2)));
        if timing == "followup" {
            room.commit(
                Actor::System,
                EnvelopePayload::CaseFollowup(CaseFollowup {
                    case_id: opened.case_id,
                    user_event_id: EventId::new(),
                    judge_invocation_id: invocation,
                    work_id: WorkId::new(),
                }),
            );
        }
        if timing != "before" {
            room.commit(Actor::Judge, EnvelopePayload::CaseRuling(ruling));
        }
        // A repeated authoritative boundary must not discard an accepted answer.
        room.commit(Actor::System, payload(state("debate", id, "COMPLETE", 3)));
        let snapshot = room.state().await;
        for restore in [false, true] {
            let mut session = Session::default();
            if restore {
                session.restore(snapshot.clone());
            } else {
                for event in &snapshot.events {
                    session.reduce(
                        FeedItem::Committed(event.clone()),
                        FeedOrigin::Live,
                        Duration::ZERO,
                        &mut FxQueue::new(),
                    );
                }
            }
            let case = session
                .cases
                .get(&opened.case_id)
                .expect("accepted conversation");
            assert!(case.entries.iter().any(|entry| matches!(entry, CaseEntry::Ruling(r) if r.content.as_str() == "Accepted judge answer.")));
            if timing == "followup" {
                assert!(
                    case.entries
                        .iter()
                        .any(|entry| matches!(entry, CaseEntry::Followup { .. }))
                );
            }
            let mut composed = Composed::default();
            composed.prepare(&session, 100, &Palette::new(ColorTier::TrueColor));
            let card = composed
                .transcript
                .message(opened.case_id.to_string().parse().unwrap())
                .unwrap();
            let text = card
                .widget_rows
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            assert!(text.contains("Accepted judge answer."));
            assert!(!text.contains("awaiting"));
        }
    }
}

#[test]
fn accepted_verdict_case_offers_followup_without_waiting() {
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_tui::widgets::case::{CaseView, render};
    let opened = CaseOpened {
        case_id: CaseId::new(),
        judge_invocation_id: EventId::new(),
        work_id: None,
        judge_model: "fixture/judge".parse().unwrap(),
        material: CaseMaterial::Standalone {
            messages: vec![],
            question: "Explain the result".parse().unwrap(),
        },
        debate_id: None,
        contest_id: Some(ContestId::new()),
    };
    let mut view = CaseView::from(&opened);
    view.original_verdict = Some(EventId::new());
    let mut buffer = Buffer::empty(Rect::new(0, 0, 100, 20));
    render(
        &view,
        buffer.area,
        &mut buffer,
        &Palette::new(ColorTier::TrueColor),
    );
    let text = buffer
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(text.contains("Accepted verdict"));
    assert!(text.contains("Ask a follow-up with @judge"));
    assert!(!text.contains("awaiting"));
}

#[test]
fn compact_report_hides_diagnostics_but_preserves_answer() {
    let text = format!(
        "Winner: @a\n\n## Borda\nprivate tally\n## Decision tree\nInspect lamp\nCase {}",
        CaseId::new()
    );
    let compact = squad_tui::widgets::contest_status::compact_report(&text);
    assert!(compact.contains("Winner: @a"));
    assert!(compact.contains("Inspect lamp"));
    assert!(!compact.contains("private tally"));
    assert!(!compact.contains('-'));
    let stable_id = "99a22acf-d81d-4f60-a249-0a372ec7cd13";
    let compact = squad_tui::widgets::contest_status::compact_report(&format!(
        "Case {stable_id}: preserve this finding"
    ));
    assert!(!compact.contains(stable_id), "{compact}");
    assert!(compact.contains("preserve this finding"));
    let path = format!("PRD saved to /tmp/sessions/{stable_id}/exports/prd-{stable_id}.md");
    assert_eq!(
        squad_tui::widgets::contest_status::compact_report(&path),
        path
    );
    let saved = format!("Saved report: /tmp/sessions/{stable_id}/exports/queue-prd.md");
    assert_eq!(
        squad_tui::widgets::contest_status::compact_report(&saved),
        saved
    );
    let display = squad_tui::widgets::contest_status::compact_report_for_width(&saved, 60);
    assert!(
        unicode_width::UnicodeWidthStr::width(display.as_str()) <= 60,
        "{display}"
    );
    assert!(
        display.contains("queue-prd.md") && !display.contains("/tmp/"),
        "{display}"
    );
    assert!(!display.contains(stable_id), "{display}");
    let shown = squad_tui::widgets::contest_status::compact_report_for_width(&path, 52);
    assert!(shown.starts_with("PRD saved to ") && shown.ends_with(".md"));
    assert!(
        !shown.contains("/tmp/"),
        "display locators hide temporary roots"
    );
    assert!(shown.contains('…') && shown.lines().count() == 1);
    assert!(unicode_width::UnicodeWidthStr::width(shown.as_str()) <= 52);
    assert_ne!(shown, path, "long locators are shortened in the middle");
    let census = squad_tui::widgets::contest_status::compact_report(
        "Findings\nChao1 provenance: raw counts\nDiscovery curve\nPass 1: one finding",
    );
    assert!(!census.contains("raw counts"));
    assert!(census.contains("Pass 1: one finding"));
}

#[test]
fn readback_reports_complete_with_open_questions() {
    let report = serde_json::from_value::<readback::ReadbackReport>(json!({
        "rounds": [{"spec":"Retention", "interpretations":{}, "provenance":{},
            "ledger":{"entries":[{"entryId":"E1","passage":"retains records","question":"How long?",
                "readings":[],"behaviourChange":"Retention duration"}]},
            "choices":null,"rewrite":null,"skipped":[]}],
        "rawAnswers":[], "finalSpec":"Retention", "reason":"rounds_complete",
        "lastRewriteNotReadBack":false,"convergence":[]
    }))
    .unwrap();
    let id = ContestId::new();
    let mut session = Session::default();
    let mut view = squad_tui::session::ContestView {
        state: Some(state("readback", id, "COMPLETE", 2)),
        ..Default::default()
    };
    view.artifacts.insert(
        EventId::new(),
        ContestArtifact {
            contest_id: id,
            step_id: StepId::new(),
            artifact_kind: "readback.report".parse().unwrap(),
            work_id: None,
            source_refs: vec![],
            data: json!({}),
            kind: Some(ContestKind::Readback),
            round: None,
            actor: None,
            audience: Some(ArtifactAudience::Human),
            body: Some(serde_json::to_value(&report).unwrap()),
        },
    );
    session.contests.insert(id, view);
    assert_eq!(
        session.contest_lifecycle(id).unwrap().status,
        squad_tui::session::LifecycleStatus::CompleteWithOpenItems
    );
    let text = squad_core::export::readback::report_text(&report, false);
    assert!(text.starts_with("Complete with 1 open items"));
    assert!(text.lines().take(4).any(|l| l.contains("How long?")));
    for reason in [
        "stopped",
        "judge_attempts_exhausted",
        "insufficient_readings",
    ] {
        let mut partial = report.clone();
        partial.reason = reason.into();
        let text = squad_core::export::readback::report_text(&partial, false);
        assert!(!text.contains("Complete"), "{text}");
        assert!(text.starts_with("1 open items"), "{text}");
    }
}

#[tokio::test]
async fn accepted_case_title_uses_owning_debate_live_and_resume() {
    let room = FakeRoom::new();
    let id = ContestId::new();
    let setup = DebateSetup {
        debate_id: id,
        topic_message_id: MessageId::new(),
        topic_text: "Earlier unrelated chat".into(),
        solutions: ["a", "b"].map(|nick| DebateSolution {
            nick: nick.parse().unwrap(),
            message_id: MessageId::new(),
            text: "Solution".into(),
        }),
        instruction: "Compare designs".into(),
        rounds: 1,
        judge_model: "fixture/judge".into(),
        judge_swapped: false,
    };
    room.commit(Actor::System, EnvelopePayload::DebateSetup(setup.clone()));
    room.commit(
        Actor::System,
        EnvelopePayload::DebateOpening(DebateOpening {
            debate_id: id,
            debaters: ["a".parse().unwrap(), "b".parse().unwrap()],
            topic_message_id: setup.topic_message_id,
            topic_text: "Earlier unrelated chat".parse().unwrap(),
            instruction: String::new(),
            rounds: 1,
            round: 0,
        }),
    );
    room.commit(Actor::System, EnvelopePayload::DebateSetup(setup.clone()));
    let opened = CaseOpened {
        case_id: CaseId::new(),
        judge_invocation_id: EventId::new(),
        work_id: None,
        judge_model: "fixture/judge".parse().unwrap(),
        material: CaseMaterial::Debate {
            setup,
            rubric_version: "v1".parse().unwrap(),
        },
        debate_id: Some(id),
        contest_id: Some(id),
    };
    room.commit(Actor::System, EnvelopePayload::CaseOpened(opened.clone()));
    let snapshot = room.state().await;
    for restored in [false, true] {
        let mut session = Session::default();
        if restored {
            session.restore(snapshot.clone());
        } else {
            for event in &snapshot.events {
                session.reduce(
                    FeedItem::Committed(event.clone()),
                    FeedOrigin::Live,
                    Duration::ZERO,
                    &mut FxQueue::new(),
                );
            }
        }
        let mut composed = Composed::default();
        composed.prepare(&session, 80, &Palette::new(ColorTier::TrueColor));
        let card = composed
            .transcript
            .message(opened.case_id.to_string().parse().unwrap())
            .unwrap();
        let text = card
            .widget_rows
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("Compare designs"), "{text}");
        assert!(!text.contains("Earlier unrelated chat"), "{text}");
    }
}

#[tokio::test]
async fn outcome_bar_survives_scroll_and_notice_at_80x24() {
    use ratatui::{Terminal, backend::TestBackend, layout::Size};
    use squad_tui::{app::App, fx::TerminalCaps};
    let room = FakeRoom::new();
    let id = ContestId::new();
    room.commit(Actor::System, payload(state("rank", id, "COMPLETE", 2)));
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    app.session.restore(room.state().await);
    app.session.transcript.follow = false;
    app.notice = Some("Saved report".into());
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    let row = |y: usize| {
        terminal.backend().buffer().content[y * 80..(y + 1) * 80]
            .iter()
            .map(|c| c.symbol())
            .collect::<String>()
    };
    assert!(row(19).contains("rank · Complete"));
    assert!(row(23).contains("/save · /export") && row(23).contains("F7 details"));
    assert!(row(20).contains("Saved report"));
    assert!(row(22).contains("F1 help"));
}

#[tokio::test]
async fn outcome_bar_has_one_bold_headline_and_an_action_row_at_normal_weight() {
    use ratatui::{Terminal, backend::TestBackend, layout::Size, style::Modifier};
    use squad_tui::{app::App, fx::TerminalCaps};
    let room = FakeRoom::new();
    let id = ContestId::new();
    room.commit(Actor::System, payload(state("rank", id, "COMPLETE", 2)));
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    app.session.restore(room.state().await);
    app.session.transcript.follow = false;
    app.notice = Some("Saved report".into());
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    let buffer = terminal.backend().buffer();
    let bold = |y: u16| {
        (0..80)
            .filter(|x| buffer[(*x, y)].symbol() != " ")
            .all(|x| buffer[(x, y)].modifier.contains(Modifier::BOLD))
    };
    assert!(bold(19), "the headline row is the one bold element");
    assert!(!bold(23), "the single completion footer is not bold too");
    let hint_row = 20;
    assert!(
        !(0..80).any(|x| buffer[(x, hint_row)].modifier.contains(Modifier::BOLD)),
        "the notice hint no longer shouts"
    );
}

#[test]
fn compact_styled_reports_preserve_severity_and_split_identifiers() {
    use ratatui::{
        style::{Color, Style},
        text::{Line, Span},
    };
    let id = "99a22acf-d81d-4f60-a249-0a372ec7cd13";
    let lines = vec![Line::from(vec![
        Span::styled("🔥 Critical ", Style::default().fg(Color::Red)),
        Span::styled(id[..18].to_owned(), Style::default().fg(Color::Green)),
        Span::styled(
            format!("{} survives", &id[18..]),
            Style::default().fg(Color::Blue),
        ),
    ])];
    let result = squad_tui::widgets::contest_status::compact_styled_report(&lines);
    assert_eq!(result[0].to_string(), "🔥 Critical item survives");
    assert_eq!(result[0].spans[0].style.fg, Some(Color::Red));
    assert!(
        result[0]
            .spans
            .iter()
            .any(|s| s.content == "item" && s.style.fg == Some(Color::Green))
    );
    assert_eq!(result[0].spans.last().unwrap().style.fg, Some(Color::Blue));
}

#[tokio::test]
async fn partial_result_action_is_shared_with_recovery_help() {
    use squad_tui::{
        app::App,
        fx::TerminalCaps,
        help::{self, DeadEnd},
        widgets::contest_status,
    };
    let room = FakeRoom::default();
    let id = ContestId::new();
    room.commit(Actor::System, payload(state("rank", id, "FAILED", 1)));
    let mut a = App::new(
        TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(80, 24)).unwrap(),
    );
    a.session.restore(room.state().await);
    let s = a.session.contests[&id].state.as_ref().unwrap();
    assert_eq!(contest_status::result_action(&a.session, s), "/export rank");
    assert!(help::recovery_message(&a, DeadEnd::Failed).contains("/export rank"));
    a.session.contests.get_mut(&id).unwrap().artifacts.insert(
        EventId::new(),
        ContestArtifact {
            contest_id: id,
            step_id: StepId::new(),
            artifact_kind: "rank.report".parse().unwrap(),
            work_id: None,
            source_refs: vec![],
            data: json!({}),
            kind: Some(ContestKind::Rank),
            round: Some(0),
            actor: Some(Actor::Judge),
            audience: Some(ArtifactAudience::Human),
            body: Some(json!({})),
        },
    );
    let s = a.session.contests[&id].state.as_ref().unwrap();
    assert_eq!(contest_status::result_action(&a.session, s), "/save");
    assert!(help::recovery_message(&a, DeadEnd::Failed).contains("/save"));
}

#[tokio::test]
async fn outcome_bar_dismisses_and_clears_on_new_request_and_clear() {
    use squad_tui::{
        app::{App, EscapeAction},
        fx::TerminalCaps,
    };
    let room = FakeRoom::new();
    let id = ContestId::new();
    room.commit(Actor::System, payload(state("rank", id, "COMPLETE", 2)));
    for request in [
        None,
        Some(Request::Clear {
            request_id: EventId::new(),
        }),
        Some(Request::SetVars {
            request_id: EventId::new(),
            updates: vec![],
        }),
    ] {
        let mut app = App::new(
            TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(80, 24)).unwrap(),
        );
        app.session.restore(room.state().await);
        app.composed.prepare(&app.session, 80, &app.theme.palette);
        assert!(app.composed.outcome_bar[1].contains("Esc dismiss"));
        if let Some(request) = request {
            app.queue(request);
        } else {
            assert_eq!(app.escape_action(Duration::ZERO), EscapeAction::Outcome);
            app.escape(Duration::ZERO);
        }
        app.composed.prepare(&app.session, 80, &app.theme.palette);
        assert!(app.composed.outcome_bar.is_empty());
        app.composed.invalidate_artifacts();
        app.composed.prepare(&app.session, 80, &app.theme.palette);
        assert!(app.composed.outcome_bar.is_empty());
    }
}

#[tokio::test]
async fn refused_local_save_clears_draft_keeps_history_and_recipient_label() {
    use ratatui::{Terminal, backend::TestBackend, layout::Size};
    use squad_tui::{app::App, fx::TerminalCaps, widgets::input::EditorAction};
    let room = FakeRoom::new();
    room.commit(
        Actor::System,
        payload(state("forecast", ContestId::new(), "FAILED", 2)),
    );
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    app.session.restore(room.state().await);
    let _ = app.input.apply(EditorAction::Insert("/save".into()));
    app.submit();
    assert!(
        app.notice
            .as_deref()
            .unwrap()
            .contains("No partial forecast result")
    );
    assert_eq!(app.input.text(), "");
    assert!(app.pending_save.is_none());
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(screen.contains("Input · To squad"), "{screen}");
    let _ = app.input.apply(EditorAction::HistoryPrevious);
    assert_eq!(app.input.text(), "/save");
}

fn human(id: ContestId, kind: ContestKind) -> squad_protocol::parser::PendingHuman {
    squad_protocol::parser::PendingHuman {
        contest_id: id,
        kind,
        state_version: 1,
        step_id: StepId::new(),
        prompt: "Run the test\nand report the observation".into(),
        items: vec![],
        choices: vec![],
        outcome_labels: vec!["O1".into()],
        answers: Default::default(),
    }
}

#[tokio::test]
async fn lifecycle_all_modes_commands_replay_and_resume() {
    use squad_tui::session::LifecycleStatus;
    for mode in MODES {
        for command in [
            "ordinary",
            "/answer O1 observed",
            "/continue",
            "/stop",
            "cancel preflight",
        ] {
            let room = FakeRoom::new();
            let id = ContestId::new();
            let active = state(
                mode,
                id,
                if mode == "debate" {
                    "JUDGING"
                } else if mode == "rank" {
                    "COMPARING"
                } else {
                    "PREFLIGHT"
                },
                1,
            );
            let kind = squad_tui::widgets::contest_status::identity(&active).2;
            room.commit(Actor::System, payload(active.clone()));
            let terminal = if command == "/stop" {
                "STOPPED"
            } else if command == "cancel preflight" {
                "CANCELLED"
            } else {
                "COMPLETE"
            };
            room.commit(Actor::System, payload(state(mode, id, terminal, 2)));
            // Commands can be echoed after the terminal state; they are not new chat.
            if command.starts_with('/') {
                room.commit(
                    Actor::Me,
                    EnvelopePayload::UserMessage(UserMessage {
                        input: UserMessageInput {
                            tournament_entry_tokens: None,
                            message_id: MessageId::new(),
                            text: command.parse().unwrap(),
                            quote: None,
                            reply_to: None,
                        },
                        body: command.into(),
                        resolved_quotes: vec![],
                        debate_id: None,
                        case_id: None,
                        contest_id: Some(id),
                    }),
                );
            }
            let snapshot = room.state().await;
            for origin in [FeedOrigin::Live, FeedOrigin::Replay] {
                let mut session = Session::default();
                for event in &snapshot.events {
                    session.reduce(
                        FeedItem::Committed(event.clone()),
                        origin,
                        Duration::ZERO,
                        &mut FxQueue::new(),
                    );
                }
                assert!(
                    !session.active_contest(),
                    "{mode} {command} left active state"
                );
                assert!(
                    session.snapshot.context.active_contest.is_none(),
                    "{mode} {command} retained the active flag"
                );
                // Simulate a stale room context delivered across a resync.
                session.snapshot.context.active_contest = Some(active.clone());
                session.snapshot.context.pending_human = Some(human(id, kind));
                assert!(
                    !session.active_contest(),
                    "canonical terminal state must win over a stale active flag"
                );
                let lifecycle = session.latest_lifecycle().unwrap();
                assert!(lifecycle.status.is_terminal(), "{mode} {command}");
                assert!(lifecycle.context_line().starts_with("Latest result:"));
                assert!(!lifecycle.next_actions.contains("/stop"));
                let mut composed = Composed::default();
                composed.prepare(&session, 120, &Palette::new(ColorTier::TrueColor));
                assert!(
                    composed.outcome_bar[0].contains(lifecycle.status.label()),
                    "{mode} {command}: {:?}",
                    composed.outcome_bar
                );
                session.snapshot.context.active_contest = None;
                session.snapshot.context.pending_human = None;
                let mut resumed = Session::default();
                resumed.restore(session.snapshot.clone());
                assert_eq!(resumed.latest_lifecycle().unwrap().status, lifecycle.status);
                if terminal == "COMPLETE" {
                    assert_eq!(lifecycle.status, LifecycleStatus::Complete);
                }
            }
        }
    }
}

#[test]
fn lifecycle_waits_for_real_human_step_and_terminal_wins() {
    use squad_tui::session::{ContestView, LifecycleStatus};
    let id = ContestId::new();
    let mut session = Session::default();
    session.contests.insert(
        id,
        ContestView {
            state: Some(state("debug", id, "PREFLIGHT", 1)),
            ..Default::default()
        },
    );
    session.snapshot.context.active_contest = session.contests[&id].state.clone();
    session.snapshot.context.pending_human = Some(human(id, ContestKind::Debugging));
    assert_eq!(
        session.latest_lifecycle().unwrap().status,
        LifecycleStatus::HumanWaiting
    );
    assert!(
        session
            .latest_lifecycle()
            .unwrap()
            .next_actions
            .contains("/answer O1")
    );
    let mut composed = Composed::default();
    composed.prepare(&session, 80, &Palette::new(ColorTier::TrueColor));
    assert!(composed.outcome_bar.join(" ").contains("waiting for you"));
    assert!(composed.outcome_bar[0].contains("Run the test"));
    assert!(!composed.outcome_bar[0].contains('\n'));
    // A partial /answer may retain the same contest state version.
    composed.dismiss_outcome(Some(id));
    composed.prepare(&session, 80, &Palette::new(ColorTier::TrueColor));
    assert!(composed.outcome_bar[0].contains("waiting for you"));
    session
        .snapshot
        .context
        .pending_human
        .as_mut()
        .unwrap()
        .outcome_labels = vec!["O7".into()];
    assert!(
        session
            .latest_lifecycle()
            .unwrap()
            .next_actions
            .contains("/answer O7")
    );
    session.contests.get_mut(&id).unwrap().state = Some(state("debug", id, "COMPLETE", 2));
    assert_eq!(
        session.latest_lifecycle().unwrap().status,
        LifecycleStatus::Complete
    );
    composed = Composed::default();
    composed.prepare(&session, 80, &Palette::new(ColorTier::TrueColor));
    assert!(composed.outcome_bar[0].contains("Complete"));
    let mut app = squad_tui::app::App::new(
        squad_tui::fx::TerminalCaps::resolve(|_| None, false, (120, 40).into()).unwrap(),
    );
    app.guided.screen = None;
    app.focus_input = true;
    app.session = session;
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    let frame: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(!frame.contains("Run the test"), "stale human card: {frame}");
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let notice = app.help.as_ref().unwrap().notice.as_deref().unwrap();
    assert!(notice.starts_with("Latest result:"), "{notice}");
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(
        !matches!(app.pending, Some(Request::HumanAnswer { .. })),
        "stale Enter submitted an answer"
    );
    app.session.snapshot.context.roster = ["alpha", "beta", "gamma"]
        .map(|nick| nick.parse().unwrap())
        .to_vec();
    app.input
        .apply(squad_tui::widgets::input::EditorAction::Insert(
            "@all $forge Design a durable queue".into(),
        ))
        .unwrap();
    app.refresh_preview();
    assert!(
        app.preview.is_ok(),
        "completed work blocked a new mode: {:?}",
        app.preview
    );
}

#[test]
fn help_lifecycle_accessor_distinguishes_running_from_latest_result() {
    use squad_tui::session::ContestView;
    let id = ContestId::new();
    let mut session = Session::default();
    session.contests.insert(
        id,
        ContestView {
            state: Some(state("survey", id, "PREFLIGHT", 1)),
            ..Default::default()
        },
    );
    session.snapshot.context.active_contest = session.contests[&id].state.clone();
    assert_eq!(
        session.latest_lifecycle().unwrap().context_line(),
        "Now running: survey · Running"
    );
    session.contests.get_mut(&id).unwrap().state = Some(state("survey", id, "COMPLETE", 2));
    let result = session.latest_lifecycle().unwrap();
    assert_eq!(result.context_line(), "Latest result: survey · Complete");
    assert!(result.next_actions.contains("/save"));
    assert!(!result.next_actions.contains("/stop"));
}

#[test]
fn lifecycle_summaries_use_actual_cell_width_and_rounded_numbers() {
    use squad_tui::widgets::contest_status::{fit_summary, owned_summary};
    use unicode_width::UnicodeWidthStr;
    for mode in MODES {
        let id = ContestId::new();
        let kind = squad_tui::widgets::contest_status::identity(&state(mode, id, "COMPLETE", 1)).2;
        let summary = owned_summary(
            kind,
            "Repair data loss (score 0.440500497); 界界 preserve every accepted answer and its provenance with enough words to fill a wide terminal",
        );
        assert!(summary.contains("0.44"));
        assert!(!summary.contains("0.4405"));
        for width in [80, 120] {
            let line = fit_summary(&summary, width);
            assert!(line.width() <= width);
            assert!(line.ends_with('…'));
        }
    }
    assert_eq!(fit_summary("winner: 界界", 12), "winner: 界界");
    assert_eq!(fit_summary("Repair data loss", 13), "Repair data…");
    assert_eq!(fit_summary("abc", 0), "");
    assert_eq!(fit_summary("👩‍💻👩‍💻界界", 7), "👩‍💻👩‍💻界…");
    assert!(
        owned_summary(ContestKind::Rank, "1. Repair data loss (score 0.440500497)")
            .contains("1. Repair")
    );
}

#[test]
fn pinned_bar_uses_room_width_instead_of_sidebar_transcript_width() {
    use squad_tui::session::ContestView;
    use unicode_width::UnicodeWidthStr;
    let id = ContestId::new();
    let mut session = Session::default();
    session.contests.insert(
        id,
        ContestView {
            state: Some(state("debug", id, "PREFLIGHT", 1)),
            ..Default::default()
        },
    );
    session.snapshot.context.active_contest = session.contests[&id].state.clone();
    let mut pending = human(id, ContestKind::Debugging);
    pending.prompt = "Check the resolver output and report whether the name resolves to the expected address before making the next change".into();
    session.snapshot.context.pending_human = Some(pending);
    let mut composed = Composed::default();
    for width in [80, 120] {
        composed.set_outcome_width(width);
        composed.prepare(&session, 59, &Palette::new(ColorTier::TrueColor));
        assert!(composed.outcome_bar[0].width() <= usize::from(width));
        assert!(composed.outcome_bar[0].width() > usize::from(width) - 20);
        assert!(composed.outcome_bar[1].contains("F1 help"));
    }
}

#[tokio::test]
async fn queued_human_command_dismissal_does_not_hide_terminal_transition() {
    use squad_tui::{app::App, fx::TerminalCaps};
    for mode in ["debug", "readback", "bass_ackwards_prd", "forecast"] {
        let room = FakeRoom::new();
        let id = ContestId::new();
        room.commit(Actor::System, payload(state(mode, id, "PREFLIGHT", 1)));
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (120, 36).into()).unwrap());
        app.session.restore(room.state().await);
        app.composed.prepare(&app.session, 99, &app.theme.palette);
        app.queue(Request::Stop {
            request_id: EventId::new(),
            target: None,
        });
        room.commit(Actor::System, payload(state(mode, id, "COMPLETE", 2)));
        app.session.restore(room.state().await);
        app.composed.prepare(&app.session, 99, &app.theme.palette);
        assert!(app.composed.outcome_bar[0].contains("Complete"), "{mode}");
    }
}

#[tokio::test]
async fn running_contests_never_recommend_rerunning_after_a_member_failure() {
    use squad_tui::{
        app::App,
        fx::TerminalCaps,
        help::{self, DeadEnd},
    };
    for (mode, status) in [
        ("tournament", "PREFLIGHT"),
        ("tournament", "WAITING_FOR_ENTRANTS"),
        ("tournament", "ANSWERING"),
        ("tournament", "JUDGING"),
        ("tournament", "ELIMINATING"),
        ("debate", "ROUND_RUNNING"),
        ("rank", "RUNNING"),
    ] {
        let mut a = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        a.session.snapshot.context.active_contest = Some(if mode == "rank" {
            ContestState::Generic(GenericContestState {
                contest_id: ContestId::new(),
                kind: ContestKind::Rank,
                state_version: 1,
                status: "RUNNING".parse().unwrap(),
                step_id: None,
                artifact_event_ids: vec![],
                terminal_reason: None,
            })
        } else {
            state(mode, ContestId::new(), status, 1)
        });
        if let Some(ContestState::Tournament(s)) =
            a.session.snapshot.context.active_contest.as_ref()
        {
            a.session.tournaments.insert(
                s.contest_id,
                squad_tui::widgets::tournament::TournamentView {
                    rounds: vec![squad_tui::widgets::tournament::Round {
                        number: s.round,
                        entries: vec![squad_tui::widgets::tournament::Entry {
                            nick: "openai".into(),
                            status: "forfeit".into(),
                            text: "produced no output for 90 seconds".into(),
                        }],
                        ..Default::default()
                    }],
                    ..Default::default()
                },
            );
            assert_eq!(
                help::recovery_message(&a, DeadEnd::ContestFailure),
                "openai is out of this round; the tournament continues."
            );
        }
        for dead_end in [
            DeadEnd::ContestFailure,
            DeadEnd::Failed,
            DeadEnd::InvalidOutput,
            DeadEnd::Stopped,
            DeadEnd::Provider,
            DeadEnd::RateLimit,
        ] {
            let hint = help::recovery_message(&a, dead_end);
            assert!(
                !hint.to_lowercase().contains("rerun"),
                "{mode}/{status}: {hint}"
            );
            assert!(hint.contains("continues"), "{mode}/{status}: {hint}");
        }
    }
}

#[tokio::test]
async fn footer_uses_the_running_attempts_published_limits_and_retry_status() {
    use squad_agents::openrouter::DeadlineClass;
    use squad_tui::{app::App, fx::TerminalCaps};
    for class in [
        DeadlineClass::Ordinary,
        DeadlineClass::TournamentEntry {
            visible_tokens: 8192,
        },
    ] {
        let room = FakeRoom::default();
        let work = WorkId::new();
        room.commit(
            Actor::System,
            EnvelopePayload::WorkState(WorkStateEvent {
                work_id: work,
                trigger_event_id: EventId::new(),
                target: Target::Member("openai".parse().unwrap()),
                context_id: ContextId("main".into()),
                attempt: 1,
                status: WorkStatus::Running,
                error: None,
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        );
        let limits = class.footer(true);
        room.commit(
            Actor::System,
            EnvelopePayload::SystemNotice(SystemNotice {
                code: "PROVIDER_LIMITS".parse().unwrap(),
                text: limits.clone().parse().unwrap(),
                work_id: Some(work),
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        );
        let mut a = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        a.session.restore(room.state().await);
        let hint = a.session.provider_wait_hint(chrono_now()).unwrap();
        assert!(
            hint.contains("this attempt")
                && hint.contains(
                    limits
                        .lines()
                        .next()
                        .unwrap()
                        .strip_prefix("each model has up to ")
                        .unwrap()
                ),
            "{hint}"
        );
        assert!(!hint.contains("silence") && !hint.contains('≤'));
        assert!(a.session.provider_limit_details().contains(&limits));
        let help = squad_tui::widgets::help::HelpState::from_app(
            &a,
            squad_tui::help::HelpContext::Composer,
        );
        let notice = help.notice.unwrap();
        assert!(notice.contains("Provider calls have time and silence limits."));
        assert!(notice.contains("F7 opens per-member call details; Esc closes help."));
        assert!(!notice.contains(limits.lines().nth(1).unwrap()));
        assert!(
            a.session
                .contest_call_details()
                .contains(limits.lines().nth(1).unwrap())
        );
        assert_eq!(hint.lines().count(), 1);
        assert!(hint.chars().count() <= 80, "{hint}");
        assert!(!hint.contains("contest calls"));
        assert!(hint.contains("this attempt 0:00") && hint.contains("/stop cancels"));
        a.composed.toggle_verdict();
        let detail_id = "ffffffff-ffff-7fff-bfff-ffffffffffff".parse().unwrap();
        for _ in 0..2 {
            a.composed.prepare(
                &a.session,
                80,
                &squad_tui::fx::Palette::new(squad_tui::fx::ColorTier::NoColor),
            );
            assert!(
                a.composed
                    .transcript
                    .message(detail_id)
                    .unwrap()
                    .source
                    .contains("first visible output within")
            );
        }
        a.composed.toggle_verdict();
        a.composed.prepare(
            &a.session,
            80,
            &squad_tui::fx::Palette::new(squad_tui::fx::ColorTier::NoColor),
        );
        assert!(a.composed.transcript.message(detail_id).is_none());
        let retry = "openai produced no output for 90 seconds; trying once more.";
        room.commit(
            Actor::System,
            EnvelopePayload::SystemNotice(SystemNotice {
                code: "PROVIDER_RETRY".parse().unwrap(),
                text: retry.parse().unwrap(),
                work_id: Some(work),
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        );
        a.session.restore(room.state().await);
        let hint = a.session.provider_wait_hint(chrono_now()).unwrap();
        assert!(hint.contains("Retrying openai") && hint.contains("/stop cancels"));
        assert!(hint.chars().count() <= 80);
        assert!(!hint.contains(retry));
    }
}

fn chrono_now() -> DateTime {
    std::time::SystemTime::now().into()
}

#[tokio::test]
async fn dead_end_every_contest_terminal_outcome_opens_now_what() {
    use squad_tui::{app::App, fx::TerminalCaps};
    for mode in MODES {
        for status in ["COMPLETE", "STOPPED", "FAILED", "CANCELLED"] {
            let room = FakeRoom::new();
            let id = ContestId::new();
            room.commit(Actor::System, payload(state(mode, id, status, 1)));
            let mut app =
                App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
            app.session.restore(room.state().await);
            let _ = app.prepare_now_what();
            let menu = app
                .now_what
                .menu
                .as_ref()
                .unwrap_or_else(|| panic!("{mode}/{status} lacks menu"));
            let expected = if matches!(
                app.now_what.result.as_ref().unwrap().status,
                squad_tui::session::LifecycleStatus::Complete
                    | squad_tui::session::LifecycleStatus::CompleteWithOpenItems
                    | squad_tui::session::LifecycleStatus::Unjudged
            ) {
                match mode {
                    "blow_it_up" => squad_tui::now_what::Action::Nancy,
                    "negative_nancy" => squad_tui::now_what::Action::Prd,
                    "bass_ackwards_prd" => {
                        if app.now_what.result.as_ref().unwrap().saved.is_some() {
                            squad_tui::now_what::Action::Read
                        } else {
                            squad_tui::now_what::Action::Leave
                        }
                    }
                    _ => squad_tui::now_what::Action::BlowUp,
                }
            } else {
                squad_tui::now_what::Action::Rematch
            };
            // This fixture deliberately has no admitted question, artifacts, or
            // saved plan. The usual next step must explain its missing input;
            // Enter must select a path which can run without inventing material.
            let suggested = menu
                .options
                .iter()
                .position(|row| row.action == expected)
                .unwrap();
            if expected != squad_tui::now_what::Action::Leave {
                assert!(
                    menu.unavailable.contains_key(&suggested),
                    "{mode}/{status}: missing material must disable the suggested action"
                );
            }
            assert!(
                matches!(
                    menu.options[menu.selected].action,
                    squad_tui::now_what::Action::Leave | squad_tui::now_what::Action::Back
                ),
                "{mode}/{status}: no material has been admitted"
            );
            assert!(!menu.unavailable.contains_key(&menu.selected));
            assert!(menu.unavailable.values().all(|reason| !reason.is_empty()));
            assert_eq!(menu.options[menu.exit].key, 'q');
            assert!(menu.hint.contains("F1") && menu.hint.contains('$'));
        }
    }
}

#[tokio::test]
async fn dead_end_unjudged_rejected_and_expired_debates_have_the_menu() {
    use squad_tui::{app::App, fx::TerminalCaps};
    for status in ["COMPLETE_UNJUDGED", "REJECTED", "EXPIRED"] {
        let room = FakeRoom::new();
        let id = ContestId::new();
        room.commit(Actor::System, payload(state("debate", id, status, 1)));
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        app.session.restore(room.state().await);
        let _ = app.prepare_now_what();
        assert!(app.now_what.menu.is_some(), "{status}");
    }
}

#[tokio::test]
async fn terminal_tournament_ignores_stale_provider_clock() {
    let room = FakeRoom::default();
    let contest = ContestId::new();
    let work = WorkId::new();
    room.commit(
        Actor::System,
        payload(state("tournament", contest, "ANSWERING", 1)),
    );
    room.commit(
        Actor::System,
        EnvelopePayload::WorkState(WorkStateEvent {
            work_id: work,
            trigger_event_id: EventId::new(),
            target: Target::Member("openai".parse().unwrap()),
            context_id: ContextId("main".into()),
            attempt: 1,
            status: WorkStatus::Running,
            error: None,
            debate_id: None,
            case_id: None,
            contest_id: Some(contest),
        }),
    );
    let mut session = Session::default();
    session.restore(room.state().await);
    assert!(
        session
            .provider_wait_hint(chrono_now())
            .unwrap()
            .starts_with("openai: this attempt ")
    );
    // The terminal event arrives before the final work/presence update.
    room.commit(
        Actor::System,
        payload(state("tournament", contest, "COMPLETE", 2)),
    );
    session.restore(room.state().await);
    assert!(session.provider_wait_hint(chrono_now()).is_none());
}

#[tokio::test]
async fn resumed_work_clock_excludes_the_offline_gap_and_keeps_live_catchup_time() {
    let room = FakeRoom::default();
    let work = WorkId::new();
    room.commit(
        Actor::System,
        EnvelopePayload::WorkState(WorkStateEvent {
            work_id: work,
            trigger_event_id: EventId::new(),
            target: Target::Member("openai".parse().unwrap()),
            context_id: ContextId("main".into()),
            attempt: 1,
            status: WorkStatus::Running,
            error: None,
            debate_id: None,
            case_id: None,
            contest_id: None,
        }),
    );
    let mut snapshot = room.state().await;
    for event in &mut snapshot.events {
        event.base.created_at = chrono_now() - std::time::Duration::from_secs(7200);
    }
    let mut session = Session::default();
    session.restore(snapshot.clone());
    let now = chrono_now();
    assert!(
        session
            .provider_wait_hint(now)
            .unwrap()
            .starts_with("openai: this attempt 0:00")
    );
    let before = session.provider_wait_hint(now + std::time::Duration::from_secs(8));
    session.restore(snapshot);
    assert_eq!(
        session.provider_wait_hint(now + std::time::Duration::from_secs(8)),
        before
    );
}

#[test]
fn presence_only_work_retains_scoped_clock_and_execution_activity() {
    let mut session = Session::default();
    let now = chrono_now();
    session.snapshot.participants.push(Presence {
        nick: "openai".parse().unwrap(),
        status: PresenceStatus::Streaming,
        work_id: Some(WorkId::new()),
        queue_depth: 0,
        error_code: None,
        observed_at: now - std::time::Duration::from_secs(8),
    });
    assert!(session.execution_in_flight());
    assert!(
        session
            .provider_wait_hint(now)
            .unwrap()
            .starts_with("openai: this attempt 0:08")
    );
    session.snapshot.participants[0].status = PresenceStatus::Idle;
    assert!(!session.execution_in_flight());
    assert!(session.provider_wait_hint(now).is_none());
}

#[test]
fn empty_enter_waits_without_validating_or_submitting_during_provider_work() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use squad_tui::{app::App, fx::TerminalCaps};
    let caps = TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap();
    let mut app = App::new(caps);
    app.guided.screen = None;
    app.focus_input = true;
    app.session.snapshot.context.roster = vec!["openai".parse().unwrap()];
    app.session.snapshot.participants.push(Presence {
        nick: "openai".parse().unwrap(),
        status: PresenceStatus::Streaming,
        work_id: Some(WorkId::new()),
        queue_depth: 0,
        error_code: None,
        observed_at: chrono_now(),
    });
    app.session.followup_cards.insert(
        MessageId::new(),
        FollowupDisplay {
            message: "A previous saved task".into(),
            attachment: "Retained source".into(),
            rows: vec![],
        },
    );
    app.notice = Some("Keep watching the reply".into());
    assert!(
        app.session
            .provider_wait_hint(chrono_now())
            .unwrap()
            .contains("▶ Wait")
    );
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(app.pending.is_none());
    assert!(
        app.transient.is_none(),
        "Wait must not open old saved-material details"
    );
    assert!(!app.awaiting_ack);
    assert_eq!(app.notice.as_deref(), Some("Keep watching the reply"));
    assert!(app.input.text().is_empty());
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(app.stop_confirmation.is_some() || matches!(app.pending, Some(Request::Stop { .. })));
}

#[test]
fn census_plan_pause_is_human_waiting_with_exact_replacement_guidance() {
    use squad_tui::session::{ContestView, LifecycleStatus};
    let id = ContestId::new();
    let mut session = Session::default();
    let waiting = state("census", id, "WAITING_FOR_PLAN", 1);
    session.contests.insert(
        id,
        ContestView {
            state: Some(waiting.clone()),
            ..Default::default()
        },
    );
    session.snapshot.context.active_contest = Some(waiting);
    let lifecycle = session.latest_lifecycle().unwrap();
    assert_eq!(lifecycle.status, LifecycleStatus::HumanWaiting);
    for text in [
        "/continue keeps this plan",
        "/continue \"replacement plan\"",
        "/stop",
    ] {
        assert!(lifecycle.next_actions.contains(text));
        assert!(session.contests[&id].report_header().contains(text));
    }
    assert!(
        !session.contests[&id]
            .report_header()
            .contains("Report in progress")
    );
    session.contests.get_mut(&id).unwrap().state = Some(state("census", id, "COMPLETE", 2));
    assert_eq!(
        session.latest_lifecycle().unwrap().status,
        LifecycleStatus::Complete
    );
}

#[test]
fn retained_failure_cards_name_controls_without_claiming_menu_focus() {
    use ratatui::{
        buffer::Buffer,
        layout::Rect,
        widgets::{Paragraph, Widget, Wrap},
    };
    for (width, height) in [(80, 24), (160, 50)] {
        for status in ["FAILED", "STOPPED", "CANCELLED"] {
            let state = state("debate", ContestId::new(), status, 1);
            let lines = squad_tui::widgets::contest_status::terminal_lines(&state).unwrap();
            let area = Rect::new(0, 0, width, height);
            let mut buffer = Buffer::empty(area);
            Paragraph::new(lines.join("\n"))
                .wrap(Wrap { trim: false })
                .render(area, &mut buffer);
            let screen = buffer
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>();
            assert!(!screen.contains("m: change models"), "{screen}");
            assert!(!screen.contains("Enter for Retry"), "{screen}");
            assert!(screen.contains("/models"), "{screen}");
            assert!(screen.contains("Ctrl+C"), "{screen}");
        }
    }
}
