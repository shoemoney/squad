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
use std::io::IsTerminal;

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
    run_until_with_confirmation(
        room,
        args,
        output,
        2.0,
        std::io::stdin().is_terminal(),
        || {
            if !std::io::stdin().is_terminal() {
                return None;
            }
            let mut answer = String::new();
            std::io::stdin().read_line(&mut answer).ok()?;
            Some(matches!(
                answer.trim().to_ascii_lowercase().as_str(),
                "y" | "yes"
            ))
        },
        interrupt,
    )
    .await
}

/// The callback returns None for noninteractive input and false for Enter/No.
#[allow(clippy::too_many_arguments)]
pub async fn run_until_with_confirmation(
    room: &RoomHandle,
    args: &Plan,
    output: &mut Output<'_>,
    threshold_usd: f64,
    interactive: bool,
    mut confirm: impl FnMut() -> Option<bool>,
    interrupt: impl std::future::Future<Output = std::io::Result<()>>,
) -> Result<u8, RoomError> {
    if args.yes && args.max_usd.is_none() {
        let _ = RoomApi::shutdown(room).await;
        return Err(failure(
            ErrorCode::INVALID_COMMAND,
            "--yes requires --max-usd <cap>. Choose a bounded allowance or run in a terminal to review each paid stage.",
        ));
    }
    let mut consent = Consent {
        args,
        threshold_micros: cap_micros(threshold_usd),
        interactive,
        authorized: 0,
        remaining: args.max_usd.map(cap_micros),
        confirm: &mut confirm,
    };
    let start = RoomApi::state(room)
        .await
        .events
        .last()
        .map(|e| e.commit.seq);
    let result = tokio::select! {
        result = execute(room, args, output, &mut consent) => result,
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
// Preserve exact six-decimal replay ceilings despite binary floating-point
// multiplication, while still rounding genuinely fractional microdollars down.
fn cap_micros(usd: f64) -> u64 {
    let nearest = (usd * 1e6).round() as u64;
    nearest.saturating_sub(u64::from(nearest as f64 / 1e6 > usd))
}

struct Consent<'a> {
    args: &'a Plan,
    threshold_micros: u64,
    interactive: bool,
    authorized: u64,
    remaining: Option<u64>,
    confirm: &'a mut dyn FnMut() -> Option<bool>,
}
impl Consent<'_> {
    fn review(
        &mut self,
        stage: &str,
        maximum: u64,
        output: &mut Output<'_>,
    ) -> Result<(), RoomError> {
        let exact = format!("${}.{:06}", maximum / 1_000_000, maximum % 1_000_000);
        let replay = replay_command(self.args, self.authorized.saturating_add(maximum));
        if self.remaining.is_some_and(|remaining| maximum > remaining) {
            return Err(failure(
                ErrorCode::COST_EXCEEDED_APPROVAL,
                &format!(
                    "Stage worst case {exact} exceeds the remaining --max-usd allowance. No work started. [1] Review a larger cap and replay: {replay}; [2] Open saved work: squad --resume; [3] Stop (default)."
                ),
            ));
        }
        if maximum > 0 && (!self.args.yes || (self.interactive && !output.json)) {
            // JSON output never prompts. A TTY callback is consulted for
            // every paid stage; noninteractive input only refuses above threshold.
            let answer = if output.json || !self.interactive {
                None
            } else {
                writeln!(output.stderr, "Stage worst case: {exact} ({stage})").map_err(io_error)?;
                write!(output.stderr, "Confirm paid stage? [y/N] ").map_err(io_error)?;
                output.stderr.flush().map_err(io_error)?;
                (self.confirm)()
            };
            match answer {
                Some(true) => {}
                Some(false) => {
                    return Err(failure(
                        ErrorCode::WORK_CANCELLED,
                        "Paid stage declined. No work started. [1] Stop (default); [2] Inspect: squad export room --resume; [3] Continue in the saved room: squad --resume.",
                    ));
                }
                None if maximum > self.threshold_micros => {
                    return Err(failure(
                        ErrorCode::INVALID_COMMAND,
                        &format!(
                            "Confirmation required: stage worst case {exact}. No work started. [1] Review and replay with a bounded cap: {replay}; [2] Run in a terminal to confirm [y/N]; [3] Stop (default)."
                        ),
                    ));
                }
                None => {}
            }
        }
        if let Some(remaining) = &mut self.remaining {
            *remaining -= maximum;
        }
        self.authorized = self.authorized.saturating_add(maximum);
        Ok(())
    }
}
fn shell_word(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}
fn replay_command(args: &Plan, cap: u64) -> String {
    let invocation: Vec<String> = std::env::args().skip(1).collect();
    let mut globals = Vec::new();
    if let Some(run) = invocation
        .windows(2)
        .position(|pair| pair == ["run", "plan"])
    {
        globals.extend(
            invocation[..run]
                .iter()
                .filter(|word| word.as_str() != "--json")
                .cloned(),
        );
        let mut tail = invocation[run + 2..].iter().peekable();
        while let Some(flag) = tail.next() {
            let name = flag.split('=').next().unwrap_or(flag);
            if matches!(
                name,
                "--env-file" | "--data-dir" | "--theme" | "--bus-log" | "--resume" | "-r"
            ) {
                globals.push(flag.clone());
                if !flag.contains('=')
                    && (!matches!(name, "--resume" | "-r")
                        || tail.peek().is_some_and(|value| !value.starts_with('-')))
                    && let Some(value) = tail.next()
                {
                    globals.push(value.clone());
                }
            } else if matches!(
                name,
                "--no-ping"
                    | "--skip-ping"
                    | "--ping"
                    | "--force-ping"
                    | "--no-catalog-update"
                    | "--plain"
                    | "--quiet"
                    | "--expert"
                    | "--guided"
            ) {
                globals.push(flag.clone());
            } else if matches!(name, "--file" | "--output" | "-o" | "--max-usd")
                && !flag.contains('=')
            {
                let _ = tail.next();
            }
        }
    }
    let globals = globals
        .iter()
        .map(|word| shell_word(word))
        .collect::<Vec<_>>()
        .join(" ");
    let prefix = if globals.is_empty() {
        "squad".into()
    } else {
        format!("squad {globals}")
    };
    let mut command = format!(
        "{prefix} run plan {} --yes --max-usd {}.{:06}",
        shell_word(&args.goal),
        cap / 1_000_000,
        cap % 1_000_000
    );
    if let Some(path) = &args.output {
        command.push_str(&format!(
            " --output {}",
            shell_word(&path.to_string_lossy())
        ));
    }
    if args.json {
        command.push_str(" --json");
    }
    command
}
fn accepted(result: RequestResult) -> Result<EventId, RoomError> {
    match result {
        RequestResult::Accepted { request_id, .. } => Ok(request_id),
        RequestResult::Rejected { error, .. } => Err(failure(error.code, error.text.as_str())),
        _ => Err(failure(
            ErrorCode::INVALID_ENVELOPE,
            "Unexpected plan response; open squad --resume to inspect the saved session.",
        )),
    }
}
fn stage_failure(stage: &str, mut error: RoomError) -> RoomError {
    error.message = format!(
        "Planning stopped during {stage} [{:?}]. {}\nRun squad export room --resume to inspect the saved session, or squad --resume to open it.",
        error.code, error.message
    );
    error
}

fn is_tournament_recovery(error: &ErrorPayload) -> bool {
    error
        .recovery
        .as_ref()
        .is_some_and(|decision| decision.details["tournamentRecovery"] == true)
}

fn step_failure(state: &crate::adapter::State, request: EventId) -> RoomError {
    if state.read_failed {
        return failure(ErrorCode::UNAVAILABLE, "Could not read saved progress.");
    }
    let events: Vec<_> = crate::adapter::invocation_events(state, request).collect();
    let mut errors = events
        .iter()
        .rev()
        .filter_map(|event| match &event.content {
            EnvelopePayload::Error(error) => Some(error),
            EnvelopePayload::WorkState(work) => work.error.as_ref(),
            _ => None,
        });
    let latest = errors.next();
    // A Tournament recovery offer can follow the underlying provider or budget error.
    let error = latest
        .filter(|error| !is_tournament_recovery(error))
        .or_else(|| errors.find(|error| !is_tournament_recovery(error)))
        .or(latest);
    if let Some(error) = error {
        let message = match error.provider_status {
            Some(status) => format!("{} (provider status {status})", error.text.as_str()),
            None => error.text.as_str().to_owned(),
        };
        return failure(error.code, &message);
    }
    if let Some(tournament) = events.iter().rev().find_map(|event| match &event.content {
        EnvelopePayload::TournamentState(tournament) if tournament.state.is_terminal() => {
            Some(tournament)
        }
        _ => None,
    }) {
        return match tournament.state {
            TournamentStatus::Stopped => failure(
                ErrorCode::WORK_CANCELLED,
                tournament
                    .terminal_reason
                    .as_deref()
                    .unwrap_or("Tournament stopped."),
            ),
            _ => failure(
                ErrorCode::PROVIDER_ERROR,
                tournament
                    .terminal_reason
                    .as_deref()
                    .unwrap_or("Tournament ended without an accepted champion."),
            ),
        };
    }
    failure(
        ErrorCode::NOT_READY,
        "The saved stage ended without a usable result or an error detail.",
    )
}

async fn wait(room: &RoomHandle, id: EventId) -> Result<crate::adapter::State, RoomError> {
    let mut feed = room.subscribe();
    loop {
        let state = RoomApi::state(room).await;
        match RoomHandle::progress(&state, id) {
            Progress::Succeeded => return Ok(state),
            Progress::Failed => return Err(step_failure(&state, id)),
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
    stage: &str,
    kind: &str,
    artifact: Option<&str>,
) -> Result<EventId, RoomError> {
    state
        .events
        .iter()
        .rev()
        .find(|event| {
            serde_json::to_value(event).is_ok_and(|value| value["kind"] == kind)
                && artifact.is_none_or(|name| {
                    matches!(&event.content, EnvelopePayload::ContestArtifact(a) if a.artifact_kind.as_str() == name)
                })
        })
        .map(|event| event.base.id)
        .ok_or_else(|| {
            let material = artifact.unwrap_or(kind);
            stage_failure(
                stage,
                failure(ErrorCode::NOT_READY, &format!("Missing saved material `{material}`.")),
            )
        })
}
async fn follow(
    room: &RoomHandle,
    mode: FollowupMode,
    question: EventId,
    plan: EventId,
    findings: Vec<EventId>,
    consent: &mut Consent<'_>,
    output: &mut Output<'_>,
) -> Result<crate::adapter::State, RoomError> {
    let state = RoomApi::state(room).await;
    let roster = RoomHandle::parse_context(&state).roster;
    let source = SavedFollowup {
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
    };
    let quote = room
        .submit(Request::FollowupQuote {
            request_id: EventId::new(),
            source: source.clone(),
        })
        .await;
    let (estimate, approval) = match quote {
        RequestResult::Internal(InternalResult::FollowupQuote { estimate, approval }) => {
            (estimate, approval)
        }
        other => {
            accepted(other)?;
            return Err(failure(ErrorCode::INVALID_ENVELOPE, "Missing stage quote"));
        }
    };
    let maximum = squad_store::accounting::reported_micros(estimate.reserved_usd)
        .map_err(|_| failure(ErrorCode::INVALID_ENVELOPE, "Invalid stage ceiling"))?
        as u64;
    let stage = match mode {
        FollowupMode::BlowItUp => "Blow it up",
        FollowupMode::Patch => "Patch",
        FollowupMode::NegativeNancy => "Negative Nancy",
        FollowupMode::Prd => "PRD",
        _ => "Planning",
    };
    consent.review(stage, maximum, output)?;
    let request = match approval {
        Some(approval) => Request::FollowupApprove {
            request_id: EventId::new(),
            quote_request_id: approval.quote_request_id,
            fingerprint: approval.fingerprint,
            source,
        },
        None => Request::FollowupStart {
            request_id: EventId::new(),
            source,
        },
    };
    let result = if mode == FollowupMode::Patch {
        room.submit_bounded_question(
            request,
            squad_core::room::QuestionAdmissionOptions {
                ceiling_micros: Some(maximum),
                force_review: false,
            },
        )
        .await
    } else {
        room.submit(request).await
    };
    let id = match result {
        RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Question(p),
            ..
        } => {
            if p.quote.upper_bound_micros > maximum {
                let _ = room
                    .submit_commit_only(Request::QuestionCancel {
                        request_id: EventId::new(),
                        run_id: p.run_id,
                    })
                    .await;
                return Err(failure(
                    ErrorCode::COST_EXCEEDED_APPROVAL,
                    "Patch quote changed. No work started. Review the saved room with squad --resume or stop.",
                ));
            }
            accepted(
                room.submit(Request::QuestionConfirm {
                    request_id: EventId::new(),
                    run_id: p.run_id,
                    confirm: true,
                })
                .await,
            )?
        }
        RequestResult::PendingConfirmation { preflight, .. } => {
            let cancel = match preflight {
                PendingPreflight::Question(p) => Request::QuestionCancel {
                    request_id: EventId::new(),
                    run_id: p.run_id,
                },
                PendingPreflight::Contest(p) => Request::ContestCancel {
                    request_id: EventId::new(),
                    contest_id: p.contest_id,
                    plan_id: p.plan_id,
                },
                PendingPreflight::Debate(p) => Request::DebateCancel {
                    request_id: EventId::new(),
                    debate_id: p.debate_id,
                    plan_id: p.plan_id,
                },
            };
            let _ = room.submit_commit_only(cancel).await;
            return Err(failure(
                ErrorCode::COST_EXCEEDED_APPROVAL,
                "Stage quote changed. No work started. [1] Review in squad --resume (recommended); [2] Inspect with squad export room --resume; [3] Stop.",
            ));
        }
        other => accepted(other)?,
    };
    wait(room, id).await
}
async fn execute(
    room: &RoomHandle,
    args: &Plan,
    output: &mut Output<'_>,
    consent: &mut Consent<'_>,
) -> Result<u8, RoomError> {
    let message = format!("@all $tournament {}", args.goal);
    let state = RoomApi::state(room).await;
    let context = RoomHandle::parse_context(&state);
    let meta = parser::SubmissionMeta::default();
    let parsed = parse(&message, &meta, &context).map_err(|e| failure(e.code, &e.message))?;
    let Request::UserMessage { input, parsed, .. } =
        Request::from_parsed_with_context(EventId::new(), parsed, &meta, &context, false)
            .map_err(|e| failure(e.code, &e.message))?
    else {
        return Err(failure(ErrorCode::INVALID_COMMAND, "Expected tournament"));
    };
    let quote = room
        .quote_contest(
            Request::ContestPreview {
                input,
                parsed,
                material: args.goal.clone(),
                focus: None,
            },
            None,
        )
        .await
        .map_err(|error| stage_failure("Tournament", crate::adapter::error(error)))?;
    consent
        .review("Tournament", quote.maximum_micros, output)
        .map_err(|error| stage_failure("Tournament", error))?;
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
    let id = accepted(room.confirm_contest_quote(quote.receipt_id).await)
        .map_err(|error| stage_failure("Tournament", error))?;
    let state = wait(room, id)
        .await
        .map_err(|error| stage_failure("Tournament", error))?;
    let question = latest(&state, "Tournament", "user.message", None)?;
    let champion = state
        .events
        .iter()
        .rev()
        .find_map(|e| match &e.content {
            EnvelopePayload::TournamentChampion(c) => Some(&c.champion),
            _ => None,
        })
        .ok_or_else(|| {
            stage_failure(
                "Tournament",
                failure(ErrorCode::NOT_READY, "Tournament has no champion"),
            )
        })?;
    let plan = state
        .events
        .iter()
        .rev()
        .find(|e| {
            matches!(&e.base.sender, Actor::Member(n) if n == champion)
                && matches!(e.content, EnvelopePayload::TournamentEntry(_))
        })
        .map(|e| e.base.id)
        .ok_or_else(|| {
            stage_failure(
                "Tournament",
                failure(ErrorCode::NOT_READY, "Champion has no plan"),
            )
        })?;
    if !output.quiet && !output.json {
        writeln!(output.stderr, "Planning: attack").map_err(io_error)?;
    }
    let state = follow(
        room,
        FollowupMode::BlowItUp,
        question,
        plan,
        vec![],
        consent,
        output,
    )
    .await
    .map_err(|error| stage_failure("Blow it up", error))?;
    let attack = latest(
        &state,
        "Blow it up",
        "contest.artifact",
        Some("blow_it_up.report"),
    )?;
    if !output.quiet && !output.json {
        writeln!(output.stderr, "Planning: patch").map_err(io_error)?;
    }
    let state = follow(
        room,
        FollowupMode::Patch,
        question,
        plan,
        vec![attack],
        consent,
        output,
    )
    .await
    .map_err(|error| stage_failure("Patch", error))?;
    let patch = latest(&state, "Patch", "message.final", None)?;
    if !output.quiet && !output.json {
        writeln!(output.stderr, "Planning: negative Nancy").map_err(io_error)?;
    }
    let state = follow(
        room,
        FollowupMode::NegativeNancy,
        question,
        patch,
        vec![attack, patch],
        consent,
        output,
    )
    .await
    .map_err(|error| stage_failure("Negative Nancy", error))?;
    let nancy = latest(&state, "Negative Nancy", "negative_nancy.state", None)?;
    let report = latest(
        &state,
        "Negative Nancy",
        "contest.artifact",
        Some("negative_nancy.report"),
    )?;
    if !output.quiet && !output.json {
        writeln!(output.stderr, "Planning: PRD").map_err(io_error)?;
    }
    let state = follow(
        room,
        FollowupMode::Prd,
        question,
        nancy,
        vec![attack, patch, report],
        consent,
        output,
    )
    .await
    .map_err(|error| stage_failure("PRD", error))?;
    let id = latest(
        &state,
        "PRD",
        "contest.artifact",
        Some("bass_ackwards_prd.report"),
    )?;
    let body = state
        .events
        .iter()
        .find_map(|e| match &e.content {
            EnvelopePayload::ContestArtifact(a) if e.base.id == id => a.body.as_ref(),
            _ => None,
        })
        .ok_or_else(|| stage_failure("PRD", failure(ErrorCode::NOT_READY, "PRD report missing")))?;
    let saved = body["path"]
        .as_str()
        .ok_or_else(|| stage_failure("PRD", failure(ErrorCode::NOT_READY, "PRD path missing")))?;
    let markdown = body["markdown"].as_str().ok_or_else(|| {
        stage_failure("PRD", failure(ErrorCode::NOT_READY, "PRD content missing"))
    })?;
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
        saved_path.to_string_lossy().into_owned()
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
    fn noninteractive_confirmation_checks_integer_threshold_boundaries() {
        let args = Plan {
            goal: "Design a bounded queue".into(),
            file: None,
            output: None,
            yes: false,
            max_usd: None,
            json: true,
        };
        let mut output = Output {
            quiet: false,
            json: true,
            stdout: &mut std::io::sink(),
            stderr: &mut std::io::sink(),
        };
        for (threshold, expected) in [
            (0.29_f64, 290_000),
            (0.010_000_9, 10_000),
            (0.29_f64.next_down(), 289_999),
        ] {
            let mut consent = Consent {
                args: &args,
                threshold_micros: cap_micros(threshold),
                interactive: false,
                authorized: 0,
                remaining: None,
                confirm: &mut || panic!("headless review must never prompt"),
            };
            assert_eq!(consent.threshold_micros, expected);
            assert!(consent.review("Tournament", expected, &mut output).is_ok());
            assert_eq!(
                consent
                    .review("Tournament", expected + 1, &mut output)
                    .unwrap_err()
                    .code,
                ErrorCode::INVALID_COMMAND
            );
        }
    }

    #[test]
    fn missing_prd_artifact_names_stage_and_code_in_stderr() {
        let dir = tempfile::tempdir().unwrap();
        let store = squad_store::Store::open(&dir.path().join("squad.db")).unwrap();
        let state = crate::adapter::State {
            room: store
                .call(|db| {
                    squad_core::state::snapshot(db, &[], &Default::default(), "2026-12-05", 0)
                })
                .unwrap(),
            events: vec![],
            read_failed: false,
        };
        let error = latest(
            &state,
            "PRD",
            "contest.artifact",
            Some("bass_ackwards_prd.report"),
        )
        .unwrap_err();
        assert_eq!(error.code, ErrorCode::NOT_READY);

        let mut stderr = Vec::new();
        Output {
            quiet: false,
            json: false,
            stdout: &mut std::io::sink(),
            stderr: &mut stderr,
        }
        .error(None, error.code, &error.message, false)
        .unwrap();
        assert_eq!(
            String::from_utf8(stderr).unwrap().lines().next().unwrap(),
            "Planning stopped during PRD [NOT_READY]. Missing saved material `bass_ackwards_prd.report`."
        );
    }
}
