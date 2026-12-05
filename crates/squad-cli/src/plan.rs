//! Headless main chain. Uses the same durable follow-up requests as the TUI.
use crate::{
    args::Plan,
    output::Output,
    room_api::{Progress, RoomApi, RoomError},
};
use serde_json::json;
use squad_core::room::RoomHandle;
use squad_protocol::human_money::{Rounding, usd};
use squad_protocol::*;

fn failure(code: ErrorCode, message: &str) -> RoomError {
    RoomError {
        code,
        message: message.into(),
        retryable: false,
    }
}
fn io_error(_: std::io::Error) -> RoomError {
    failure(ErrorCode::NOT_READY, "Cannot write plan output")
}

pub async fn run(room: &RoomHandle, args: &Plan, output: &mut Output<'_>) -> Result<u8, RoomError> {
    run_until(room, args, output, tokio::signal::ctrl_c()).await
}

pub async fn run_until(
    room: &RoomHandle,
    args: &Plan,
    output: &mut Output<'_>,
    interrupt: impl std::future::Future<Output = std::io::Result<()>>,
) -> Result<u8, RoomError> {
    run_until_in_session(room, args, output, interrupt, None).await
}

pub async fn run_until_in_session(
    room: &RoomHandle,
    args: &Plan,
    output: &mut Output<'_>,
    interrupt: impl std::future::Future<Output = std::io::Result<()>>,
    session_id: Option<&str>,
) -> Result<u8, RoomError> {
    let start = RoomApi::state(room)
        .await
        .events
        .last()
        .map(|e| e.commit.seq);
    let result = tokio::select! {
        result = execute(room, args, output, session_id) => result,
        signal = interrupt => signal.map(|()| 130).map_err(|_| failure(ErrorCode::NOT_READY, "Cannot install interrupt handler")),
    };
    let result = match result {
        Err(error) if error.code == ErrorCode::PROVIDER_ERROR => {
            let state = RoomApi::state(room).await;
            let partial = state.events.iter().any(|e| {
                start.is_none_or(|seq| e.commit.seq > seq)
                    && matches!(
                        e.content,
                        EnvelopePayload::TournamentEntry(_)
                            | EnvelopePayload::MessageFinal(_)
                            | EnvelopePayload::ContestArtifact(_)
                    )
            });
            if partial {
                output
                    .error(None, error.code, &error.message, false)
                    .map(|()| 1)
                    .map_err(io_error)
            } else {
                Err(error)
            }
        }
        other => other,
    };
    // Only calls committed during this chain belong to its cost summary.
    let state = RoomApi::state(room).await;
    let mut usage = std::collections::BTreeMap::new();
    for event in &state.events {
        if start.is_none_or(|seq| event.commit.seq > seq)
            && let EnvelopePayload::UsageRecord(record) = &event.content
        {
            usage.insert((record.work_id, record.attempt), record);
        }
    }
    let summary = if !usage.is_empty() && !output.quiet && !output.json {
        let mut total = 0.0;
        let mut unknown = 0;
        for record in usage.values() {
            match record.usage.as_ref().and_then(|u| u.cost_usd) {
                Some(cost) => total += cost,
                None => unknown += 1,
            }
        }
        writeln!(
            output.stdout,
            "Usage: {} calls; known cost {}; unknown-cost calls: {unknown}",
            usage.len(),
            usd(total, Rounding::Nearest)
        )
        .map_err(io_error)
    } else {
        Ok(())
    };
    let result = result.and_then(|code| summary.map(|()| code));
    let shutdown = RoomApi::shutdown(room).await;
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
fn question_review_required(review: &QuestionPreflight, session_id: Option<&str>) -> RoomError {
    let cause = match review.reason {
        QuestionReviewReason::AboveThreshold => {
            "The question maximum exceeds the approval threshold."
        }
        QuestionReviewReason::PriceClassChange => "The question requires a paid model.",
        QuestionReviewReason::Requested => "The question was submitted for review.",
        QuestionReviewReason::Changed => "The question quote changed.",
        QuestionReviewReason::Expired => "The question quote expired.",
    };
    let amount = review.quote.upper_bound_micros;
    let resume = session_id.map_or_else(
        || "squad --resume".to_owned(),
        |id| format!("squad --resume {id}"),
    );
    failure(
        ErrorCode::INVALID_COMMAND,
        &format!(
            "{cause} Exact maximum: ${}.{:06}. Explicit approval is required. Reopen the saved session with {resume}.",
            amount / 1_000_000,
            amount % 1_000_000
        ),
    )
}

async fn submit(
    room: &RoomHandle,
    request: Request,
    session_id: Option<&str>,
) -> Result<EventId, RoomError> {
    let mut result = room.submit(request).await;
    loop {
        match result {
            RequestResult::Accepted { request_id, .. } => return Ok(request_id),
            RequestResult::PendingConfirmation { preflight, .. } => {
                // Running the chain explicitly authorizes its plans, within the
                // configured daily budget. Admission still enforces that budget.
                let request = match preflight {
                    PendingPreflight::Question(p) => {
                        return Err(question_review_required(&p, session_id));
                    }
                    PendingPreflight::Contest(p) => Request::ContestConfirm {
                        request_id: EventId::new(),
                        contest_id: p.contest_id,
                        plan_id: p.plan_id,
                    },
                    PendingPreflight::Debate(p) => Request::DebateConfirm {
                        request_id: EventId::new(),
                        debate_id: p.debate_id,
                        plan_id: p.plan_id,
                    },
                };
                result = room.submit(request).await;
            }
            RequestResult::Rejected { error, .. } => {
                return Err(failure(error.code, error.text.as_str()));
            }
            _ => {
                return Err(failure(
                    ErrorCode::INVALID_ENVELOPE,
                    "Unexpected plan response",
                ));
            }
        }
    }
}
async fn wait(room: &RoomHandle, id: EventId) -> Result<crate::adapter::State, RoomError> {
    let mut feed = room.subscribe();
    loop {
        let state = RoomApi::state(room).await;
        match RoomHandle::progress(&state, id) {
            Progress::Succeeded => return Ok(state),
            Progress::Failed => {
                let error = state
                    .events
                    .iter()
                    .rev()
                    .filter(|event| RoomHandle::relevant(&state, id, event))
                    .find_map(|event| match &event.content {
                        EnvelopePayload::Error(error) => Some(error),
                        EnvelopePayload::WorkState(work) => work.error.as_ref(),
                        _ => None,
                    });
                let code = match error.map(|error| error.code) {
                    Some(
                        code @ (ErrorCode::DAILY_MAX_REACHED
                        | ErrorCode::COST_UNKNOWN
                        | ErrorCode::WORK_CANCELLED),
                    ) => code,
                    _ => ErrorCode::PROVIDER_ERROR,
                };
                return Err(failure(code, error.map_or("Planning step failed; saved events remain available with squad export room", |error| error.text.as_str())));
            }
            Progress::AwaitingHuman => {
                return Err(failure(
                    ErrorCode::INVALID_STATE_TRANSITION,
                    "Planning needs human input; resume the saved session",
                ));
            }
            Progress::Running => {}
        }
        tokio::select! { _ = feed.recv() => {}, _ = tokio::time::sleep(std::time::Duration::from_millis(100)) => {} }
    }
}
fn latest(
    state: &crate::adapter::State,
    kind: &str,
    artifact: Option<&str>,
) -> Result<EventId, RoomError> {
    state.events.iter().rev().find(|e| serde_json::to_value(e).is_ok_and(|v| v["kind"] == kind) && artifact.is_none_or(|name| matches!(&e.content, EnvelopePayload::ContestArtifact(a) if a.artifact_kind.as_str() == name)))
        .map(|e| e.base.id).ok_or_else(|| failure(ErrorCode::NOT_READY, "Planning step produced no saved material"))
}
async fn follow(
    room: &RoomHandle,
    mode: FollowupMode,
    question: EventId,
    plan: EventId,
    findings: Vec<EventId>,
    session_id: Option<&str>,
) -> Result<crate::adapter::State, RoomError> {
    let state = RoomApi::state(room).await;
    let roster = RoomHandle::parse_context(&state).roster;
    let id = submit(
        room,
        Request::FollowupStart {
            request_id: EventId::new(),
            source: SavedFollowup {
                prd_staged: false,
                prd_free_roster: false,
                mode,
                question,
                plan: Some(plan),
                findings,
                final_entries: vec![],
                participants: roster.clone(),
                leader: roster.first().cloned(),
                summary: false,
            },
        },
        session_id,
    )
    .await?;
    wait(room, id).await
}
async fn execute(
    room: &RoomHandle,
    args: &Plan,
    output: &mut Output<'_>,
    session_id: Option<&str>,
) -> Result<u8, RoomError> {
    let message = format!("@all $tournament {}", args.goal);
    let state = RoomApi::state(room).await;
    let context = RoomHandle::parse_context(&state);
    let meta = parser::SubmissionMeta::default();
    let parsed = parse(&message, &meta, &context).map_err(|e| failure(e.code, &e.message))?;
    let request = Request::from_parsed_with_context(EventId::new(), parsed, &meta, &context, true)
        .map_err(|e| failure(e.code, &e.message))?;
    if !output.quiet && !output.json {
        writeln!(
            output.stderr,
            "Participants: {}",
            context
                .roster
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        )
        .map_err(io_error)?;

        writeln!(output.stderr, "Planning: tournament").map_err(io_error)?;
    }
    let state = wait(room, submit(room, request, session_id).await?).await?;
    let question = latest(&state, "user.message", None)?;
    let champion = state
        .events
        .iter()
        .rev()
        .find_map(|e| match &e.content {
            EnvelopePayload::TournamentChampion(c) => Some(&c.champion),
            _ => None,
        })
        .ok_or_else(|| failure(ErrorCode::NOT_READY, "Tournament has no champion"))?;
    let plan = state
        .events
        .iter()
        .rev()
        .find(|e| {
            matches!(&e.base.sender, Actor::Member(n) if n == champion)
                && matches!(e.content, EnvelopePayload::TournamentEntry(_))
        })
        .map(|e| e.base.id)
        .ok_or_else(|| failure(ErrorCode::NOT_READY, "Champion has no plan"))?;
    if !output.quiet && !output.json {
        writeln!(output.stderr, "Planning: attack").map_err(io_error)?;
    }
    let state = follow(
        room,
        FollowupMode::BlowItUp,
        question,
        plan,
        vec![],
        session_id,
    )
    .await?;
    let attack = latest(&state, "contest.artifact", Some("blow_it_up.report"))?;
    if !output.quiet && !output.json {
        writeln!(output.stderr, "Planning: patch").map_err(io_error)?;
    }
    let state = follow(
        room,
        FollowupMode::Patch,
        question,
        plan,
        vec![attack],
        session_id,
    )
    .await?;
    let patch = latest(&state, "message.final", None)?;
    if !output.quiet && !output.json {
        writeln!(output.stderr, "Planning: negative Nancy").map_err(io_error)?;
    }
    let state = follow(
        room,
        FollowupMode::NegativeNancy,
        question,
        patch,
        vec![attack, patch],
        session_id,
    )
    .await?;
    let nancy = latest(&state, "negative_nancy.state", None)?;
    let report = latest(&state, "contest.artifact", Some("negative_nancy.report"))?;
    if !output.quiet && !output.json {
        writeln!(output.stderr, "Planning: PRD").map_err(io_error)?;
    }
    let state = follow(
        room,
        FollowupMode::Prd,
        question,
        nancy,
        vec![attack, patch, report],
        session_id,
    )
    .await?;
    let id = latest(&state, "contest.artifact", Some("bass_ackwards_prd.report"))?;
    let body = state
        .events
        .iter()
        .find_map(|e| match &e.content {
            EnvelopePayload::ContestArtifact(a) if e.base.id == id => a.body.as_ref(),
            _ => None,
        })
        .ok_or_else(|| failure(ErrorCode::NOT_READY, "PRD report missing"))?;
    let saved = body["path"]
        .as_str()
        .ok_or_else(|| failure(ErrorCode::NOT_READY, "PRD path missing"))?;
    let markdown = body["markdown"]
        .as_str()
        .ok_or_else(|| failure(ErrorCode::NOT_READY, "PRD content missing"))?;
    let path = if let Some(path) = &args.output {
        let saved_path = crate::export::write_private_with_prompt(path, markdown.as_bytes(), !output.json && !output.quiet).map_err(|error| {
            failure(
                ErrorCode::DATA_DIR_NOT_WRITABLE,
                &format!(
                    "Cannot write plan output to {}. {error} The completed PRD remains at {saved}. Choose a writable destination or keep that file.",
                    path.display()
                ),
            )
        })?;
        match saved_path {
            Some(path) => path.to_string_lossy().into_owned(),
            None => {
                writeln!(output.stdout, "Export cancelled.").map_err(io_error)?;
                saved.into()
            }
        }
    } else {
        saved.into()
    };
    if output.json {
        output
            .record(json!({"type":"plan.saved","path":path,"markdown":markdown}))
            .map_err(io_error)?;
    } else if !output.quiet {
        writeln!(
            output.stdout,
            "Completed.\nSaved PRD: {}",
            squad_tui::markdown::sanitize(&path)
        )
        .map_err(io_error)?;
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_refusal_identifies_the_cause_maximum_and_saved_session() {
        let review = QuestionPreflight {
            run_id: EventId::new(),
            receipt_id: "fixture".into(),
            quote: AdmissionQuoteView {
                fingerprint: "fixture".into(),
                upper_bound_micros: 1_250_001,
                price_class: AdmissionPriceClass::Paid,
            },
            work_ids: vec![],
            expires_at: "2099-01-01T00:00:00Z".parse().unwrap(),
            reason: QuestionReviewReason::AboveThreshold,
        };
        let error = question_review_required(&review, Some("session-fixture"));
        assert!(error.message.contains("exceeds the approval threshold"));
        assert!(error.message.contains("Exact maximum: $1.250001"));
        assert!(error.message.contains("Explicit approval is required"));
        assert!(error.message.contains("squad --resume session-fixture"));
    }
}
