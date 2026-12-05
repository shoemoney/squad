mod support;
use serde_json::json;
use squad_cli::room_api::Progress;
use squad_protocol::*;
use support::*;

#[tokio::test]
async fn partial_failure_preserves_successes_and_exact_event_schema() {
    let room = FakeRoom::default();
    room.progress.set(Progress::Failed);
    room.emitted.borrow_mut().extend([
        reply(2, "A useful answer."),
        event(
            3,
            "error",
            json!({"code":"PROVIDER_TIMEOUT","text":"Timed out","retryable":false}),
        ),
    ]);
    let (code, output, errors) = send(&room, &args("@all hello", true, false), None).await;
    assert_eq!(code, 1);
    assert_eq!(room.shutdowns.get(), 1);
    assert!(errors.is_empty());
    let records: Vec<serde_json::Value> = output
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(records.len(), 3);
    assert_eq!(records[0]["type"], "ack");
    assert_eq!(
        records[1]["event"],
        serde_json::to_value(reply(2, "A useful answer.")).unwrap()
    );
    assert_eq!(records[2]["event"]["kind"], "error");
    insta::assert_snapshot!(normalize(&output));
}

#[tokio::test]
async fn typed_results_preserve_partial_exit_and_forfeits_remain_provider_failures() {
    for json_output in [false, true] {
        for kind in ["tournament.entry", "debate.turn", "case.ruling"] {
            for completed in [false, true] {
                if kind == "case.ruling" && !completed {
                    continue; // Rulings only represent completed generations.
                }
                let room = FakeRoom::default();
                room.progress.set(Progress::Failed);
                let mut payload =
                    json!({"messageId":ID,"workId":ID,"triggerEventId":ID,"attempt":1});
                if kind == "case.ruling" {
                    payload["caseId"] = json!(ID);
                    payload["judgeInvocationId"] = json!(ID);
                    payload["inReplyToEventId"] = json!(ID);
                    payload["content"] = json!("Retained typed result");
                    payload["model"] = json!("public/model");
                    payload["finishReason"] = json!("stop");
                    payload["usage"] = serde_json::Value::Null;
                } else {
                    payload["round"] = json!(1);
                    if kind == "tournament.entry" {
                        payload["contestId"] = json!(ID);
                        payload["replay"] = json!(0);
                        payload["entrant"] = json!("alpha");
                    } else {
                        payload["debateId"] = json!(ID);
                        payload["speaker"] = json!("alpha");
                    }
                    payload["outcome"] = if completed {
                        json!({"status":"completed","content":"Retained typed result","model":"public/model","finishReason":"stop","usage":null})
                    } else {
                        json!({"status":"forfeit","reasonCode":"timeout","text":"No result was produced"})
                    };
                }
                let retained = event(2, kind, payload.clone());
                room.emitted.borrow_mut().extend([
                    retained.clone(),
                    event(3, "error", json!({"code":"PROVIDER_TIMEOUT","text":"Later phase failed","retryable":false})),
                ]);
                let (code, output, errors) =
                    send(&room, &args("@all hello", json_output, false), None).await;
                assert_eq!(code, if completed { 1 } else { 5 }, "{kind}: {output}");
                assert_eq!(room.shutdowns.get(), 1);
                if completed {
                    assert!(output.contains("Retained typed result"), "{kind}: {output}");
                }
                if json_output {
                    let records = lines(&output);
                    if completed {
                        assert_eq!(records[1]["event"], serde_json::to_value(retained).unwrap());
                    } else {
                        assert_eq!(
                            records[1]["event"]["payload"]["outcome"]["status"],
                            "forfeit"
                        );
                        assert_eq!(
                            records[1]["event"]["payload"]["outcome"]["reasonCode"],
                            "timeout"
                        );
                        assert!(
                            records[1]["event"]["payload"]["outcome"]["text"]
                                .as_str()
                                .unwrap()
                                .contains("Recommended")
                        );
                    }
                    assert_eq!(records[2]["event"]["kind"], "error");
                    assert!(errors.is_empty());
                }
            }
        }
    }
}

#[tokio::test]
async fn human_labels_completed_replies() {
    let room = FakeRoom::default();
    room.emitted.borrow_mut().push(reply(2, "A useful answer."));
    let (code, output, errors) = send(&room, &args("@alpha hello", false, false), None).await;
    assert_eq!(code, 0);
    assert_eq!(errors, "Accepted.\n");
    insta::assert_snapshot!(output, @"
    Models: public/model · tier: unknown · Cross-check: unknown (independent
    verification unknown).
    alpha: A useful answer.
    Completed.
    ");
}

#[tokio::test]
async fn every_non_debate_preflight_precedes_ack_without_altering_shared_payload() {
    for kind in [
        ContestKind::Tournament,
        ContestKind::Grill,
        ContestKind::Census,
        ContestKind::Crosscheck,
        ContestKind::Survey,
        ContestKind::Probe,
    ] {
        let room = FakeRoom::default();
        let preflight = preflight(kind);
        room.results
            .borrow_mut()
            .push_back(RequestResult::PendingConfirmation {
                request_id: ID.parse().unwrap(),
                preflight: preflight.clone(),
                cursor: Cursor::new(1).unwrap(),
            });
        let mut options = args("@all hello", true, false);
        options.yes = true;
        let (code, output, _) = send(&room, &options, None).await;
        assert_eq!(code, 0);
        let records: Vec<serde_json::Value> = output
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(
            records[0]["type"],
            format!(
                "{}.preflight",
                serde_json::to_value(kind).unwrap().as_str().unwrap()
            )
        );
        assert_eq!(records[1]["type"], "ack");
        assert_eq!(records[0]["estimate"]["modelCalls"], 12);
        assert_eq!(records[0]["settings"]["passes"], 3);
        assert!(matches!(
            room.requests.borrow()[1],
            Request::ContestConfirm { .. }
        ));
        assert!(
            !room
                .requests
                .borrow()
                .iter()
                .any(|request| matches!(request, Request::CrosscheckAccept { .. }))
        );
    }
}

#[tokio::test]
async fn noninteractive_preflight_never_confirms_or_admits() {
    let room = FakeRoom::default();
    room.results
        .borrow_mut()
        .push_back(RequestResult::PendingConfirmation {
            request_id: ID.parse().unwrap(),
            preflight: preflight(ContestKind::Census),
            cursor: Cursor::new(1).unwrap(),
        });
    let (code, output, errors) = send(&room, &args("@all hello", true, false), None).await;
    assert_eq!(code, 8);
    assert!(errors.is_empty());
    // The refused plan is cancelled so the --yes re-run is not rejected as busy.
    assert_eq!(room.requests.borrow().len(), 2);
    assert!(matches!(
        room.requests.borrow()[1],
        Request::ContestCancel { .. }
    ));
    assert_eq!(room.shutdowns.get(), 1);
    assert!(output.contains("Confirmation required"));
    assert!(!output.contains("\"type\":\"ack\""));
    insta::assert_snapshot!(normalize(&output));
}

#[tokio::test]
async fn cancel_has_no_fabricated_receipt_or_cursor() {
    let room = FakeRoom::default();
    room.results
        .borrow_mut()
        .push_back(RequestResult::PendingConfirmation {
            request_id: ID.parse().unwrap(),
            preflight: preflight(ContestKind::Crosscheck),
            cursor: Cursor::new(1).unwrap(),
        });
    let (code, output, _) = send(&room, &args("@all hello", true, false), Some(false)).await;
    assert_eq!(code, 8);
    let last: serde_json::Value = serde_json::from_str(output.lines().last().unwrap()).unwrap();
    assert_eq!(last["type"], "error");
    assert_eq!(last["error"]["code"], "COST_EXCEEDED_APPROVAL");
    assert!(last.get("cursor").is_none());
    assert!(matches!(
        room.requests.borrow()[1],
        Request::ContestCancel { .. }
    ));
}

#[tokio::test]
async fn replay_paginates_and_ignores_unrelated_events() {
    let room = FakeRoom::default();
    for seq in 2..=1005 {
        room.emitted.borrow_mut().push(reply(seq, "answer"));
    }
    let mut unrelated = reply(1006, "unrelated");
    unrelated.base.correlation_id = EventId::new();
    room.emitted.borrow_mut().push(unrelated);
    let (code, output, _) = send(&room, &args("@all hello", true, false), None).await;
    assert_eq!(code, 0);
    assert_eq!(output.lines().count(), 1005);
    assert!(!output.contains("unrelated"));
    let cursors: Vec<i64> = output
        .lines()
        .skip(1)
        .map(|line| {
            serde_json::from_str::<serde_json::Value>(line).unwrap()["cursor"]
                .as_str()
                .unwrap()
                .parse()
                .unwrap()
        })
        .collect();
    assert!(cursors.windows(2).all(|pair| pair[0] < pair[1]));
}

#[tokio::test]
async fn automatic_preflight_is_printed_before_durable_acknowledgement() {
    let room = FakeRoom::default();
    let PendingPreflight::Contest(preflight) = preflight(ContestKind::Probe) else {
        unreachable!()
    };
    room.emitted.borrow_mut().push(event(
        2,
        "contest.preflight",
        serde_json::to_value(preflight).unwrap(),
    ));
    let (code, output, _) = send(&room, &args("@all hello", true, true), None).await;
    assert_eq!(code, 0);
    let records: Vec<serde_json::Value> = output
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(records[0]["type"], "probe.preflight");
    assert_eq!(records[1]["type"], "ack");
}

#[tokio::test]
async fn interruption_returns_130_after_cleanup() {
    let room = FakeRoom::default();
    room.progress.set(Progress::Running);
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let code = squad_cli::send::run_until(
        &room,
        &args("@all hello", true, false),
        &mut squad_cli::output::Output {
            quiet: false,
            json: true,
            stdout: &mut stdout,
            stderr: &mut stderr,
        },
        || None,
        async { Ok(()) },
    )
    .await
    .unwrap();
    assert_eq!(code, 130);
    assert_eq!(room.shutdowns.get(), 1);
}

#[tokio::test]
async fn shutdown_failure_propagates_and_output_failure_still_shuts_down() {
    let room = FakeRoom::default();
    room.fail_shutdown.set(true);
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let result = squad_cli::send::run(
        &room,
        &args("@all hello", true, true),
        &mut squad_cli::output::Output {
            quiet: false,
            json: true,
            stdout: &mut stdout,
            stderr: &mut stderr,
        },
        || None,
    )
    .await;
    assert_eq!(result.unwrap_err().message, "Shutdown failed.");
    assert_eq!(room.shutdowns.get(), 1);
    let room = FakeRoom::default();
    let mut stdout = std::io::Cursor::new([0u8; 0]);
    let result = squad_cli::send::run(
        &room,
        &args("@all hello", true, true),
        &mut squad_cli::output::Output {
            quiet: false,
            json: true,
            stdout: &mut stdout,
            stderr: &mut stderr,
        },
        || None,
    )
    .await;
    assert!(result.is_err());
    assert_eq!(room.shutdowns.get(), 1);
}

#[tokio::test]
async fn sequence_quotes_resolve_only_to_stored_identities() {
    let mut room = FakeRoom::default();
    room.context
        .records
        .push(squad_protocol::parser::RecordSummary {
            event_id: ID.parse().unwrap(),
            message_id: Some(ID.parse().unwrap()),
            seq: Cursor::new(7).unwrap(),
            kind: Text::new("message.final").unwrap(),
            author: Actor::Member("alpha".parse().unwrap()),
            recipients: vec![Recipient::Me],
            content: "Existing answer".into(),
            in_reply_to_message_id: Some(ID.parse().unwrap()),
            contest_id: None,
            case_id: None,
            plan_event_id: None,
            grid_event_id: None,
            cell_ids: vec![],
            state_version: None,
            superseded: false,
            eligible: true,
        });
    let mut options = args("@beta consider this", true, true);
    options.quote = vec![7];
    assert_eq!(send(&room, &options, None).await.0, 0);
    let requests = room.requests.borrow();
    let Request::UserMessage { input, .. } = &requests[0] else {
        panic!("expected human message")
    };
    assert_eq!(input.quote, Some(vec![ID.parse().unwrap()]));
    assert_eq!(input.text.as_str(), "@beta consider this");
}

#[tokio::test]
async fn accounting_updates_coalesce_by_attempt_and_preserve_latest_cost() {
    for verbose in [false, true] {
        let room = FakeRoom::default();
        for seq in 2..=101 {
            room.emitted.borrow_mut().push(event(
                seq,
                "usage.record",
                json!({
                    "workId": ID, "attempt": 1, "target": "alpha", "contextId": "member:alpha",
                    "model": "p/model", "startedAt": "2026-11-24T00:00:00Z",
                    "endedAt": "2026-11-24T00:00:01Z", "outcome": "completed",
                    "usage": {"inputTokens": 10, "outputTokens": 5, "costUsd": seq as f64 / 1000.0},
                    "responseModel": "p/model", "day": "2026-11-24"
                }),
            ));
        }
        let mut options = args("@alpha hello", true, false);
        options.verbose = verbose;
        let (code, output, _) = send(&room, &options, None).await;
        assert_eq!(code, 0);
        let records: Vec<serde_json::Value> = output
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(
            records
                .iter()
                .filter(|v| v["event"]["kind"] == "usage.record")
                .count(),
            if verbose { 100 } else { 1 }
        );
        assert_eq!(records.last().unwrap()["knownCostUsd"], 0.101);
        assert_eq!(records.last().unwrap()["calls"], 1);
    }
}

// ---- M3.P3.L2.T6 / T8 / T9 / T10 / T11 / T12 ----

fn lines(output: &str) -> Vec<serde_json::Value> {
    output
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[tokio::test]
async fn late_and_unscored_round_scores_retain_tallies_in_human_diagnostics_and_json() {
    for (json, verbose) in [(false, false), (false, true), (true, false)] {
        let room = FakeRoom::default();
        room.emitted.borrow_mut().extend([
            event(
                2,
                "debate.state",
                serde_json::json!({"debateId":ID,"state":"ROUND_RUNNING","debaters":["alpha","beta"],"round":3,"totalRounds":3,"judgeModel":"j/m","judgeRequested":true,"stateVersion":2,"terminalReason":null,"caseId":ID,"caseIds":[ID]}),
            ),
            event(
                3,
                "debate.round_score",
                serde_json::json!({"debateId":ID,"caseId":ID,"round":1,"scores":{"alpha":{"score":9,"reason":"Clear"},"beta":{"score":7,"reason":"Slow"}},"tally":{"alpha":1,"beta":0}}),
            ),
            event(
                4,
                "debate.round_score",
                serde_json::json!({"debateId":ID,"caseId":ID,"round":2,"scores":null,"tally":{"alpha":1,"beta":0},"reason":"unscored"}),
            ),
        ]);
        let mut options = args("@all hello", json, false);
        options.verbose = verbose;
        let (code, output, _) = send(&room, &options, None).await;
        assert_eq!(code, 0);
        if json {
            let records = lines(&output);
            let scores: Vec<_> = records
                .iter()
                .filter(|r| r["event"]["kind"] == "debate.round_score")
                .collect();
            assert_eq!(scores.len(), 2);
            // Shared schema: the committed payload is carried intact, tallies and null scores included.
            assert_eq!(scores[0]["event"]["payload"]["tally"]["alpha"], 1);
            assert!(scores[1]["event"]["payload"]["scores"].is_null());
            assert_eq!(scores[1]["event"]["payload"]["reason"], "unscored");
        } else {
            assert!(output.contains("Round 1 score (late):"), "{output}");
            assert!(output.contains("Round 2 unscored (late):"), "{output}");
            {
                assert!(output.contains("Tally: alpha: 1, beta: 0"));
                assert!(output.contains("alpha: 9"));
                assert!(output.contains("Clear"));
                assert!(!output.contains(ID));
                assert!(!output.contains("debateId"));
            }
        }
    }
}

#[tokio::test]
async fn tournament_grill_committed_diagnostics_and_json_keep_full_payloads() {
    let fixtures = [
        (
            "tournament.state",
            serde_json::json!({"contestId":ID,"state":"ANSWERING","stateVersion":1,"round":1,"replay":0,"survivors":["alpha","beta"],"eliminated":[],"terminalReason":null}),
        ),
        (
            "contest.collecting",
            serde_json::json!({"contestId":ID,"kind":"grill","questionMessageId":ID,"question":"Plan the launch?","addressed":["alpha","beta"]}),
        ),
        (
            "contest.pick_requested",
            serde_json::json!({"contestId":ID,"kind":"grill","questionMessageId":ID,"eligible":["alpha","beta"],"requiredPicks":1,"banner":"Pick the leader"}),
        ),
        (
            "contest.picked",
            serde_json::json!({"contestId":ID,"kind":"grill","nicks":["alpha"],"sourceMessageIds":[ID]}),
        ),
    ];
    for json in [false, true] {
        let room = FakeRoom::default();
        for (index, (kind, payload)) in fixtures.iter().enumerate() {
            room.emitted
                .borrow_mut()
                .push(event(index as u32 + 2, kind, payload.clone()));
        }
        let mut options = args("@all $grill hello", json, false);
        options.verbose = true; // Explicit diagnostic output retains committed payloads.
        let (code, output, progress) = send(&room, &options, None).await;
        assert_eq!(code, 0);
        if json {
            let records = lines(&output);
            assert_eq!(records.len(), 5, "ack plus four committed events");
            for (record, (kind, payload)) in records[1..].iter().zip(&fixtures) {
                assert_eq!(record["type"], "event");
                assert_eq!(record["event"]["kind"], *kind);
                assert_eq!(record["event"]["payload"], *payload);
            }
        } else {
            for needle in ["answering", "plan the launch?"] {
                assert!(
                    progress.contains(needle),
                    "{needle} missing from stderr: {progress}"
                );
                assert!(
                    !output.contains(needle),
                    "progress leaked to stdout: {output}"
                );
            }
            assert!(!output.contains(ID));
            assert!(!output.contains("{\""));
            for needle in ["Pick the leader", "Selected: alpha"] {
                assert!(output.contains(needle), "{needle} missing: {output}");
            }
        }
    }
}

#[tokio::test]
async fn human_preflights_show_kind_specific_calls_costs_remaining_and_warnings() {
    for kind in [
        ContestKind::Tournament,
        ContestKind::Grill,
        ContestKind::Census,
        ContestKind::Crosscheck,
        ContestKind::Survey,
        ContestKind::Probe,
    ] {
        let room = FakeRoom::default();
        room.results
            .borrow_mut()
            .push_back(RequestResult::PendingConfirmation {
                request_id: ID.parse().unwrap(),
                preflight: preflight(kind),
                cursor: Cursor::new(1).unwrap(),
            });
        let (code, output, _) = send(&room, &args("@all hello", false, false), Some(true)).await;
        assert_eq!(code, 0);
        let name = serde_json::to_value(kind).unwrap();
        let first = output.lines().next().unwrap();
        assert_eq!(
            first,
            format!(
                "{} preflight: 12 model calls; estimate $2.50; reserved $2.50; remaining $10.00",
                name.as_str().unwrap()
            )
        );
        assert!(output.contains("Participants: alpha, beta"));
        assert!(output.contains("Warning: beta sits out the final step"));
        assert!(output.contains("reused inputs: 1 saved inputs"));
        assert!(!output.contains(ID));
        assert!(!output.contains("{\""));
    }
}

#[tokio::test]
async fn preserved_admission_errors_and_daily_cap_text_reach_the_caller_unchanged() {
    let room = FakeRoom::default();
    room.results
        .borrow_mut()
        .push_back(RequestResult::Rejected {
            request_id: ID.parse().unwrap(),
            error: ErrorPayload {
                code: ErrorCode::CONTEST_BUSY,
                text: Text::new("A contest is already running").unwrap(),
                retryable: false,
                related_event_id: None,
                work_id: None,
                debate_id: None,
                case_id: None,
                earliest_cursor: None,
                retry_action: None,
                contest_id: None,
                provider_status: None,
                recovery: None,
                provider_message: None,
            },
        });
    let (code, output, _) = send(&room, &args("@all $survey q", true, false), None).await;
    assert_eq!(code, 1);
    let record = &lines(&output)[0];
    assert_eq!(record["error"]["code"], "CONTEST_BUSY");
    assert!(
        record["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Recommended")
    );
    assert!(
        record["error"]["message"]
            .as_str()
            .unwrap()
            .contains("already")
    );
}

#[tokio::test]
async fn four_mode_steps_reports_and_skipped_members_keep_unchanged_shared_payloads() {
    let report = serde_json::json!({"contestId":ID,"stepId":ID,"artifactEventIds":[ID],"skippedWorkIds":[ID],"data":{"skippedMembers":["beta"],"unexpectedResult":"Return to the root","bands":["settled","leans","split","unknown","unasked"],"estimate":{"low":2,"high":4,"caveat":"Estimates are approximate"}}});
    let step = serde_json::json!({"contestId":ID,"stepId":ID,"ordinal":1,"scriptVersion":"census-v1","moveName":"fanout","inputs":[ID],"assignments":[{"target":"alpha","contextId":"member:alpha","payloadRefs":[ID]}]});
    for json in [true, false] {
        let mut room = FakeRoom::default();
        room.context.roster = ["alpha", "beta", "gamma", "delta"]
            .map(|n| n.parse().unwrap())
            .into();
        room.emitted.borrow_mut().extend([
            event(2, "contest.step", step.clone()),
            event(3, "contest.report", report.clone()),
        ]);
        let mut options = args("@all $census hello", json, false);
        options.verbose = true; // Explicit diagnostic output retains committed payloads.
        let (code, output, _) = send(&room, &options, None).await;
        assert_eq!(code, 0);
        if json {
            let records = lines(&output);
            assert_eq!(records[1]["event"]["payload"], step);
            assert_eq!(records[2]["event"]["payload"], report);
        } else {
            assert!(!output.contains("[contest.step]") && !output.contains("census-v1"));
            assert!(!output.contains(ID));
            assert!(!output.contains("{\""));
            assert!(
                output.contains("Unavailable members:")
                    && output.contains("Estimates are approximate")
            );
        }
    }
}

#[tokio::test]
async fn yes_confirms_each_mode_but_never_accepts_crosscheck_risks_and_cancel_is_kind_specific() {
    for kind in [
        ContestKind::Crosscheck,
        ContestKind::Census,
        ContestKind::Survey,
        ContestKind::Probe,
    ] {
        let mut room = FakeRoom::default();
        room.context.roster = ["alpha", "beta", "gamma", "delta"]
            .map(|name| name.parse().unwrap())
            .into();
        room.results
            .borrow_mut()
            .push_back(RequestResult::PendingConfirmation {
                request_id: ID.parse().unwrap(),
                preflight: preflight(kind),
                cursor: Cursor::new(1).unwrap(),
            });
        let message = match kind {
            ContestKind::Crosscheck => "@all $crosscheck Plan a release\n--\nKeep existing data",
            ContestKind::Census => "@all $census Plan a release",
            ContestKind::Survey => "@all $survey Plan a release",
            ContestKind::Probe => "@all $probe Plan a release",
            _ => unreachable!("test covers four mode inputs"),
        };
        let mut options = args(message, true, false);
        options.yes = true;
        let (code, _, _) = send(&room, &options, None).await;
        assert_eq!(code, 0, "{kind:?}");
        let requests = room.requests.borrow();
        assert!(matches!(
            &requests[0],
            Request::UserMessage {
                preconfirmed: true,
                ..
            }
        ));
        assert!(
            matches!(requests[1], Request::ContestConfirm { .. }),
            "{kind:?}"
        );
        assert!(
            !requests.iter().any(|r| matches!(
                r,
                Request::CrosscheckAccept { .. } | Request::CensusContinue { .. }
            )),
            "--yes never accepts risk or continues a census plan"
        );
    }
    // A declined contest preflight cancels with ContestCancel; a debate preflight with DebateCancel.
    let room = FakeRoom::default();
    room.results
        .borrow_mut()
        .push_back(RequestResult::PendingConfirmation {
            request_id: ID.parse().unwrap(),
            preflight: PendingPreflight::Debate(DebatePreflight {
                judge_only: false,
                debate_id: ID.parse().unwrap(),
                plan_id: ID.parse().unwrap(),
                expires_at: "2026-11-24T00:10:00Z".parse().unwrap(),
                estimate: DebateEstimate {
                    estimated_usd: 1.,
                    reserved_usd: 1.,
                    remaining_usd: 10.,
                    model_calls: 6,
                },
                judge_model: Some("j/m".into()),
                warning: None,
                confirmation_required: true,
                debaters: ["alpha".parse().unwrap(), "beta".parse().unwrap()],
                rounds: 2,
                judge_requested: true,
                opening_round_required: true,
            }),
            cursor: Cursor::new(1).unwrap(),
        });
    let (code, output, _) = send(
        &room,
        &args("@alpha @beta $debate hi", true, false),
        Some(false),
    )
    .await;
    assert_eq!(code, 8);
    assert!(matches!(
        room.requests.borrow()[1],
        Request::DebateCancel { .. }
    ));
    assert_eq!(lines(&output).last().unwrap()["type"], "error");
}

#[tokio::test]
async fn no_wait_for_each_mode_commits_only_and_stops_after_the_acknowledgement() {
    for message in [
        "@all $census hello",
        "@all $crosscheck hello\n--\nplan",
        "@all $survey hello",
        "@all $probe hello",
    ] {
        let mut room = FakeRoom::default();
        room.context.roster = ["alpha", "beta", "gamma", "delta"]
            .map(|n| n.parse().unwrap())
            .into();
        room.progress.set(Progress::Running);
        let (code, output, _) = send(&room, &args(message, true, true), None).await;
        assert_eq!(code, 0, "{message}: {output}");
        assert_eq!(room.commit_only.borrow().len(), 1);
        assert_eq!(
            room.requests.borrow().len(),
            1,
            "one request, no follow-up waiting"
        );
        assert_eq!(lines(&output).len(), 1);
        assert_eq!(lines(&output)[0]["type"], "ack");
    }
}

#[tokio::test]
async fn send_exits_promptly_after_terminal_over_a_large_usage_log() {
    let room = FakeRoom::default();
    for seq in 2..=3000 {
        room.emitted.borrow_mut().push(event(
            seq,
            "usage.record",
            json!({
                "workId": ID, "attempt": 1, "target": "alpha", "contextId": "member:alpha",
                "model": "p/model", "startedAt": "2026-11-24T00:00:00Z",
                "endedAt": "2026-11-24T00:00:01Z", "outcome": "completed",
                "usage": {"inputTokens": 10, "outputTokens": 5, "costUsd": 0.001},
                "responseModel": "p/model", "day": "2026-11-24"
            }),
        ));
    }
    room.progress.set(Progress::Running);
    let options = args("@alpha hello", true, false);
    let finish = async {
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        room.progress.set(Progress::Succeeded);
        let _ = room.feed.send(FeedItem::Committed(reply(3001, "done")));
    };
    let started = std::time::Instant::now();
    let ((code, _, _), ()) = tokio::join!(send(&room, &options, None), finish);
    assert_eq!(code, 0);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(2),
        "send took {:?} after the terminal commit",
        started.elapsed()
    );
}

#[tokio::test]
async fn headless_context_refusal_keeps_structured_choices_and_never_prompts() {
    let room = FakeRoom::default();
    let error = squad_core::router::error(
        ErrorCode::CONTEXT_TOO_LARGE,
        "mistralai/mistral-nemo: context 131072; peer ballot requires 158000; over by 26928",
    );
    room.results
        .borrow_mut()
        .push_back(RequestResult::Rejected {
            request_id: ID.parse().unwrap(),
            error,
        });
    let (code, output, _) = send(&room, &args("@all $survey q", true, false), None).await;
    assert_eq!(code, 1);
    let record = &lines(&output)[0];
    assert!(
        record["error"]["message"]
            .as_str()
            .is_some_and(|m| !m.is_empty()),
        "{output}"
    );
    assert!(
        !record["error"]["message"]
            .as_str()
            .unwrap()
            .contains("131072"),
        "private context size leaked: {output}"
    );
    assert_eq!(record["error"]["recovery"]["options"][0]["selected"], false);
    assert_eq!(
        record["error"]["recovery"]["options"][1]["action"],
        "cancel"
    );
    assert_eq!(record["error"]["recovery"]["options"][1]["selected"], true);
}

#[tokio::test]
async fn headless_parser_member_count_refusal_has_selected_edit_and_cancel_options() {
    let room = FakeRoom::default();
    let (code, output, _) = send(&room, &args("@alpha $tournament q", true, false), None).await;
    assert_eq!(code, 1);
    let record = &lines(&output)[0];
    assert_eq!(record["error"]["code"], "TOURNAMENT_ENTRANTS_REQUIRED");
    assert!(
        record["error"]["message"]
            .as_str()
            .is_some_and(|m| !m.is_empty()),
        "{output}"
    );
    assert_eq!(record["error"]["recovery"]["options"][0]["selected"], true);
    assert_eq!(
        record["error"]["recovery"]["options"][1]["action"],
        "cancel"
    );
    assert_eq!(record["error"]["recovery"]["options"][1]["selected"], false);
}

#[tokio::test]
async fn human_usage_and_verbose_hide_records_while_json_retains_them() {
    for (json_output, verbose) in [(false, false), (false, true), (true, false)] {
        let room = FakeRoom::default();
        room.emitted.borrow_mut().extend([
            reply(2, "A retained answer."),
            event(3, "usage.record", json!({
                "workId": ID, "attempt": 1, "target": "alpha", "contextId": "member:alpha",
                "model": "p/model", "startedAt": "2026-11-24T00:00:00Z",
                "endedAt": "2026-11-24T00:00:01Z", "outcome": "completed",
                "usage": {"inputTokens": 10, "outputTokens": 5, "costUsd": 0.001},
                "providerRequestId": "provider-private-id", "responseModel": "p/model", "day": "2026-11-24"
            })),
            event(4, "usage.record", json!({
                "workId": ID, "attempt": 2, "target": "alpha", "contextId": "member:alpha",
                "model": "p/model", "startedAt": "2026-11-24T00:00:00Z",
                "endedAt": "2026-11-24T00:00:01Z", "outcome": "completed",
                "usage": null, "day": "2026-11-24"
            })),
        ]);
        let mut options = args("@alpha hello", json_output, false);
        options.verbose = verbose;
        let (code, stdout, stderr) = send(&room, &options, None).await;
        assert_eq!(code, 0);
        if !json_output {
            assert_eq!(stderr, "Accepted.\n");
        } else {
            assert!(stderr.is_empty());
        }
        assert!(stdout.contains("A retained answer."));
        if json_output {
            let records = lines(&stdout);
            assert_eq!(
                records[2]["event"]["payload"]["providerRequestId"],
                "provider-private-id"
            );
            assert_eq!(records[2]["event"]["payload"]["usage"]["costUsd"], 0.001);
            assert_eq!(records.last().unwrap()["knownCostUsd"], 0.001);
            assert_eq!(records.last().unwrap()["calls"], 2);
            assert_eq!(records.last().unwrap()["unknownCostCalls"], 1);
        } else {
            assert!(stdout.contains("Usage: 2 calls; known cost $0.0010; unknown-cost calls: 1"));
            assert!(stdout.contains("Completed."));
            for field in [
                ID,
                "provider-private-id",
                "p/model",
                "workId",
                "usage.record",
            ] {
                assert!(!stdout.contains(field), "{field}: {stdout}");
            }
        }
    }
}

#[tokio::test]
async fn reservation_refusal_renders_fresh_held_balance_in_both_modes() {
    for (json_output, kind) in [false, true]
        .into_iter()
        .flat_map(|json| ["none", "legacy", "exact"].map(move |kind| (json, kind)))
    {
        let room = FakeRoom {
            daily_spend: Some(json!({"spentUsd":0.18,"reservedUsd":2.0,"limitUsd":2.5})),
            daily_spend_after_result: Some(
                json!({"spentUsd":0.18,"reservedUsd":0.0,"limitUsd":2.5}),
            ),
            ..FakeRoom::default()
        };
        let pending = match kind {
            "legacy" => {
                let mut quote = preflight(ContestKind::Tournament);
                if let PendingPreflight::Contest(contest) = &mut quote {
                    contest.estimate.reserved_usd = 0.5;
                    contest.settings["worstCaseUsd"] = json!(1.25);
                }
                Some(quote)
            }
            "exact" => Some(PendingPreflight::Question(QuestionPreflight {
                run_id: ID.parse().unwrap(),
                receipt_id: "fixture-review".into(),
                quote: AdmissionQuoteView {
                    fingerprint: "fixture-quote".into(),
                    upper_bound_micros: 1_250_000,
                    price_class: AdmissionPriceClass::Paid,
                },
                work_ids: vec![],
                expires_at: chrono::Utc::now(),
                reason: QuestionReviewReason::AboveThreshold,
            })),
            _ => None,
        };
        if let Some(preflight) = pending {
            room.results
                .borrow_mut()
                .push_back(RequestResult::PendingConfirmation {
                    request_id: ID.parse().unwrap(),
                    preflight,
                    cursor: Cursor::new(1).unwrap(),
                });
        }
        room.results
            .borrow_mut()
            .push_back(RequestResult::Rejected {
                request_id: ID.parse().unwrap(),
                error: squad_core::router::error(
                    ErrorCode::DAILY_MAX_REACHED,
                    "private-raw-ledger-canary",
                ),
            });
        let mut options = args("@alpha hello", json_output, false);
        options.yes = kind != "none";
        let (code, stdout, stderr) = send(&room, &options, None).await;
        assert_eq!(code, 6);
        assert!(!format!("{stdout}{stderr}").contains("private-raw-ledger-canary"));
        let message = if json_output {
            assert!(stderr.is_empty());
            let rows = lines(&stdout);
            assert_eq!(rows.last().unwrap()["error"]["cause"], "budget");
            rows.last().unwrap()["error"]["message"]
                .as_str()
                .unwrap()
                .to_owned()
        } else {
            stderr
        };
        assert!(
            message.contains("Before submission the session showed $0.32 available"),
            "{message}"
        );
        assert!(message.contains("$2.00 held for other work"), "{message}");
        assert!(!message.contains("$2.32"), "{message}");
        assert!(!message.contains("Reviewed maximum $0.50"), "{message}");
        assert_eq!(
            message.contains("Reservation estimate $0.50"),
            kind == "legacy",
            "{message}"
        );
        assert_eq!(
            message.contains("Reviewed maximum $1.25"),
            kind == "exact",
            "{message}"
        );
    }
}

#[tokio::test]
async fn damaged_legacy_estimate_keeps_real_cause_and_balances_without_a_figure() {
    for json_output in [false, true] {
        let room = FakeRoom {
            daily_spend: Some(json!({"spentUsd":0.18,"reservedUsd":2.0,"limitUsd":2.5})),
            ..FakeRoom::default()
        };
        let mut quote = preflight(ContestKind::Tournament);
        if let PendingPreflight::Contest(contest) = &mut quote {
            contest.estimate.reserved_usd = -1.0;
        }
        room.results
            .borrow_mut()
            .push_back(RequestResult::PendingConfirmation {
                request_id: ID.parse().unwrap(),
                preflight: quote,
                cursor: Cursor::new(1).unwrap(),
            });
        room.results
            .borrow_mut()
            .push_back(RequestResult::Rejected {
                request_id: ID.parse().unwrap(),
                error: squad_core::router::error(
                    ErrorCode::DAILY_MAX_REACHED,
                    "private-raw-ledger-canary",
                ),
            });
        let mut options = args("@alpha hello", json_output, false);
        options.yes = true;
        let (code, stdout, stderr) = send(&room, &options, None).await;
        assert_eq!(code, 6);
        assert!(!format!("{stdout}{stderr}").contains("private-raw-ledger-canary"));
        let message = if json_output {
            let rows = lines(&stdout);
            assert_eq!(rows.last().unwrap()["error"]["cause"], "budget");
            rows.last().unwrap()["error"]["message"]
                .as_str()
                .unwrap()
                .to_owned()
        } else {
            stderr
        };
        assert!(
            message.contains("Before submission the session showed $0.32 available"),
            "{message}"
        );
        assert!(message.contains("$2.00 held for other work"), "{message}");
        let lower = message.to_ascii_lowercase();
        assert!(
            !lower.contains("estimate")
                && !lower.contains("maximum")
                && !message.contains("$-")
                && !message.contains("-1"),
            "{message}"
        );
    }
}

#[tokio::test]
async fn account_quota_mid_mode_keeps_completed_output_and_exits_seven_once() {
    let modes = [(false, false), (true, false), (false, true), (true, true)];
    for (json_output, quiet, reset_kind) in modes.into_iter().flat_map(|(json, quiet)| {
        ["valid", "implausible", "missing"].map(move |reset| (json, quiet, reset))
    }) {
        let room = FakeRoom::default();
        room.progress.set(Progress::Running);
        let accepted = chrono::Utc::now();
        let valid_reset = reset_kind == "valid";
        let reset = (accepted + chrono::Duration::hours(1)).timestamp_millis();
        let mut headers = json!({"X-RateLimit-Remaining":"0"});
        match reset_kind {
            "valid" => headers["X-RateLimit-Reset"] = json!(reset.to_string()),
            "implausible" => headers["X-RateLimit-Reset"] = json!("4102444800000"),
            _ => {}
        }
        let raw = json!({"error":{"code":429,"message":"Rate limit exceeded: free-models-per-day-high-balance. private-quota-canary","metadata":{"limit_source":"openrouter_free_tier_daily","headers":headers}}}).to_string();
        let mut quota = event(
            3,
            "work.state",
            json!({"workId":ID,"triggerEventId":ID,"target":"alpha","contextId":"member:alpha","attempt":1,"status":"failed","error":{"code":"RATE_LIMITED","text":"Account quota exhausted","retryable":false,"providerStatus":429,"providerMessage":raw}}),
        );
        // Legacy receipts are validated against event acceptance, not replay time.
        quota.commit.accepted_at = accepted;
        room.emitted
            .borrow_mut()
            .extend([reply(2, "Accepted matrix is retained."), quota]);
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let options = args("@all hello", json_output, false);
        let mut sink = std::io::sink();
        let code = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            squad_cli::send::run(
                &room,
                &options,
                &mut squad_cli::output::Output {
                    quiet,
                    json: json_output,
                    stdout: if quiet && !json_output {
                        &mut sink
                    } else {
                        &mut stdout
                    },
                    stderr: &mut stderr,
                },
                || None,
            ),
        )
        .await
        .expect("quota refusal must terminate the running room")
        .unwrap();
        let output = String::from_utf8(stdout).unwrap();
        let errors = String::from_utf8(stderr).unwrap();
        assert!(!format!("{output}{errors}").contains("private-quota-canary"));
        assert_eq!(code, 7);
        assert_eq!(room.shutdowns.get(), 1);
        if json_output {
            assert!(errors.is_empty(), "{errors}");
            let records = lines(&output);
            let error = records.last().unwrap();
            assert_eq!(error["type"], "error");
            assert_eq!(error["schemaVersion"], 1);
            assert_eq!(error["error"]["code"], "RATE_LIMITED");
            assert_eq!(error["error"]["retryable"], false);
            assert_eq!(error["error"]["resumeCommand"], "squad -r");
            let shown_reset = error["error"]["quotaResetAt"].as_str().map(|value| {
                chrono::DateTime::parse_from_rfc3339(value)
                    .unwrap()
                    .timestamp_millis()
            });
            assert_eq!(shown_reset, valid_reset.then_some(reset));
            let message = error["error"]["message"].as_str().unwrap();
            assert_eq!(
                message.contains("Check the provider's quota before retrying"),
                !valid_reset
            );
            assert_eq!(records.iter().filter(|r| r["type"] == "error").count(), 1);
            assert!(output.contains("Accepted matrix is retained."));
        } else if quiet {
            assert!(output.is_empty() && errors.is_empty(), "{output} {errors}");
        } else {
            assert!(output.contains("Accepted matrix is retained."));
            assert_eq!(
                errors
                    .matches("Account daily free-request quota exhausted;")
                    .count(),
                1
            );
            assert!(errors.contains("resume this session"));
            assert_eq!(errors.contains("Resets"), valid_reset);
            assert_eq!(
                errors.contains("The provider did not supply a reliable reset time"),
                !valid_reset
            );
            assert_eq!(
                errors.contains("Check the provider's quota before retrying"),
                !valid_reset
            );
            assert!(!errors.contains("failed; no result"), "{errors}");
        }
    }
}

#[tokio::test]
async fn interrupt_stops_before_shutdown_and_reports_known_and_unknown_charges() {
    let room = FakeRoom::default();
    room.progress.set(Progress::Running);
    room.emitted.borrow_mut().extend([
        event(2, "usage.record", json!({
            "workId":ID,"attempt":1,"target":"alpha","contextId":"main:alpha",
            "model":"public/model","startedAt":"2026-11-24T00:00:00Z",
            "outcome":"completed","usage":{"inputTokens":10,"outputTokens":2,"costUsd":0.003},
            "responseModel":null,"day":"2026-11-24"
        })),
        event(3, "usage.record", json!({
            "workId":"01900000-0000-7000-8000-000000000002","attempt":1,"target":"beta","contextId":"main:beta",
            "model":"public/model","startedAt":"2026-11-24T00:00:00Z",
            "outcome":"unknown","usage":null,"responseModel":null,"day":"2026-11-24"
        })),
    ]);
    // An older job's receipt can arrive while this command is running.
    let mut older_receipt = event(
        4,
        "usage.record",
        json!({
            "workId":"01900000-0000-7000-8000-000000000003","attempt":1,"target":"beta","contextId":"main:beta",
            "model":"public/model","startedAt":"2026-11-23T00:00:00Z",
            "outcome":"completed","usage":{"inputTokens":10,"outputTokens":2,"costUsd":99.0},
            "responseModel":null,"day":"2026-11-23"
        }),
    );
    older_receipt.base.correlation_id = EventId::new();
    room.emitted.borrow_mut().push(older_receipt);
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let signal = async {
        while room.requests.borrow().is_empty() {
            tokio::task::yield_now().await;
        }
        Ok(())
    };
    let code = squad_cli::send::run_until(
        &room,
        &args("@all hello", true, false),
        &mut squad_cli::output::Output {
            quiet: false,
            json: true,
            stdout: &mut stdout,
            stderr: &mut stderr,
        },
        || None,
        signal,
    )
    .await
    .unwrap();
    assert_eq!(code, 130);
    assert!(
        room.requests
            .borrow()
            .iter()
            .any(|r| matches!(r, Request::Stop { .. })),
        "interrupt must use durable /stop"
    );
    assert_eq!(room.shutdowns.get(), 1);
    assert!(stderr.is_empty());
    let records = lines(std::str::from_utf8(&stdout).unwrap());
    let totals = records
        .iter()
        .find(|r| r["type"] == "usage.total")
        .expect("interrupted sends disclose charges");
    assert_eq!(totals["knownCostUsd"], 0.003);
    assert_eq!(totals["unknownCostCalls"], 1);
    assert_eq!(totals["chargesFinal"], false);
    assert!(totals["checkCommand"].as_str().unwrap().contains("export"));
}

#[cfg(unix)]
#[tokio::test]
async fn second_interrupt_child() {
    if std::env::var_os("SQUAD_INTERRUPT_CHILD").is_none() {
        return;
    }
    let room = FakeRoom::default();
    room.progress.set(Progress::Running);
    room.stall_stop.set(true);
    let signal = async {
        while room.requests.borrow().is_empty() {
            tokio::task::yield_now().await;
        }
        println!("\nREADY");
        use std::io::Write;
        std::io::stdout().flush().unwrap();
        tokio::signal::ctrl_c().await
    };
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let _ = squad_cli::send::run_until(
        &room,
        &args("@all hello", true, false),
        &mut squad_cli::output::Output {
            quiet: false,
            json: true,
            stdout: &mut stdout,
            stderr: &mut stderr,
        },
        || None,
        signal,
    )
    .await;
    panic!("second signal must exit the process");
}

#[cfg(unix)]
#[test]
fn second_interrupt_exits_even_if_durable_stop_is_stalled() {
    use std::{
        io::{BufRead, BufReader},
        process::{Command, Stdio},
        time::{Duration, Instant},
    };
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "second_interrupt_child", "--nocapture"])
        .env("SQUAD_INTERRUPT_CHILD", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let reader = child.stdout.take().unwrap();
    let reading = std::thread::spawn(move || {
        for line in BufReader::new(reader).lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
    });
    for marker in ["READY", "STOP_WAIT"] {
        loop {
            let line = match rx.recv_timeout(Duration::from_secs(15)) {
                Ok(line) => line,
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("waiting for {marker}: {error}");
                }
            };
            if line == marker {
                break;
            }
        }
        assert!(
            Command::new("kill")
                .args(["-INT", &child.id().to_string()])
                .status()
                .unwrap()
                .success()
        );
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("second Ctrl+C did not exit immediately");
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    reading.join().unwrap();
    assert_eq!(status.code(), Some(130));
}

#[tokio::test]
async fn closed_feed_names_billing_uncertainty_and_readback_before_retry() {
    let room = FakeRoom::default();
    room.progress.set(Progress::Running);
    room.close_feed.set(true);
    let error = squad_cli::send::run(
        &room,
        &args("@all hello", true, false),
        &mut squad_cli::output::Output {
            quiet: false,
            json: true,
            stdout: &mut Vec::new(),
            stderr: &mut Vec::new(),
        },
        || None,
    )
    .await
    .unwrap_err();
    assert_eq!(error.code, ErrorCode::NOT_READY);
    for text in [
        "accepted work may still have run",
        "charge",
        "recommended",
        "squad -r export room --json",
        "same --data-dir",
        "Cancel",
    ] {
        assert!(error.message.contains(text), "{}", error.message);
    }
    assert!(!error.retryable);
    assert_eq!(room.shutdowns.get(), 1);
}

#[tokio::test]
async fn owner_handoff_partial_startup_choices_without_private_detail() {
    let room = FakeRoom { checks: Some(serde_json::from_value(json!({"models":[
        {"nick":"alpha","model":"fixture/a","free":true,"priceKnown":true,"ok":true,"detail":"ok","response":null,"latencyMs":1,"cachedAgeSeconds":null},
        {"nick":"beta","model":"fixture/b","free":true,"priceKnown":true,"ok":false,"detail":"unclassified PRIVATE-STARTUP sk-or-v1-PRIVATE-KEY","response":null,"latencyMs":1,"cachedAgeSeconds":null}
    ]})).unwrap()), ..Default::default() };
    let (_, _, error) = send(&room, &args("@alpha hello", false, false), None).await;
    for marker in [
        "Some model checks failed",
        "1. Recommended",
        "2.",
        "3. Exit",
    ] {
        assert!(error.contains(marker), "{error}");
    }
    assert!(
        !error.contains("PRIVATE-STARTUP") && !error.contains("PRIVATE-KEY"),
        "{error}"
    );
}

#[tokio::test]
async fn expired_question_reports_typed_recovery_without_resubmitting() {
    let room = FakeRoom::default();
    let run_id = ID.parse().unwrap();
    room.results
        .borrow_mut()
        .push_back(RequestResult::Rejected {
            request_id: EventId::new(),
            error: serde_json::from_value(json!({
                "code": "INVALID_STATE_TRANSITION",
                "text": "private expired review detail",
                "retryable": false,
                "recovery": {
                    "options": [],
                    "details": { "runId": run_id, "reason": "expired", "private": "private canary" }
                }
            }))
            .unwrap(),
        });
    let mut options = args("", true, false);
    options.confirm_question = Some(run_id);
    let (code, stdout, stderr) = send(&room, &options, None).await;
    assert_eq!(code, 1);
    assert!(stderr.is_empty());
    assert!(!stdout.contains("private expired review detail"));
    assert!(!stdout.contains("private canary"));
    let record: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(
        record["error"]["questionReview"],
        json!({ "runId": run_id, "reason": "expired" })
    );
    assert_eq!(room.requests.borrow().len(), 1);
    assert!(
        matches!(&room.requests.borrow()[0], Request::QuestionConfirm { run_id: id, confirm: true, .. } if *id == run_id)
    );
}

#[tokio::test]
async fn ping_question_review_only_confirms_one_shown_quote() {
    for yes in [false, true] {
        let room = FakeRoom::default();
        let run_id = EventId::new();
        let next_run_id = EventId::new();
        for id in [run_id, next_run_id] {
            room.results
                .borrow_mut()
                .push_back(RequestResult::PendingConfirmation {
                    request_id: id,
                    preflight: PendingPreflight::Question(QuestionPreflight {
                        run_id: id,
                        receipt_id: format!("review-{id}"),
                        quote: AdmissionQuoteView {
                            fingerprint: "fixture-quote".into(),
                            upper_bound_micros: 123_457,
                            price_class: AdmissionPriceClass::Paid,
                        },
                        work_ids: vec![],
                        expires_at: chrono::Utc::now(),
                        reason: QuestionReviewReason::AboveThreshold,
                    }),
                    cursor: Cursor::new(1).unwrap(),
                });
        }
        let mut options = args("/ping", true, false);
        options.yes = yes;
        let (exit, stdout, stderr) = send(&room, &options, None).await;
        assert_eq!(exit, 8);
        assert!(stderr.is_empty());
        let records = lines(&stdout);
        assert_eq!(records[0]["upperBoundMicros"], 123_457);
        assert_eq!(records[1]["type"], "question.preflight");
        let error = &records.last().unwrap()["error"];
        assert_eq!(error["cause"], "approval_required");
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .contains("squad -r ping --yes")
        );
        assert!(
            !error["message"]
                .as_str()
                .unwrap()
                .contains("--confirm-question")
        );
        let requests = room.requests.borrow();
        assert!(matches!(requests[0], Request::Ping));
        assert_eq!(requests.len(), if yes { 2 } else { 1 });
        if yes {
            assert!(matches!(
                requests[1],
                Request::QuestionConfirm { confirm: true, run_id: id, .. } if id == run_id
            ));
        }
    }
}

#[tokio::test]
async fn ping_without_core_review_never_confirms() {
    let room = FakeRoom::default();
    room.results
        .borrow_mut()
        .push_back(RequestResult::Internal(InternalResult::Text {
            text: "Model ping check".into(),
        }));
    let (exit, stdout, stderr) = send(&room, &args("/ping", true, false), None).await;
    assert_eq!(exit, 0);
    assert!(stderr.is_empty());
    let records = lines(&stdout);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["result"]["command"], "ping");
    assert!(matches!(room.requests.borrow().as_slice(), [Request::Ping]));
}

#[tokio::test]
async fn closed_feed_still_reports_saved_events_and_usage_before_failing() {
    let room = FakeRoom::default();
    room.close_feed.set(true);
    room.progress.set(Progress::Running);
    room.emitted.borrow_mut().extend([
        reply(2, "A saved answer."),
        event(
            3,
            "usage.record",
            json!({
                "workId": ID, "attempt": 1, "target": "alpha", "contextId": "member:alpha",
                "model": "p/model", "startedAt": "2026-11-24T00:00:00Z",
                "endedAt": "2026-11-24T00:00:01Z", "outcome": "completed",
                "usage": {"inputTokens": 10, "outputTokens": 5, "costUsd": 0.001},
                "responseModel": "p/model", "day": "2026-11-24"
            }),
        ),
    ]);
    let options = args("@alpha hello", true, false);
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let result = squad_cli::send::run(
        &room,
        &options,
        &mut squad_cli::output::Output {
            quiet: false,
            json: true,
            stdout: &mut stdout,
            stderr: &mut stderr,
        },
        || None,
    )
    .await;
    let output = String::from_utf8(stdout).unwrap();
    let records = lines(&output);
    assert_eq!(records[0]["type"], "ack");
    assert!(records.iter().any(|r| r["event"]["kind"] == "message.final"
        || r["event"]["kind"] == "agent.reply"
        || r["type"] == "event"));
    let total = records
        .iter()
        .find(|r| r["type"] == "usage.total")
        .expect("usage total survives a closed feed");
    assert_eq!(total["calls"], 1);
    let error = result.expect_err("a closed feed is still a failure");
    assert_eq!(error.code, ErrorCode::NOT_READY);
    assert!(error.message.contains("Room feed closed"));
}
