use crate::{
    args::Send,
    output::Output,
    room_api::{Progress, RoomApi, RoomError},
};
use serde_json::json;
use squad_protocol::{
    parser::{SlashAction, SubmissionMeta},
    *,
};
use std::{collections::BTreeSet, io, time::Duration};

fn io_error(_: io::Error) -> RoomError {
    RoomError {
        code: ErrorCode::NOT_READY,
        message: "Could not write command output.".into(),
        retryable: false,
    }
}

/// Runs a command and always closes the room, including on Ctrl+C and output errors.
/// The caller must open using OpenPolicy::send(args.no_wait).
pub async fn run<R: RoomApi>(
    room: &R,
    args: &Send,
    output: &mut Output<'_>,
    confirm: impl FnMut() -> Option<bool>,
) -> Result<u8, RoomError> {
    run_until(room, args, output, confirm, tokio::signal::ctrl_c()).await
}

/// Injectable interruption source for deterministic cleanup checks.
pub async fn run_until<R: RoomApi>(
    room: &R,
    args: &Send,
    output: &mut Output<'_>,
    mut confirm: impl FnMut() -> Option<bool>,
    interrupt: impl std::future::Future<Output = io::Result<()>>,
) -> Result<u8, RoomError> {
    let force_exit = match crate::interruption::ForceExit::new() {
        Ok(guard) => guard,
        Err(error) => {
            let _ = room.shutdown().await;
            return Err(RoomError {
                code: ErrorCode::NOT_READY,
                message: format!(
                    "Cannot install interrupt cleanup: {error}. Retry (recommended): run again after freeing system resources. Cancel: leave the saved session unchanged."
                ),
                retryable: false,
            });
        }
    };
    let request_id = EventId::new();
    let mut tap = crate::buslog::BodyTap::start(room.subscribe());
    let start = match room.page_events(None, 1).await {
        Ok(events) => events.last().map(|e| e.commit.seq),
        Err(error) => {
            let _ = room.shutdown().await;
            return Err(error);
        }
    };
    let result = tokio::select! {
        result = execute(room, args, output, &mut confirm, request_id) => result,
        signal = interrupt => {
            if signal.is_err() {
                let _ = room.shutdown().await;
                return Err(RoomError { code: ErrorCode::NOT_READY, message: "Could not install interrupt handler.".into(), retryable: false });
            }
            force_exit.arm();
            let cleanup = async {
                let result = crate::interruption::stop_and_report(room, start, request_id, output).await;
                if let Some(tap) = tap.as_mut() { tap.drain(); }
                let shutdown = room.shutdown().await;
                result.and_then(|code| shutdown.map(|()| code))
            };
            // A second real Ctrl+C is an explicit request to leave immediately,
            // even if storage or provider shutdown is stalled.
            return tokio::select! {
                result = cleanup => result,
                _ = tokio::signal::ctrl_c() => std::process::exit(130),
            };
        }
    };
    if let Some(tap) = tap.as_mut() {
        tap.drain();
    }
    let shutdown = room.shutdown().await;
    match result {
        Ok(code) => {
            shutdown?;
            Ok(code)
        }
        Err(error) => {
            let _ = shutdown;
            Err(error)
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct QuestionReviewRecovery {
    run_id: EventId,
    reason: QuestionReviewReason,
}

async fn execute<R: RoomApi>(
    room: &R,
    args: &Send,
    output: &mut Output<'_>,
    confirm: &mut impl FnMut() -> Option<bool>,
    id: EventId,
) -> Result<u8, RoomError> {
    let mut feed = room.subscribe();
    if let Some(checks) = room
        .startup_checks()
        .filter(squad_core::ping::PingReport::failed)
    {
        let dropped = checks
            .models
            .iter()
            .filter(|m| !m.ok && !m.detail.starts_with("rate limited"))
            .collect::<Vec<_>>();
        if output.json {
            output.record(json!({"type":"startup.model_checks","models":checks.models,"droppedMembers":dropped})).map_err(io_error)?;
        } else if !output.quiet {
            writeln!(
                output.stderr,
                "{}",
                crate::failure::render(
                    ErrorCode::MODEL_UNAVAILABLE,
                    &serde_json::to_string(&checks).expect("startup report serializes"),
                )
            )
            .map_err(io_error)?;
        }
    }
    let mut local_command = None;
    let mut request = if let Some(run_id) = args.confirm_question {
        Request::QuestionConfirm {
            request_id: id,
            run_id,
            confirm: true,
        }
    } else if let Some(run_id) = args.cancel_question {
        Request::QuestionCancel {
            request_id: id,
            run_id,
        }
    } else {
        let state = room.state().await;
        let context = R::parse_context(&state);
        let mut meta = SubmissionMeta::default();
        if args.quote.len() > 12 {
            output
                .public_error(
                    Some(id),
                    ErrorCode::INVALID_REFERENCE,
                    &crate::failure::PublicCause::fixed(
                        crate::failure::PublicPhrase::TooManyQuotes,
                    ),
                )
                .map_err(io_error)?;
            return Ok(2);
        }
        for seq in &args.quote {
            let Some(record) = context
                .records
                .iter()
                .find(|record| u64::try_from(record.seq.get()).ok() == Some(*seq))
            else {
                output
                    .public_error(
                        Some(id),
                        ErrorCode::INVALID_REFERENCE,
                        &crate::failure::PublicCause::missing_quote(*seq),
                    )
                    .map_err(io_error)?;
                return Ok(2);
            };
            meta.quote.push(record.event_id);
        }
        let parsed = match squad_protocol::parse(&args.message, &meta, &context) {
            Ok(parsed) => parsed,
            Err(error) => {
                output
                    .error(Some(id), error.code, &error.message, false)
                    .map_err(io_error)?;
                return Ok(crate::explain::exit_code(error.code));
            }
        };
        // Local commands retain their schemas and never invent durable receipts.
        if let ParsedInput::Slash { action, .. } = &parsed {
            match action {
                SlashAction::Who => {
                    if output.json {
                        output.record(json!({"type":"command.result","requestId":id,"result":{"command":"who","state":state}})).map_err(io_error)?;
                    } else {
                        let context = R::parse_context(&state);
                        output
                            .human_line(&format!(
                                "Members: {}",
                                context
                                    .roster
                                    .iter()
                                    .map(ToString::to_string)
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            ))
                            .map_err(io_error)?;
                    }
                    return Ok(0);
                }
                SlashAction::Export {
                    scope,
                    id: contest_id,
                } => {
                    let markdown = if *scope == ExportScope::Room && contest_id.is_none() {
                        room.saved_room_document().await?
                    } else {
                        room.export(scope.clone(), *contest_id).await?
                    };
                    let name = serde_json::to_value(scope).expect("scope serializes");
                    let filename = contest_id.map_or_else(
                        || "squad-room.md".to_owned(),
                        |id| format!("squad-{}-{id}.md", name.as_str().unwrap_or("contest")),
                    );
                    let path = std::env::current_dir().map_err(io_error)?.join(&filename);
                    let _validated_path = output
                        .json
                        .then(|| crate::export::json_path(&path))
                        .transpose()?;
                    let Some(path) = crate::export::write_private_with_prompt(
                        &path,
                        &markdown,
                        !output.json && !output.quiet,
                    )
                    .map_err(io_error)?
                    else {
                        writeln!(output.stdout, "Export cancelled.").map_err(io_error)?;
                        return Ok(0);
                    };
                    let filename = path.file_name().unwrap_or_default().to_string_lossy();
                    let json_path = output
                        .json
                        .then(|| crate::export::json_path(&path))
                        .transpose()?;
                    if output.json {
                        let mut value = json!({"type":"export.ready","requestId":id,"scope":scope,"filename":filename,"path":json_path});
                        if let Some(id) = contest_id {
                            value["id"] = json!(id);
                        }
                        output.record(value).map_err(io_error)?;
                    } else {
                        writeln!(output.stdout, "{}", path.display()).map_err(io_error)?;
                    }
                    return Ok(0);
                }
                SlashAction::Save { .. } => {
                    output
                        .error(
                            Some(id),
                            ErrorCode::COMMAND_NOT_IMPLEMENTED,
                            "/save works in the TUI; use /export from the command line.",
                            false,
                        )
                        .map_err(io_error)?;
                    return Ok(1);
                }
                _ => {}
            }
        }
        local_command = match &parsed {
            ParsedInput::Slash { raw, .. } => raw
                .split_whitespace()
                .next()
                .map(|name| name.trim_start_matches('/').to_owned()),
            _ => None,
        };
        let preconfirmed =
            !matches!(&parsed, ParsedInput::Message { .. }) && (args.yes || args.yes_paid);
        match Request::from_parsed_with_context(id, parsed, &meta, &context, preconfirmed) {
            Ok(request) => request,
            Err(error) => {
                output
                    .error(Some(id), error.code, &error.message, false)
                    .map_err(io_error)?;
                return Ok(crate::explain::exit_code(error.code));
            }
        }
    };
    // Capture a high watermark after subscribing, before creating this request.
    let mut watermark = room
        .page_events(None, 1)
        .await?
        .last()
        .map(|event| event.commit.seq);
    if let Request::UserMessage { input, .. } = &mut request {
        input.tournament_entry_tokens = args.tournament_entry_tokens;
    }
    let mut spend_snapshot = serde_json::to_value(room.state().await).unwrap_or_default();
    let mut result = match room.submit_admitted(request, args, output).await? {
        crate::room_api::Admission::Submitted(result) => *result,
        crate::room_api::Admission::Stopped(code) => return Ok(code),
    };
    let mut requested_reserve = None;
    let mut confirmed_run = args.confirm_question;
    let request_id = loop {
        match result {
            RequestResult::Rejected { request_id, error } => {
                if squad_protocol::free_quota::is_allowance_refusal(&error) {
                    let reset = squad_protocol::free_quota::reset_at(
                        &error,
                        squad_protocol::free_quota::now().timestamp_millis(),
                    );
                    output
                        .free_quota(request_id, &error, reset)
                        .map_err(io_error)?;
                    return Ok(7);
                }
                if let Some(run_id) = confirmed_run
                    && let Some(recovery) = &error.recovery
                    && let Ok(fact) = <QuestionReviewRecovery as serde::Deserialize>::deserialize(
                        &recovery.details,
                    )
                    && fact.run_id == run_id
                    && matches!(
                        fact.reason,
                        QuestionReviewReason::Expired
                            | QuestionReviewReason::Changed
                            | QuestionReviewReason::PriceClassChange
                    )
                {
                    output
                        .question_review_refusal(request_id, error.code, run_id, fact.reason)
                        .map_err(io_error)?;
                    return Ok(crate::explain::exit_code(error.code));
                }
                let cause = if error.code == ErrorCode::DAILY_MAX_REACHED {
                    reservation_balance(&spend_snapshot, requested_reserve)
                        .map(crate::failure::PublicCause::reservation)
                } else {
                    None
                };
                output
                    .refusal(request_id, &error, cause.as_ref())
                    .map_err(io_error)?;
                return Ok(crate::explain::exit_code(error.code));
            }
            RequestResult::Internal(InternalResult::Text { text }) => {
                if output.json
                    && let Some(command) = &local_command
                {
                    output.record(json!({"type":"command.result","requestId":id,"result":{"command":command,"text":text}})).map_err(io_error)?;
                } else if output.json {
                    return Err(RoomError {
                        code: ErrorCode::INVALID_ENVELOPE,
                        message: "Unexpected local command response.".into(),
                        retryable: false,
                    });
                } else {
                    writeln!(output.stdout, "{text}").map_err(io_error)?;
                }
                return Ok(0);
            }
            RequestResult::PendingConfirmation {
                request_id: pending_id,
                preflight,
                ..
            } => {
                if let PendingPreflight::Question(review) = &preflight {
                    if output.json {
                        let maximum = review.quote.upper_bound_micros;
                        output
                            .record(json!({
                                "type": "cost.quote",
                                "scope": "Question",
                                "requestId": pending_id,
                                "worstCaseUsd": maximum as f64 / 1_000_000.0,
                                "requiredUsd": maximum as f64 / 1_000_000.0,
                                "maxUsd": args.max_usd,
                                "upperBoundMicros": maximum,
                                "runId": review.run_id,
                                "receiptId": review.receipt_id,
                            }))
                            .map_err(io_error)?;
                    }
                    output.preflight(pending_id, &preflight).map_err(io_error)?;
                    output.stdout.flush().map_err(io_error)?;
                    let answer = if confirmed_run.is_some() {
                        None
                    } else if args.yes || args.yes_paid {
                        Some(true)
                    } else if output.json {
                        None
                    } else if let Some(answer) = confirm() {
                        Some(answer)
                    } else {
                        crate::confirmation::read_question(output).await.map_err(|_| RoomError {
                            code: ErrorCode::NOT_READY,
                            message: "Cannot read terminal approval. Reopen the session to review or cancel.".into(),
                            retryable: false,
                        })?
                    };
                    let next_id = EventId::new();
                    if answer == Some(true) {
                        confirmed_run = Some(review.run_id);
                        let request = Request::QuestionConfirm {
                            request_id: next_id,
                            run_id: review.run_id,
                            confirm: true,
                        };
                        requested_reserve = Some(ReservationAmount::ReviewedMaximum(
                            review.quote.upper_bound_micros,
                        ));
                        spend_snapshot =
                            serde_json::to_value(room.state().await).unwrap_or_default();
                        result = if args.no_wait {
                            room.submit_commit_only(request).await
                        } else {
                            room.submit(request).await
                        };
                        continue;
                    }
                    if answer.is_none() {
                        let code = ErrorCode::COST_EXCEEDED_APPROVAL;
                        let cause = if local_command.as_deref() == Some("ping") {
                            crate::failure::PublicCause::fixed(
                                crate::failure::PublicPhrase::PingQuestionReview,
                            )
                        } else {
                            crate::failure::PublicCause::question_review(review.run_id)
                        };
                        output
                            .public_error(Some(pending_id), code, &cause)
                            .map_err(io_error)?;
                        return Ok(crate::explain::exit_code(code));
                    }
                    let cancel = room
                        .submit_commit_only(Request::QuestionCancel {
                            request_id: next_id,
                            run_id: review.run_id,
                        })
                        .await;
                    if matches!(cancel, RequestResult::Rejected { .. }) {
                        result = cancel;
                        continue;
                    }
                    if output.json {
                        output.record(json!({"type":"question.cancelled","requestId":next_id,"runId":review.run_id})).map_err(io_error)?;
                    } else {
                        writeln!(output.stdout, "Cancelled.").map_err(io_error)?;
                    }
                    return Ok(0);
                }
                let estimate = match &preflight {
                    PendingPreflight::Question(_) => unreachable!(),
                    PendingPreflight::Debate(p) => p.estimate.reserved_usd,
                    PendingPreflight::Contest(p) => p.estimate.reserved_usd,
                };
                requested_reserve = estimate_amount(estimate);
                let request_id = pending_id;
                output.preflight(request_id, &preflight).map_err(io_error)?;
                output.stdout.flush().map_err(io_error)?;
                let accepted = if args.yes || args.yes_paid {
                    Some(true)
                } else if output.json {
                    None
                } else {
                    match confirm() {
                        Some(answer) => Some(answer),
                        None => crate::confirmation::read(output).await.map_err(|error| RoomError {
                            code: ErrorCode::NOT_READY,
                            message: format!("Cannot read terminal approval: {error}. No work was approved. Cancel (recommended): squad -r send /stop with the same --data-dir. Retry: review the quote in a working terminal."),
                            retryable: false,
                        })?,
                    }
                };
                if accepted.is_none() {
                    // PRD 05: a noninteractive refusal never admits the contest. Cancel the
                    // stored pending plan so the --yes re-run is not rejected as busy.
                    let cancel = match &preflight {
                        PendingPreflight::Question(_) => unreachable!(),
                        PendingPreflight::Debate(p) => Request::DebateCancel {
                            request_id: EventId::new(),
                            debate_id: p.debate_id,
                            plan_id: p.plan_id,
                        },
                        PendingPreflight::Contest(p) => Request::ContestCancel {
                            request_id: EventId::new(),
                            contest_id: p.contest_id,
                            plan_id: p.plan_id,
                        },
                    };
                    let _ = room.submit_commit_only(cancel).await;
                    output
                        .public_error(
                            Some(request_id),
                            ErrorCode::COST_EXCEEDED_APPROVAL,
                            &crate::failure::PublicCause::fixed(
                                crate::failure::PublicPhrase::PaidConfirmation,
                            ),
                        )
                        .map_err(io_error)?;
                    return Ok(crate::explain::exit_code(ErrorCode::COST_EXCEEDED_APPROVAL));
                }
                let next_id = EventId::new();
                let yes = accepted == Some(true);
                let request = match &preflight {
                    PendingPreflight::Question(_) => unreachable!(),
                    PendingPreflight::Debate(p) if yes => Request::DebateConfirm {
                        request_id: next_id,
                        debate_id: p.debate_id,
                        plan_id: p.plan_id,
                    },
                    PendingPreflight::Debate(p) => Request::DebateCancel {
                        request_id: next_id,
                        debate_id: p.debate_id,
                        plan_id: p.plan_id,
                    },
                    PendingPreflight::Contest(p) if yes => Request::ContestConfirm {
                        request_id: next_id,
                        contest_id: p.contest_id,
                        plan_id: p.plan_id,
                    },
                    PendingPreflight::Contest(p) => Request::ContestCancel {
                        request_id: next_id,
                        contest_id: p.contest_id,
                        plan_id: p.plan_id,
                    },
                };
                spend_snapshot = serde_json::to_value(room.state().await).unwrap_or_default();
                result = if args.no_wait {
                    room.submit_commit_only(request).await
                } else {
                    room.submit(request).await
                };
                if !yes && !matches!(result, RequestResult::Rejected { .. }) {
                    if output.json {
                        let value = match preflight {
                            PendingPreflight::Question(_) => unreachable!(),
                            PendingPreflight::Debate(p) => {
                                json!({"type":"debate.cancelled","requestId":next_id,"debateId":p.debate_id,"planId":p.plan_id})
                            }
                            PendingPreflight::Contest(p) => {
                                json!({"type":"contest.cancelled","requestId":next_id,"contestId":p.contest_id,"planId":p.plan_id})
                            }
                        };
                        output.record(value).map_err(io_error)?;
                    } else {
                        writeln!(output.stdout, "Cancelled.").map_err(io_error)?;
                    }
                    return Ok(0);
                }
            }
            RequestResult::Accepted {
                request_id: accepted_id,
                event_ids,
                cursor,
            } => {
                if let Some(run_id) = args.cancel_question {
                    if output.json {
                        output.record(json!({"type":"question.cancelled","requestId":accepted_id,"runId":run_id})).map_err(io_error)?;
                    } else {
                        writeln!(output.stdout, "Cancelled.").map_err(io_error)?;
                    }
                    return Ok(0);
                }
                // Automatically admitted plans still print their committed preflight
                // before the acknowledgement. Never synthesize estimates locally.
                let state = room.state().await;
                for event in recent_events(room, watermark).await? {
                    if R::relevant(&state, accepted_id, &event) {
                        let preflight = match event.content {
                            EnvelopePayload::DebatePreflight(p) => {
                                Some(PendingPreflight::Debate(p))
                            }
                            EnvelopePayload::CrosscheckPreflight(p) => {
                                Some(PendingPreflight::Contest(p.base))
                            }
                            EnvelopePayload::ContestPreflight(p) => {
                                Some(PendingPreflight::Contest(p))
                            }
                            _ => None,
                        };
                        if let Some(preflight) = preflight {
                            output
                                .preflight(accepted_id, &preflight)
                                .map_err(io_error)?;
                        }
                    }
                }
                output
                    .ack(accepted_id, event_ids, cursor)
                    .map_err(io_error)?;
                if args.no_wait {
                    return Ok(0);
                }
                // Confirmation has its own receipt; the saved run owns the work.
                break confirmed_run.unwrap_or(accepted_id);
            }
            RequestResult::Internal(_) => {
                return Err(RoomError {
                    code: ErrorCode::INVALID_ENVELOPE,
                    message: "Unexpected internal command response.".into(),
                    retryable: false,
                });
            }
        }
    };
    let mut usage = std::collections::BTreeMap::new();
    let mut human_context = crate::output::HumanContext::default();
    let mut seen = BTreeSet::new();
    let mut rounds = std::collections::BTreeMap::<ContestId, u32>::new();
    let mut reported_failure = false;
    let mut failure = None::<ErrorPayload>;
    let mut produced_result = false;
    let mut feed_closed = false;
    loop {
        let state = room.state().await;
        // Capture progress before history, then refresh relevance after reading it:
        // terminal progress cannot outrun the final page, and newly linked events
        // cannot be discarded using a relationship snapshot older than the event.
        let progress = R::progress(&state, request_id);
        let events = recent_events(room, watermark).await?;
        let state = room.state().await;
        for event in events {
            if R::relevant(&state, request_id, &event) && seen.insert(event.base.id) {
                reported_failure |= matches!(event.content, EnvelopePayload::Error(_));
                let event_error = match &event.content {
                    EnvelopePayload::Error(error) => Some(error),
                    EnvelopePayload::WorkState(work) => work.error.as_ref(),
                    _ => None,
                };
                if let Some(error) = event_error
                    && squad_protocol::free_quota::implausible_reset_at(
                        error,
                        event.commit.accepted_at.timestamp_millis(),
                    )
                {
                    if output.json {
                        output.record(serde_json::json!({
                            "type":"system.notice", "code":"FREE_QUOTA_RESET_IGNORED",
                            "text":squad_protocol::free_quota::IGNORED_RESET_LINE,
                            "workId":error.work_id, "contestId":error.contest_id, "sourceCode":error.code,
                            "options":[
                                {"id":"retry_later","label":"Retry later with the same limits","selected":true},
                                {"id":"review_paid_quote","label":"Resume with squad -r and review a paid quote"},
                                {"id":"cancel","label":"Cancel and keep the saved session"}
                            ]
                        })).map_err(io_error)?;
                    } else if !output.quiet {
                        writeln!(
                            output.stderr,
                            "{}",
                            squad_protocol::free_quota::IGNORED_RESET_LINE
                        )
                        .map_err(io_error)?;
                    }
                }
                if let Some(error) = event_error
                    && squad_protocol::free_quota::is_allowance_refusal(error)
                {
                    let reset = squad_protocol::free_quota::reset_at(
                        error,
                        event.commit.accepted_at.timestamp_millis(),
                    );
                    output
                        .free_quota(request_id, error, reset)
                        .map_err(io_error)?;
                    return Ok(7);
                }
                if let Some(error) = event_error
                    && (failure.is_none()
                        || matches!(
                            error.code,
                            ErrorCode::DAILY_MAX_REACHED | ErrorCode::COST_UNKNOWN
                        ))
                {
                    failure = Some(error.clone());
                }
                produced_result |= match &event.content {
                    EnvelopePayload::TournamentEntry(entry) => {
                        matches!(&entry.outcome, DebateTurnOutcome::Completed { .. })
                    }
                    EnvelopePayload::DebateTurn(turn) => {
                        matches!(&turn.outcome, DebateTurnOutcome::Completed { .. })
                    }
                    EnvelopePayload::MessageFinal(_)
                    | EnvelopePayload::AgentReply(_)
                    | EnvelopePayload::ContestArtifact(_)
                    | EnvelopePayload::CaseRuling(_)
                    | EnvelopePayload::Verdict(_)
                    | EnvelopePayload::TournamentResult(_)
                    | EnvelopePayload::TournamentChampion(_)
                    | EnvelopePayload::CensusReport(_)
                    | EnvelopePayload::ContestReport(_) => true,
                    _ => false,
                };
                let latest_round = match &event.content {
                    EnvelopePayload::DebateState(state) => {
                        let round = rounds.entry(state.debate_id).or_default();
                        *round = (*round).max(state.round);
                        Some(*round)
                    }
                    EnvelopePayload::DebateTurn(turn) => {
                        let round = rounds.entry(turn.debate_id).or_default();
                        *round = (*round).max(turn.round);
                        Some(*round)
                    }
                    EnvelopePayload::DebateRoundScore(score) => {
                        rounds.get(&score.debate_id).copied()
                    }
                    _ => None,
                };
                if let EnvelopePayload::UsageRecord(record) = &event.content {
                    usage.insert((record.work_id, record.attempt), event.clone());
                    if !args.verbose {
                        watermark = Some(event.commit.seq);
                        continue;
                    }
                }
                if output.json {
                    output
                        .event_with_round(&event, latest_round)
                        .map_err(io_error)?;
                } else {
                    output
                        .human_event_with_context(&event, latest_round, &mut human_context)
                        .map_err(io_error)?;
                }
            }
            watermark = Some(event.commit.seq);
        }
        if progress == Progress::AwaitingHuman {
            let ctx = R::parse_context(&state);
            if let Some(pending) = ctx.pending_human.as_ref() {
                output.human_pending(pending).map_err(io_error)?;
            }
        }
        if progress != Progress::Running || feed_closed {
            if !usage.is_empty() {
                let mut total = 0.0;
                let mut unknown = 0;
                for event in usage.values() {
                    if let EnvelopePayload::UsageRecord(record) = &event.content {
                        match record.usage.as_ref().and_then(|u| u.cost_usd) {
                            Some(cost) => total += cost,
                            None => unknown += 1,
                        }
                    }
                    if !args.verbose && output.json {
                        output.event(event).map_err(io_error)?;
                    }
                }
                if output.json {
                    output.record(json!({"type":"usage.total","calls":usage.len(),"knownCostUsd":total,"unknownCostCalls":unknown})).map_err(io_error)?;
                } else {
                    writeln!(
                        output.stdout,
                        "Usage: {} calls; known cost {}; unknown-cost calls: {unknown}",
                        usage.len(),
                        squad_protocol::human_money::usd(
                            total,
                            squad_protocol::human_money::Rounding::Nearest
                        )
                    )
                    .map_err(io_error)?;
                }
            }
            if progress == Progress::Running {
                return Err(RoomError {
                    code: ErrorCode::NOT_READY,
                    message: "Room feed closed before completion; accepted work may still have run and its final charge may be unknown. Inspect saved history and usage (recommended): squad export room --json for the session you used (reopen a specific one with squad -r <session-id>; squad sessions lists the ids) before retrying. Retry only after reviewing that record; a new request may cost more. Cancel: exit and keep the saved session.".into(),
                    retryable: false,
                });
            }
            if progress == Progress::Failed && !reported_failure {
                let (code, message) = failure.as_ref().map_or(
                    (
                        ErrorCode::PROVIDER_ERROR,
                        "One or more members failed; inspect the committed events for details.",
                    ),
                    |error| (error.code, error.text.as_str()),
                );
                if let Some(error) = &failure {
                    output
                        .payload_error(Some(request_id), error)
                        .map_err(io_error)?;
                } else {
                    output
                        .error(Some(request_id), code, message, false)
                        .map_err(io_error)?;
                }
            }
            if !output.json {
                output
                    .human_line(match progress {
                        Progress::Failed if produced_result => {
                            "Partially completed; some members failed."
                        }
                        Progress::Failed => "Failed; no result was produced.",
                        Progress::AwaitingHuman => {
                            "Paused; follow the instructions above to continue."
                        }
                        _ => "Completed.",
                    })
                    .map_err(io_error)?;
            }
            return Ok(if progress == Progress::Failed {
                if produced_result {
                    1
                } else {
                    match failure.as_ref().map(|error| error.code) {
                        Some(ErrorCode::DAILY_MAX_REACHED | ErrorCode::COST_UNKNOWN) => 6,
                        Some(ErrorCode::WORK_CANCELLED) => 130,
                        _ => 5,
                    }
                }
            } else if progress == Progress::AwaitingHuman {
                1
            } else {
                0
            });
        }
        // Each evaluation re-reads and re-links the whole history, so wait for the
        // feed (a safety poll covers a missed wakeup) and coalesce bursts into one pass.
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(500)) => {},
            received = feed.recv() => {
                if matches!(received, Err(tokio::sync::broadcast::error::RecvError::Closed)) {
                    // One last pass reports saved events and usage before failing.
                    feed_closed = true;
                    continue;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
                while let Ok(_item) = feed.try_recv() {}
            }
        }
    }
}

/// Read all committed events after a high watermark via the backward paging API.
pub(crate) async fn recent_events(
    room: &impl RoomApi,
    watermark: Option<Cursor>,
) -> Result<Vec<CommittedEnvelope>, RoomError> {
    let mut before = None;
    let mut events = Vec::new();
    loop {
        let page = room.page_events(before, 500).await?;
        if page.is_empty() {
            break;
        }
        let oldest = page[0].commit.seq;
        events.extend(
            page.into_iter()
                .filter(|event| watermark.is_none_or(|cursor| event.commit.seq > cursor)),
        );
        if watermark.is_some_and(|cursor| oldest <= cursor) {
            break;
        }
        before = Some(oldest);
    }
    events.sort_by_key(|event| event.commit.seq);
    Ok(events)
}

#[derive(Clone, Copy, Debug)]
enum ReservationAmount {
    Estimate(i64),
    ReviewedMaximum(u64),
}

#[derive(Clone, Debug)]
pub(crate) struct ReservationBalance {
    limit: i64,
    spent: i64,
    held: i64,
    requested: Option<ReservationAmount>,
}
impl ReservationBalance {
    pub(crate) fn report(&self) -> String {
        use squad_protocol::human_money::{Rounding, micros};
        let available = self
            .limit
            .saturating_sub(self.spent)
            .saturating_sub(self.held)
            .max(0);
        let required = self.requested.map_or_else(String::new, |amount| {
            let (label, amount) = match amount {
                ReservationAmount::Estimate(estimate) => {
                    ("Reservation estimate", i128::from(estimate))
                }
                ReservationAmount::ReviewedMaximum(maximum) => {
                    ("Reviewed maximum", i128::from(maximum))
                }
            };
            format!(" {label} {}.", micros(amount, Rounding::Up))
        });
        format!(
            "The reservation was refused. Before submission the session showed {} available and {} held for other work out of {}.{required} Review the budget (recommended): squad -r doctor. Retry when enough funds are available, choose cheaper models, or cancel.",
            micros(available, Rounding::Down),
            micros(self.held, Rounding::Up),
            micros(self.limit, Rounding::Up)
        )
    }
}

fn reservation_balance(
    state: &serde_json::Value,
    requested: Option<ReservationAmount>,
) -> Option<ReservationBalance> {
    let spend = &state["dailySpend"];
    let held = match spend.get("reservedUsd") {
        None => 0,
        Some(value) => diagnostic_micros(value.as_f64()?)?,
    };
    Some(ReservationBalance {
        limit: diagnostic_micros(spend["limitUsd"].as_f64()?)?,
        spent: diagnostic_micros(spend["spentUsd"].as_f64()?)?,
        held,
        requested,
    })
}

#[cfg(test)]
fn reservation_diagnostic(
    state: &serde_json::Value,
    requested: Option<f64>,
    fallback: &str,
) -> String {
    reservation_balance(state, requested.and_then(estimate_amount))
        .map_or_else(|| fallback.to_owned(), |balance| balance.report())
}

fn estimate_amount(usd: f64) -> Option<ReservationAmount> {
    diagnostic_micros(usd).map(ReservationAmount::Estimate)
}

// Diagnostic rounding preserves the existing display convention, while rejecting
// damaged amounts instead of silently saturating a float-to-integer cast.
fn diagnostic_micros(usd: f64) -> Option<i64> {
    let micros = (usd * 1e6).round();
    if usd.is_finite() && usd >= 0.0 && micros.is_finite() && micros < i64::MAX as f64 {
        Some(micros as i64)
    } else {
        None
    }
}

#[cfg(test)]
mod held_diagnostic_tests {
    fn state() -> serde_json::Value {
        serde_json::json!({"dailySpend":{
            "spentUsd":0.18,"reservedUsd":2.0,"limitUsd":2.5,"unknownCalls":0
        }})
    }
    fn assert_truth(text: &str) {
        assert!(text.contains("$0.32 available"), "{text}");
        assert!(
            text.contains("$2.00") && text.to_ascii_lowercase().contains("held"),
            "{text}"
        );
        assert!(
            !text.contains("$2.32"),
            "pre-hold balance must not be called left: {text}"
        );
        let lower = text.to_ascii_lowercase();
        for misleading in [
            "exhausted",
            "limit reached",
            "limit has been reached",
            "daily cap was spent",
            "daily_max_reached",
        ] {
            assert!(
                !lower.contains(misleading),
                "reservation refusal is not spent-cap exhaustion: {text}"
            );
        }
    }
    #[test]
    fn current_holds_are_subtracted_from_cli_left_without_mutating_state() {
        let state = state();
        let before = state.clone();
        let text = super::reservation_diagnostic(&state, Some(0.5), "DAILY_MAX_REACHED");
        assert_truth(&text);
        assert!(text.contains("$0.50"), "{text}");
        assert_eq!(state, before);
    }
    #[test]
    fn fresh_ledger_replaces_legacy_refusal_that_omits_other_holds() {
        let legacy = "Daily max of $2.50 reached. (Spent $0.18 today; this request needs up to $0.50 reserved.)";
        let text = super::reservation_diagnostic(&state(), Some(0.5), legacy);
        assert_ne!(text, legacy);
        assert_truth(&text);
    }
    #[test]
    fn explicit_zero_holds_preserve_existing_no_hold_diagnostic() {
        let absent = serde_json::json!({"dailySpend":{"spentUsd":0.18,"limitUsd":2.5}});
        let explicit =
            serde_json::json!({"dailySpend":{"spentUsd":0.18,"reservedUsd":0.0,"limitUsd":2.5}});
        for requested in [Some(3.0), None] {
            assert_eq!(
                super::reservation_diagnostic(&absent, requested, "DAILY_MAX_REACHED"),
                super::reservation_diagnostic(&explicit, requested, "DAILY_MAX_REACHED")
            );
        }
    }
    #[test]
    fn damaged_hold_does_not_silently_become_zero() {
        for reserved in [
            serde_json::json!(-1),
            serde_json::Value::Null,
            serde_json::json!("damaged"),
        ] {
            let mut state = state();
            state["dailySpend"]["reservedUsd"] = reserved;
            let before = state.clone();
            assert_eq!(
                super::reservation_diagnostic(
                    &state,
                    Some(0.5),
                    "Cannot read current reservations."
                ),
                "Cannot read current reservations."
            );
            assert_eq!(state, before);
        }
    }
}

#[cfg(test)]
mod diagnostic_tests {
    #[test]
    fn damaged_amounts_keep_the_balance_and_drop_the_figure() {
        for amount in [-1.0, f64::NAN, f64::INFINITY, f64::MAX, i64::MAX as f64] {
            assert_eq!(super::diagnostic_micros(amount), None);
            let text = super::reservation_diagnostic(
                &serde_json::json!({"dailySpend":{"spentUsd":0,"limitUsd":2.5}}),
                Some(amount),
                "Cannot reserve this request.",
            );
            assert!(text.contains("$2.50 available"), "{text}");
            assert!(
                !text.contains("estimate") && !text.contains("maximum"),
                "{text}"
            );
        }
        assert_eq!(super::diagnostic_micros(0.0), Some(0));
        assert_eq!(super::diagnostic_micros(0.000001), Some(1));
    }
    #[test]
    fn damaged_ledger_snapshot_preserves_the_original_failure_diagnostic() {
        for state in [
            serde_json::json!({"dailySpend":{"spentUsd":-1.0,"limitUsd":2.5}}),
            serde_json::json!({"dailySpend":{"spentUsd":0.1}}),
            serde_json::json!({}),
        ] {
            assert_eq!(
                super::reservation_diagnostic(&state, Some(0.5), "Cannot reserve this request."),
                "Cannot reserve this request."
            );
        }
    }
    #[test]
    fn low_spend_reservation_refusal_does_not_claim_cap_was_spent() {
        let text = super::reservation_diagnostic(
            &serde_json::json!({"dailySpend":{"spentUsd":0.18,"limitUsd":2.5}}),
            Some(3.0),
            "DAILY_MAX_REACHED",
        );
        assert!(
            text.contains("Before submission the session showed $2.32 available"),
            "{text}"
        );
        assert!(text.contains("Reservation estimate $3.00"), "{text}");
        let lower = text.to_ascii_lowercase();
        for false_claim in [
            "exhausted",
            "limit reached",
            "limit has been reached",
            "daily cap was spent",
            "daily_max_reached",
        ] {
            assert!(
                !lower.contains(false_claim),
                "a reservation refusal must not claim the cap was spent: {text}"
            );
        }
    }
}
