//! CLI admission holds the engine wake until a complete bound is authorized.
use crate::{
    args::Send,
    deferred::DeferredRoom,
    output::Output,
    room_api::{Admission, RoomApi, RoomError},
};
use serde_json::{Value, json};
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::io::IsTerminal;

pub fn error(code: ErrorCode, message: impl Into<String>) -> RoomError {
    RoomError {
        code,
        message: message.into(),
        retryable: false,
    }
}
pub fn io_error(e: std::io::Error) -> RoomError {
    error(
        ErrorCode::NOT_READY,
        format!(
            "Cannot write price review: {e}. Retry (recommended): reopen the saved session. Cancel: leave it paused."
        ),
    )
}
pub fn flag_amount(n: f64) -> String {
    format!("{:.6}", (n * 1e6).ceil() / 1e6 + 0.000001)
}
pub fn ceiling(required: f64, limit: Option<f64>) -> Result<(), RoomError> {
    if !required.is_finite() || required < 0.0 {
        return Err(unknown());
    }
    if let Some(limit) = limit
        && required > limit
    {
        return Err(error(
            ErrorCode::DAILY_MAX_REACHED,
            format!(
                "Complete worst case ${required:.6} exceeds --max-usd {limit}. No new provider request was dispatched. Review a larger ceiling: --max-usd {}. Use free models (recommended): squad setup, then --max-usd 0. Cancel: retain the saved job.",
                flag_amount(required)
            ),
        ));
    }
    Ok(())
}
pub fn unknown() -> RoomError {
    error(
        ErrorCode::COST_UNKNOWN,
        "The complete worst case cannot be bounded for these inputs. Use concrete, priced models with sufficient context (recommended): squad setup. Use free models: configure a free roster and start a new job with --max-usd 0. Cancel: retain saved results without dispatch.",
    )
}
pub fn bound(v: &Value) -> Result<f64, RoomError> {
    v.pointer("/settings/worstCaseUsd")
        .or_else(|| v.pointer("/estimate/reservedUsd"))
        .and_then(Value::as_f64)
        .filter(|n| n.is_finite() && *n >= 0.0)
        .ok_or_else(unknown)
}
pub async fn quote(room: &RoomHandle, id: EventId) -> Result<Value, RoomError> {
    let state = RoomApi::state(room).await;
    let related = crate::causal::related(&state.events, id);
    state
        .events
        .iter()
        .rev()
        .filter(|e| related.contains(&e.base.id))
        .find_map(|e| {
            let v = serde_json::to_value(e).ok()?;
            v["kind"]
                .as_str()?
                .ends_with(".preflight")
                .then(|| v["payload"].get("base").unwrap_or(&v["payload"]).clone())
        })
        .ok_or_else(unknown)
}
pub async fn pending(room: &RoomHandle, id: EventId) -> Option<PendingPreflight> {
    let state = RoomApi::state(room).await;
    // Some room projections retain plan_json for an already admitted contest.
    // Only a live preflight state can be confirmed; free auto-admission must
    // never be confirmed a second time.
    let active = serde_json::to_value(state.room.active_contest.as_ref()?).ok()?;
    let inner = &active["state"];
    let status = inner
        .get("state")
        .or_else(|| inner.get("status"))?
        .as_str()?;
    if !matches!(status, "PREFLIGHT" | "AWAITING_CONFIRMATION" | "PREPARING") {
        return None;
    }

    let related_ids = crate::causal::related(&state.events, id);
    let related = state
        .events
        .iter()
        .filter(|e| related_ids.contains(&e.base.id))
        .filter_map(|e| {
            let v = serde_json::to_value(e).ok()?;
            let p = v["payload"].get("base").unwrap_or(&v["payload"]);
            p.get("contestId")
                .or_else(|| p.get("debateId"))
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .collect::<Vec<_>>();
    state.room.pending_preflights.into_iter().find(|p| match p {
        PendingPreflight::Question(_) => false,
        PendingPreflight::Contest(p) => related.contains(&p.contest_id.to_string()),
        PendingPreflight::Debate(p) => related.contains(&p.debate_id.to_string()),
    })
}
pub async fn resolve(room: &RoomHandle, p: &PendingPreflight, yes: bool) -> RequestResult {
    let request_id = EventId::new();
    room.submit(match p {
        PendingPreflight::Question(p) if yes => Request::QuestionConfirm {
            request_id,
            run_id: p.run_id,
            confirm: true,
        },
        PendingPreflight::Question(p) => Request::QuestionCancel {
            request_id,
            run_id: p.run_id,
        },
        PendingPreflight::Contest(p) if yes => Request::ContestConfirm {
            request_id,
            contest_id: p.contest_id,
            plan_id: p.plan_id,
        },
        PendingPreflight::Contest(p) => Request::ContestCancel {
            request_id,
            contest_id: p.contest_id,
            plan_id: p.plan_id,
        },
        PendingPreflight::Debate(p) if yes => Request::DebateConfirm {
            request_id,
            debate_id: p.debate_id,
            plan_id: p.plan_id,
        },
        PendingPreflight::Debate(p) => Request::DebateCancel {
            request_id,
            debate_id: p.debate_id,
            plan_id: p.plan_id,
        },
    })
    .await
}
pub fn accepted(result: &RequestResult) -> Result<EventId, RoomError> {
    match result {
        RequestResult::Accepted { request_id, .. }
        | RequestResult::PendingConfirmation { request_id, .. } => Ok(*request_id),
        RequestResult::Rejected { error: e, .. } => Err(error(e.code, e.text.as_str())),
        _ => Err(error(
            ErrorCode::INVALID_ENVELOPE,
            "Unexpected admission response. Cancel (recommended): leave the saved job paused. Inspect: squad export room.",
        )),
    }
}
pub fn show(
    output: &mut Output<'_>,
    label: &str,
    usd: f64,
    required: f64,
    limit: Option<f64>,
) -> Result<(), RoomError> {
    if output.json {
        output.record(json!({"type":"cost.quote","label":label,"worstCaseUsd":usd,"requiredUsd":required,"maxUsd":limit})).map_err(io_error)
    } else if !output.quiet {
        writeln!(
            output.stderr,
            "{label}: worst case ${usd:.6}; required budget ${required:.6}."
        )
        .map_err(io_error)
    } else {
        Ok(())
    }
}
pub fn terminal(output: &Output<'_>) -> bool {
    !output.json
        && !output.quiet
        && std::io::stdin().is_terminal()
        && std::io::stderr().is_terminal()
}
#[allow(clippy::too_many_arguments)]
pub async fn authorize(
    output: &mut Output<'_>,
    label: &str,
    usd: f64,
    required: f64,
    threshold: f64,
    limit: &mut Option<f64>,
    yes_paid: bool,
    first: bool,
) -> Result<bool, RoomError> {
    ceiling(required, *limit)?;
    show(output, label, usd, required, *limit)?;
    if usd == 0.0 {
        return Ok(true);
    }
    let terminal = terminal(output);
    if terminal && (first || usd > threshold) {
        loop {
            writeln!(output.stderr,"Run it{}: type run. Run with a ceiling: type ceiling <USD>. Use free models: type free to pause, then squad setup; start a new plan with --start-over and --max-usd 0, or resend with --max-usd 0. Cancel{}: type cancel.",if usd<=threshold {" (recommended)"}else{""},if usd>threshold {" (recommended)"}else{""}).map_err(io_error)?;
            let Some(answer) = crate::confirmation::line(output, "Choice: ", 128)
                .await
                .map_err(io_error)?
            else {
                return Ok(false);
            };
            let answer = answer.trim();
            if answer == "run" {
                return Ok(true);
            }
            if let Some(n) = answer
                .strip_prefix("ceiling ")
                .and_then(|n| n.parse::<f64>().ok())
                .filter(|n| n.is_finite() && *n >= 0.0)
            {
                ceiling(required, Some(n))?;
                *limit = Some(n);
                return Ok(true);
            }
            if matches!(answer, "free" | "cancel" | "") {
                return Ok(false);
            }
        }
    }
    if !terminal && usd > threshold && limit.is_none() && !yes_paid {
        return Err(error(
            ErrorCode::INVALID_COMMAND,
            format!(
                "{label} needs paid approval above the ${threshold:.6} threshold. Run with a ceiling (recommended): --max-usd {}. Explicit paid approval without a job ceiling: --yes-paid. Use free models: squad setup. Cancel: retain saved results. No provider request was dispatched.",
                flag_amount(required)
            ),
        ));
    }
    Ok(true)
}
fn literal_contest_preview(request: &Request) -> Option<Request> {
    use squad_protocol::parser::PlanSource;
    let Request::UserMessage { input, parsed, .. } = request else {
        return None;
    };
    if input.quote.is_some() || input.reply_to.is_some() {
        return None;
    }
    let (material, focus) = match parsed {
        ParsedInput::Tournament { prompt, .. } => (prompt, None),
        ParsedInput::Forge {
            brief, constraints, ..
        } => (brief, constraints.clone()),
        ParsedInput::NegativeNancy {
            source: PlanSource::Pasted { text },
            scope,
            ..
        }
        | ParsedInput::BlowItUp {
            source: PlanSource::Pasted { text },
            scope,
            ..
        } => (text, scope.clone()),
        _ => return None,
    };
    Some(Request::ContestPreview {
        input: input.clone(),
        parsed: parsed.clone(),
        material: material.clone(),
        focus,
    })
}

fn approval_refusal(
    output: &mut Output<'_>,
    request_id: Option<EventId>,
    caller_ceiling: bool,
) -> Result<Admission, RoomError> {
    use crate::failure::{PublicCause, PublicPhrase};
    let code = ErrorCode::COST_EXCEEDED_APPROVAL;
    let phrase = if caller_ceiling {
        PublicPhrase::QuoteCeiling
    } else {
        PublicPhrase::ApprovalQuoteRejected
    };
    output
        .public_error(request_id, code, &PublicCause::fixed(phrase))
        .map_err(io_error)?;
    Ok(Admission::Stopped(crate::explain::exit_code(code)))
}

fn replay_ceiling(micros: u64) -> Option<String> {
    use squad_core::admission::ceiling_from_usd;
    let decimal = format!("{}.{:06}", micros / 1_000_000, micros % 1_000_000);
    let value: f64 = decimal.parse().ok()?;
    if ceiling_from_usd(value).ok() == Some(micros) {
        return Some(decimal);
    }
    // The decimal can round just below its own microdollar boundary.
    // Only offer automatic approval when parsing the flag recovers the exact ceiling.
    let next = value.next_up();
    (ceiling_from_usd(next).ok() == Some(micros)).then(|| next.to_string())
}

struct ContestDraft {
    id: EventId,
    path: std::path::PathBuf,
    send_command: String,
    caller_cap: Option<f64>,
    raw_stdio: bool,
}

impl ContestDraft {
    fn show(
        &self,
        output: &mut Output<'_>,
        reviewed_ceiling: Option<u64>,
        chooser_follows: bool,
    ) -> Result<(), RoomError> {
        let ceiling = reviewed_ceiling
            .filter(|_| self.caller_cap.is_none())
            .and_then(replay_ceiling);
        let mut command = match &ceiling {
            Some(ceiling) => format!("{} --yes --max-usd {ceiling}", self.send_command),
            None => self.send_command.clone(),
        };
        if output.quiet {
            command.push_str(" --quiet");
        }
        if output.json {
            command.push_str(" --json");
        }
        if output.json {
            output
                .record(json!({"type":"contest.draft.saved","requestId":self.id,
                "draftPath":self.path,"resumeCommand":command}))
                .map_err(io_error)?;
        } else {
            use std::io::Write;
            let mut line = String::new();
            if let Some(micros) = reviewed_ceiling {
                if output.quiet {
                    line.push_str(&format!(
                        "Contest maximum: ${}.{:06} USD.\n",
                        micros / 1_000_000,
                        micros % 1_000_000
                    ));
                }
            } else if let Some(cap) = self.caller_cap {
                line.push_str(&format!("Your spending ceiling: ${cap} USD.\n"));
            }
            let action = if chooser_follows && ceiling.is_some() {
                "Replay command (approves a fresh quote and sends the draft up to the shown cap)"
            } else if chooser_follows {
                "Replay command"
            } else if ceiling.is_some() {
                "Approve a fresh quote up to the shown maximum (recommended)"
            } else {
                "Retry with the saved options"
            };
            line.push_str(&format!("Contest draft saved. {action}: {command}\n"));
            if chooser_follows && ceiling.is_some() {
                line.push_str(
                    "Running the replay command approves and sends a fresh quote up to the stated cap.\n",
                );
            }
            if ceiling.is_some() && output.quiet {
                line.push_str("Cancel: leave the saved draft without starting the contest.\n");
            }
            let writer = if output.quiet {
                &mut output.stderr
            } else {
                &mut output.stdout
            };
            writer.flush().map_err(io_error)?;
            if self.raw_stdio {
                if output.quiet {
                    std::io::stderr()
                        .lock()
                        .write_all(line.as_bytes())
                        .map_err(io_error)?;
                } else {
                    let mut stdout = std::io::stdout().lock();
                    stdout
                        .write_all(line.as_bytes())
                        .and_then(|()| stdout.flush())
                        .map_err(io_error)?;
                }
            } else {
                writer
                    .write_all(line.as_bytes())
                    .and_then(|()| writer.flush())
                    .map_err(io_error)?;
            }
        }
        output.stdout.flush().map_err(io_error)
    }
}

fn save_contest_draft(room: &DeferredRoom, args: &Send) -> Result<ContestDraft, RoomError> {
    use std::io::Write;
    let session = room.config.data_dir.canonicalize().map_err(io_error)?;
    let session_id = session
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| uuid::Uuid::parse_str(name).ok())
        .ok_or_else(|| {
            error(
                ErrorCode::INVALID_STATE_TRANSITION,
                "Cannot locate the saved session.",
            )
        })?;
    let root = session
        .parent()
        .and_then(std::path::Path::parent)
        .ok_or_else(|| {
            error(
                ErrorCode::INVALID_STATE_TRANSITION,
                "Cannot locate the data directory.",
            )
        })?;
    let id = EventId::new();
    let path = session.join(format!("contest-draft-{id}.txt"));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path).map_err(io_error)?;
    file.write_all(args.message.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(io_error)?;
    squad_store::document::sync_parent(&path).map_err(io_error)?;
    let quote_path =
        |path: &std::path::Path| format!("'{}'", path.to_string_lossy().replace("'", "'\\''"));
    let mut command = format!(
        "squad --data-dir {} -r {session_id} send --file {}",
        quote_path(root),
        quote_path(&path)
    );
    if let Some(env_file) = &room.replay_env_file {
        command.push_str(&format!(" --env-file {}", quote_path(env_file)));
    }
    if let Some(tokens) = args.tournament_entry_tokens {
        command.push_str(&format!(" --tournament-entry-tokens {tokens}"));
    }
    if let Some(cap) = args.max_usd {
        command.push_str(&format!(" --max-usd {cap}"));
    }
    for (enabled, flag) in [
        (args.yes && args.max_usd.is_some(), " --yes"),
        (args.yes_paid && args.max_usd.is_some(), " --yes-paid"),
        (args.verbose, " --verbose"),
        (room.replay_no_catalog_update, " --no-catalog-update"),
        (room.replay_skip_ping, " --no-ping"),
    ] {
        if enabled {
            command.push_str(flag);
        }
    }
    Ok(ContestDraft {
        id,
        path,
        send_command: command,
        caller_cap: args.max_usd,
        raw_stdio: room.replay_raw_stdio,
    })
}

async fn submit_contest_review(
    room: &DeferredRoom,
    preview: Request,
    args: &Send,
    output: &mut Output<'_>,
) -> Result<Admission, RoomError> {
    let draft = save_contest_draft(room, args)?;
    match room.gate.idle() {
        Ok(true) => room.gate.hold(),
        other => {
            draft.show(output, None, false)?;
            other?;
            return Err(error(
                ErrorCode::INVALID_STATE_TRANSITION,
                "An exact contest review needs an idle room. Finish or stop existing work before trying again.",
            ));
        }
    }
    let ceiling = match args
        .max_usd
        .map(squad_core::admission::ceiling_from_usd)
        .transpose()
    {
        Ok(ceiling) => ceiling,
        Err(_) => {
            draft.show(output, None, false)?;
            return Err(unknown());
        }
    };
    let quote = match room.room.quote_contest(preview, ceiling).await {
        Ok(quote) => quote,
        Err(error) => {
            draft.show(output, None, false)?;
            if error.code == ErrorCode::COST_EXCEEDED_APPROVAL {
                return approval_refusal(output, None, ceiling.is_some());
            }
            return Err(crate::adapter::error(error));
        }
    };
    let micros = quote.maximum_micros;
    if output.json {
        let mut record = serde_json::to_value(&quote).expect("contest quote serializes");
        record["type"] = json!("cost.quote");
        record["worstCaseUsd"] = json!(micros as f64 / 1_000_000.0);
        output.record(record).map_err(io_error)?;
    } else {
        writeln!(
            output.stdout,
            "Contest maximum: ${}.{:06} USD. Review {}.",
            micros / 1_000_000,
            micros % 1_000_000,
            quote.receipt_id
        )
        .map_err(io_error)?;
    }
    output.stdout.flush().map_err(io_error)?;
    let needs_review = micros > 0 && !(args.yes || args.yes_paid || ceiling.is_some());
    if needs_review {
        let chooser_follows = crate::confirmation::question_prompt_available(output);
        draft.show(output, Some(micros), chooser_follows)?;
        match crate::confirmation::read_question(output)
            .await
            .map_err(io_error)?
        {
            Some(true) => {}
            Some(false) => return Ok(Admission::Stopped(0)),
            None => {
                let code = ErrorCode::COST_EXCEEDED_APPROVAL;
                output
                    .public_error(
                        Some(quote.run_id),
                        code,
                        &crate::failure::PublicCause::fixed(
                            crate::failure::PublicPhrase::ContestDraftReview,
                        ),
                    )
                    .map_err(io_error)?;
                return Ok(Admission::Stopped(crate::explain::exit_code(code)));
            }
        }
    }
    let result = room.room.confirm_contest_quote(quote.receipt_id).await;
    if matches!(result, RequestResult::Accepted { .. }) {
        let _ = std::fs::remove_file(&draft.path);
        room.gate.allow(None);
    } else if !needs_review {
        draft.show(output, Some(micros), false)?;
    }
    Ok(Admission::submitted(result))
}

pub async fn bounded_send(
    room: &DeferredRoom,
    mut request: Request,
    args: &Send,
    output: &mut Output<'_>,
) -> Result<Admission, RoomError> {
    if args.no_wait {
        return Ok(Admission::submitted(room.submit_commit_only(request).await));
    }
    if let Some(preview) = literal_contest_preview(&request) {
        return submit_contest_review(room, preview, args, output).await;
    }
    if args.max_usd.is_none()
        && !matches!(
            &request,
            Request::UserMessage {
                parsed: ParsedInput::Message { .. },
                ..
            } | Request::QuestionStart {
                parsed: ParsedInput::Message { .. },
                ..
            } | Request::Retry { .. }
                | Request::Regen { .. }
                | Request::QuestionConfirm { .. }
                | Request::QuestionCancel { .. }
        )
    {
        room.gate.allow(None);
        return Ok(Admission::submitted(room.room.submit(request).await));
    }
    if !room.gate.idle()? {
        return Err(error(
            ErrorCode::INVALID_STATE_TRANSITION,
            "A bounded send requires an idle session. Finish or stop existing work (recommended): squad -r send /stop. Separate job: start a new session. Cancel: retain the current session.",
        ));
    }
    room.gate.hold();
    let limit = args.max_usd;
    match &mut request {
        Request::UserMessage {
            parsed: ParsedInput::Message { .. },
            preconfirmed,
            ..
        }
        | Request::QuestionStart {
            parsed: ParsedInput::Message { .. },
            preconfirmed,
            ..
        } => {
            *preconfirmed = false;
        }
        Request::Retry { .. } | Request::Regen { .. } => {}
        Request::QuestionConfirm { .. } | Request::QuestionCancel { .. } => {
            return Ok(Admission::submitted(room.submit(request).await));
        }
        Request::UserMessage {
            parsed: ParsedInput::QuestionFirst { .. },
            ..
        } => return Err(unknown()),
        Request::UserMessage { preconfirmed, .. } => {
            *preconfirmed = false;
            return bounded_mode(room, request, args, output, limit).await;
        }
        Request::Configure { .. }
        | Request::SetVars { .. }
        | Request::Stop { .. }
        | Request::Clear { .. } => {
            return Ok(Admission::submitted(room.room.submit(request).await));
        }
        _ => return Err(unknown()),
    }
    let ceiling_micros = limit
        .map(squad_core::admission::ceiling_from_usd)
        .transpose()
        .map_err(|_| {
            error(
                ErrorCode::INVALID_COMMAND,
                "The --max-usd amount cannot be represented in microdollars.",
            )
        })?;
    let result = room
        .room
        .submit_bounded_question(
            request,
            squad_core::room::QuestionAdmissionOptions {
                ceiling_micros,
                force_review: args.yes || args.yes_paid,
            },
        )
        .await;
    if let RequestResult::Rejected { request_id, error } = &result
        && error.code == ErrorCode::COST_EXCEEDED_APPROVAL
    {
        return approval_refusal(output, Some(*request_id), ceiling_micros.is_some());
    }
    if matches!(result, RequestResult::Accepted { .. }) {
        room.gate.allow(None);
    }
    Ok(Admission::submitted(result))
}
async fn bounded_mode(
    room: &DeferredRoom,
    request: Request,
    args: &Send,
    output: &mut Output<'_>,
    mut limit: Option<f64>,
) -> Result<Admission, RoomError> {
    let result = room.room.submit(request).await;
    if matches!(result, RequestResult::Rejected { .. }) {
        return Ok(Admission::submitted(result));
    }
    let id = accepted(&result)?;
    let p = pending(&room.room, id).await;
    let decision = async {
        let q = quote(&room.room, id).await?;
        let usd = bound(&q)?;
        authorize(
            output,
            "Mode",
            usd,
            usd,
            room.threshold,
            &mut limit,
            args.yes || args.yes_paid,
            false,
        )
        .await
    }
    .await;
    match decision {
        Ok(true) => {
            let result = if let Some(p) = p {
                resolve(&room.room, &p, true).await
            } else {
                result
            };
            if matches!(result, RequestResult::Rejected { .. }) {
                return Ok(Admission::submitted(result));
            }
            accepted(&result)?;
            room.gate.allow(None);
            Ok(Admission::submitted(result))
        }
        decision => {
            if let Some(p) = p {
                let _ = resolve(&room.room, &p, false).await;
            } else {
                let _ = room
                    .room
                    .submit_commit_only(Request::Stop {
                        request_id: EventId::new(),
                        target: None,
                    })
                    .await;
            }
            decision.map(|_| Admission::Stopped(0))
        }
    }
}

#[cfg(test)]
mod quote_refusal_tests {
    use super::*;

    #[test]
    fn draft_ceiling_round_trips_exact_microdollars() {
        for micros in [1, 249, 10_000, 999_999] {
            let flag = replay_ceiling(micros).unwrap();
            let value = flag.parse().unwrap();
            assert_eq!(
                squad_core::admission::ceiling_from_usd(value).unwrap(),
                micros
            );
        }
        assert!(replay_ceiling(i64::MAX as u64).is_none());
    }

    #[test]
    fn approval_refusal_keeps_its_code_with_or_without_caller_ceiling() {
        for caller_ceiling in [false, true] {
            let mut stdout = Vec::new();
            let mut stderr = Vec::new();
            let mut output = Output {
                json: true,
                quiet: false,
                stdout: &mut stdout,
                stderr: &mut stderr,
            };
            assert!(matches!(
                approval_refusal(&mut output, None, caller_ceiling).unwrap(),
                Admission::Stopped(8)
            ));
            let record: Value = serde_json::from_slice(&stdout).unwrap();
            assert_eq!(record["error"]["code"], "COST_EXCEEDED_APPROVAL");
            assert_eq!(record["error"]["cause"], "approval_required");
            assert_eq!(
                record["error"]["message"]
                    .as_str()
                    .unwrap()
                    .contains("--max-usd"),
                caller_ceiling
            );
            assert!(stderr.is_empty());
        }
    }
}
