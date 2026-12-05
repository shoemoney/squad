//! Headless main chain. Uses the same durable follow-up requests as the TUI.
use crate::{
    args::Plan,
    output::Output,
    room_api::{Progress, RoomApi, RoomError},
};
use serde_json::json;
use squad_core::room::RoomHandle;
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
    run_until(room, args, output, None, tokio::signal::ctrl_c()).await
}

pub async fn run_until(
    room: &RoomHandle,
    args: &Plan,
    output: &mut Output<'_>,
    session: Option<&str>,
    interrupt: impl std::future::Future<Output = std::io::Result<()>>,
) -> Result<u8, RoomError> {
    let start = RoomApi::state(room)
        .await
        .events
        .last()
        .map(|e| e.commit.seq);
    let result = tokio::select! {
        result = execute(room, args, output, session) => result,
        signal = interrupt => signal.map(|()| 130).map_err(|_| failure(ErrorCode::NOT_READY, "Cannot install interrupt handler")),
    };
    let result = match result {
        Err(error)
            if matches!(
                error.code,
                ErrorCode::PROVIDER_ERROR
                    | ErrorCode::PROVIDER_TIMEOUT
                    | ErrorCode::MODE_INVALID_OUTPUT
            ) =>
        {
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
            "Usage: {} calls; known cost ${total:.6}; unknown-cost calls: {unknown}",
            usage.len()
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
async fn submit(room: &RoomHandle, request: Request) -> Result<EventId, RoomError> {
    let mut result = room.submit(request).await;
    loop {
        match result {
            RequestResult::Accepted { request_id, .. } => return Ok(request_id),
            RequestResult::PendingConfirmation { preflight, .. } => {
                // Running the chain explicitly authorizes its plans, within the
                // configured daily budget. Admission still enforces that budget.
                let request = match preflight {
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
fn contest_of(events: &[CommittedEnvelope], artifact: EventId) -> Option<ContestId> {
    events.iter().find_map(|e| match &e.content {
        EnvelopePayload::ContestArtifact(a) if e.base.id == artifact => Some(a.contest_id),
        _ => None,
    })
}
fn failure_code(code: Option<ErrorCode>) -> ErrorCode {
    match code {
        Some(
            code @ (ErrorCode::DAILY_MAX_REACHED
            | ErrorCode::COST_UNKNOWN
            | ErrorCode::WORK_CANCELLED
            | ErrorCode::PROVIDER_TIMEOUT
            | ErrorCode::MODE_INVALID_OUTPUT),
        ) => code,
        _ => ErrorCode::PROVIDER_ERROR,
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
                let code = failure_code(error.map(|error| error.code));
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
    )
    .await?;
    wait(room, id).await
}
async fn execute(
    room: &RoomHandle,
    args: &Plan,
    output: &mut Output<'_>,
    session: Option<&str>,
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
    let state = wait(room, submit(room, request).await?).await?;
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
    let state = follow(room, FollowupMode::BlowItUp, question, plan, vec![]).await?;
    let attack = latest(&state, "contest.artifact", Some("blow_it_up.report"))?;
    if !output.quiet && !output.json {
        writeln!(output.stderr, "Planning: patch").map_err(io_error)?;
    }
    let state = follow(room, FollowupMode::Patch, question, plan, vec![attack]).await?;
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
    let contest_id = contest_of(&state.events, id)
        .ok_or_else(|| failure(ErrorCode::NOT_READY, "PRD report missing"))?;
    let path = if let Some(path) = &args.output {
        if let Err(error) = crate::export::write_private(path, markdown.as_bytes()) {
            output
                .plan_copy_failure(
                    session,
                    std::path::Path::new(saved),
                    path,
                    contest_id,
                    &error,
                )
                .map_err(io_error)?;
            return Ok(4);
        }
        path.to_string_lossy().into_owned()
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
    use squad_core::export::{self, ExportError, ExportSnapshot, ExportSource};

    fn prd_report(marker: &str) -> (CommittedEnvelope, ContestId) {
        let contest_id = ContestId::new();
        let report = bass_ackwards_prd::BassAckwardsPrdReport {
            review_log: vec![],
            must_have_log: vec![],
            decisions: vec![],
            human_notes: vec![],
            human_application: vec![],
            skipped_members: vec![],
            dropped_quotes: 0,
            provenance: Default::default(),
            markdown: format!("# PRD\n\n{marker}\n"),
            checks: bass_ackwards_prd::BassAckwardsPrdChecks {
                mapped: true,
                covered: true,
                dependencies: true,
                acyclic: true,
                uncovered: vec![],
                levels: vec![],
                critical_path: vec![],
            },
            path: None,
            save_error: None,
        };
        let event = squad_core::router::envelope(
            EventId::new(),
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::ContestArtifact(ContestArtifact {
                kind: Some(ContestKind::BassAckwardsPrd),
                round: None,
                actor: None,
                audience: None,
                body: Some(serde_json::to_value(report).unwrap()),
                contest_id,
                step_id: StepId::new(),
                artifact_kind: "bass_ackwards_prd.report".parse().unwrap(),
                work_id: None,
                source_refs: vec![],
                data: serde_json::Value::Null,
            }),
        );
        let committed = CommittedEnvelope {
            base: event.base,
            content: event.content,
            commit: CommitFields {
                seq: Cursor::new(1).unwrap(),
                accepted_at: chrono::Utc::now(),
                commit_index: 0,
                commit_size: 1,
            },
        };
        (committed, contest_id)
    }

    #[test]
    fn copy_failure_error_alone_recovers_the_right_prd_without_provider_calls() {
        let (first, _) = prd_report("FIRST_FIXTURE_PRD");
        let (second, second_contest) = prd_report("SECOND_FIXTURE_PRD");
        let events = vec![first.clone(), second.clone()];
        let wanted = contest_of(&events, second.base.id).unwrap();
        assert_eq!(wanted, second_contest);

        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let destination = std::path::Path::new("/private-fixture-dir/copy.md");
        crate::output::Output {
            quiet: false,
            json: true,
            stdout: &mut stdout,
            stderr: &mut stderr,
        }
        .plan_copy_failure(
            Some("fixture-session"),
            std::path::Path::new("/private-fixture-dir/Secret Title-prd.md"),
            destination,
            wanted,
            &std::io::Error::from(std::io::ErrorKind::PermissionDenied),
        )
        .unwrap();
        let text = String::from_utf8(stdout).unwrap();
        assert!(!text.contains("Secret Title") && !text.contains("private-fixture-dir"));
        let record: serde_json::Value = serde_json::from_str(&text).unwrap();
        let command: Vec<&str> = record["error"]["recovery"]["command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|part| part.as_str().unwrap())
            .collect();
        assert_eq!(
            &command[..5],
            [
                "squad",
                "-r",
                "fixture-session",
                "export",
                "bass_ackwards_prd"
            ]
        );
        let id: ContestId = command[5].parse().unwrap();

        struct Source(ExportSnapshot);
        impl ExportSource for Source {
            fn snapshot(&self) -> Result<ExportSnapshot, ExportError> {
                Ok(self.0.clone())
            }
        }
        // The exporter reads only saved events, so recovery cannot reach a provider.
        let exported = export::export(
            &Source(ExportSnapshot {
                events: events.clone(),
                ..Default::default()
            }),
            parser::ExportScope::BassAckwardsPrd,
            Some(id),
        )
        .unwrap();
        assert!(exported.contains("SECOND_FIXTURE_PRD"));
        assert!(!exported.contains("FIRST_FIXTURE_PRD"));
    }

    #[test]
    fn timeout_and_invalid_output_keep_their_codes() {
        assert_eq!(
            failure_code(Some(ErrorCode::PROVIDER_TIMEOUT)),
            ErrorCode::PROVIDER_TIMEOUT
        );
        assert_eq!(
            failure_code(Some(ErrorCode::MODE_INVALID_OUTPUT)),
            ErrorCode::MODE_INVALID_OUTPUT
        );
        assert_eq!(
            failure_code(Some(ErrorCode::RATE_LIMITED)),
            ErrorCode::PROVIDER_ERROR
        );
        assert_eq!(failure_code(None), ErrorCode::PROVIDER_ERROR);
    }
}
