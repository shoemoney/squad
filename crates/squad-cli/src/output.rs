use serde_json::{Value, json};
use squad_protocol::*;
use squad_tui::markdown::sanitize;
use std::io::{self, Write};

fn human_typed_report(kind: &str, value: &Value) -> Option<String> {
    macro_rules! report {
        ($ty:ty, $render:expr) => {
            serde_json::from_value::<$ty>(value.clone())
                .ok()
                .map($render)
        };
    }
    match kind {
        "blow_it_up.report" => report!(blow_it_up::BlowItUpReport, |r| {
            squad_core::export::blow_it_up::report_text(&r, false)
        }),
        "bass_ackwards_prd.report" => value.get("markdown").and_then(Value::as_str).map(|text| {
            squad_core::export::result::outcome_summary(text).unwrap_or_else(|| {
                "A PRD has been generated; the saved file contains the complete requirements."
                    .into()
            })
        }),
        "forecast.report" => report!(forecast::ForecastReport, |r| {
            squad_core::export::forecast::report_text(&r)
        }),
        "decide.report" => report!(decide::DecideReport, |r| {
            squad_core::export::decide::report_text(&r)
        }),
        "forge.report" => report!(forge::ForgeReport, |r| squad_core::export::forge::report(
            &r
        )),
        "negative_nancy.report" => report!(negative_nancy::NegativeNancyReport, |r| {
            squad_core::export::negative_nancy::report_text(&r, false)
        }),
        "rank.report" => report!(rank::RankReport, |r| squad_core::export::rank::report_text(
            &r, false
        )),
        "readback.report" => report!(readback::ReadbackReport, |r| {
            squad_core::export::readback::report_text(&r, false)
        }),
        "debug.report" => report!(debugging::DebuggingReport, |r| {
            squad_core::export::debugging::report_text(&r, false)
        }),
        "trace.report" => report!(trace::TraceReport, |r| {
            squad_core::export::trace::report_text(&r, false)
        }),
        "negotiate.report" => report!(negotiate::NegotiateReport, |r| {
            squad_core::export::negotiate::report(&r)
        }),
        _ => None,
    }
}

#[derive(Default)]
pub struct HumanContext {
    survey_claims: std::collections::BTreeMap<String, String>,
    survey_ballots: Vec<(bool, squad_protocol::SurveyVote)>,
    progress_shown: bool,
}

pub struct Output<'a> {
    pub quiet: bool,
    pub json: bool,
    pub stdout: &'a mut dyn Write,
    pub stderr: &'a mut dyn Write,
}
impl Output<'_> {
    pub fn human_pending(&mut self, pending: &parser::PendingHuman) -> io::Result<()> {
        if self.json {
            self.record(json!({"type":"contest.awaiting_human","contestId":pending.contest_id,"pending":pending}))
        } else {
            self.human_line(&format!(
                "{}: waiting for your answer.",
                squad_protocol::human::label(&pending.kind)
            ))?;
            for line in squad_tui::widgets::human_step::lines(pending) {
                writeln!(self.stdout, "{}", sanitize(&line))?;
            }
            Ok(())
        }
    }

    pub fn full_log(&mut self, path: &std::path::Path) -> io::Result<()> {
        if !self.quiet && !self.json {
            writeln!(
                self.stderr,
                "Full log: {}",
                sanitize(&path.display().to_string())
            )
        } else {
            Ok(())
        }
    }

    pub fn record(&mut self, mut value: Value) -> io::Result<()> {
        if value["type"] == "usage.total" {
            let charge = match (
                value["unknownCostCalls"].as_u64(),
                value["knownCostUsd"].as_f64(),
            ) {
                (Some(0), Some(cost)) if cost.is_finite() && cost >= 0.0 => {
                    crate::failure::Charge::Known(cost)
                }
                _ => crate::failure::Charge::Unknown,
            };
            value["chargeMessage"] = json!(crate::failure::charge_text(charge));
        }
        if value["type"] == "sessions"
            && let Some(sessions) = value["sessions"].as_array_mut()
        {
            for session in sessions
                .iter_mut()
                .filter(|session| session["damaged"] == true)
            {
                session["failure"] = json!(crate::failure::render_with_session(
                    ErrorCode::SESSION_NOT_FOUND,
                    "The selected session's store is damaged.",
                    session["id"].as_str()
                ));
            }
        }
        if value["type"] == "startup.model_checks" {
            for field in ["models", "droppedMembers"] {
                if let Some(models) = value[field].as_array_mut() {
                    for model in models {
                        if model["ok"] == false {
                            model["detail"] = json!(
                                serde_json::from_value::<squad_core::ping::PingResult>(
                                    model.clone()
                                )
                                .map(|check| check.line())
                                .unwrap_or_else(|_| {
                                    crate::failure::render(
                                        ErrorCode::MODEL_UNAVAILABLE,
                                        "The saved model check could not be read safely.",
                                    )
                                })
                            );
                        }
                        if let Some(fields) = model.as_object_mut() {
                            fields.remove("response");
                            fields.remove("readiness");
                        }
                    }
                }
            }
        }
        squad_protocol::public_failure::sanitize_cli_record(&mut value);
        self.record_presented(value)
    }

    // Only this module can bypass recursive error mapping, after error()/refusal()
    // have built their message from the boundary's fixed text and safe references.
    fn record_presented(&mut self, mut value: Value) -> io::Result<()> {
        // Version the CLI record. Public error text goes through the boundary.
        value["schemaVersion"] = json!(1);
        if value["type"] == "error"
            && let Some(error) = value.get_mut("error").and_then(Value::as_object_mut)
        {
            let code = error
                .get("code")
                .and_then(|code| serde_json::from_value(code.clone()).ok());
            error.entry("cause").or_insert_with(|| {
                json!(code.map_or(
                    crate::explain::MachineCause::OperationFailed,
                    crate::explain::machine_cause
                ))
            });
        }
        // JSON escapes C0, but serde leaves Unicode C1 controls literal. Escape
        // those too so terminal output stays safe and decoded records stay intact.
        writeln!(
            self.stdout,
            "{}",
            terminal_json(serde_json::to_string(&value)?)
        )
    }
    /// Account-wide daily quota is a paused operation, not an ordinary retry.
    pub fn free_quota(
        &mut self,
        id: EventId,
        error: &ErrorPayload,
        reset: Option<DateTime>,
    ) -> io::Result<()> {
        let reset_line = reset.map_or_else(
            || "The provider did not supply a reliable reset time.".to_owned(),
            |reset| {
                format!(
                    "Resets {}.",
                    reset
                        .with_timezone(&chrono::Local)
                        .format("%Y-%m-%d %H:%M:%S %Z (%:z)")
                )
            },
        );
        let wait = if reset.is_some() {
            "Wait (recommended): after reset, run squad -r to resume this session."
        } else {
            "Check the provider's quota before retrying (recommended). When requests are available, run squad -r to resume this session."
        };
        let message = format!(
            "Account daily free-request quota exhausted; completed work is saved. {reset_line}\n{wait}\nReview paid members: run squad -r and review a paid quote before approving.\nLeave: quit; completed work remains saved."
        );
        if self.json {
            self.record_presented(json!({"type":"error","requestId":id,"error":{
                "code":error.code,"message":message,"retryable":false,
                "cause":crate::explain::MachineCause::FreeQuotaExhausted,"quotaResetAt":reset,"resumeCommand":"squad -r"
            }}))
        } else if !self.quiet {
            writeln!(self.stderr, "{}", crate::presentation::text(&message))
        } else {
            Ok(())
        }
    }

    pub fn error(
        &mut self,
        id: Option<EventId>,
        code: ErrorCode,
        message: &str,
        retryable: bool,
    ) -> io::Result<()> {
        let _ = message;
        let message = crate::failure::render(code, "");
        self.presented_error(id, code, &message, retryable)
    }
    pub fn public_error(
        &mut self,
        id: Option<EventId>,
        code: ErrorCode,
        cause: &crate::failure::PublicCause,
    ) -> io::Result<()> {
        self.presented_error(id, code, &crate::failure::render_public(code, cause), false)
    }

    pub fn failure_cause(
        &mut self,
        id: Option<EventId>,
        code: ErrorCode,
        diagnostic: &str,
        retryable: bool,
        session: Option<&str>,
        public: Option<&crate::failure::PublicCause>,
    ) -> io::Result<()> {
        match public {
            Some(cause) => self.presented_error_with_reason(
                id,
                code,
                &crate::failure::render_public(code, cause),
                retryable,
                cause.machine_reason(),
            ),
            None => {
                let _ = diagnostic;
                self.presented_error(
                    id,
                    code,
                    &crate::failure::render_with_session(code, "", session),
                    retryable,
                )
            }
        }
    }
    pub fn argument_error(&mut self, error: &clap::Error) -> io::Result<()> {
        self.presented_error(
            None,
            ErrorCode::INVALID_COMMAND,
            &crate::failure::argument_message(error),
            false,
        )
    }
    fn presented_error(
        &mut self,
        id: Option<EventId>,
        code: ErrorCode,
        message: &str,
        retryable: bool,
    ) -> io::Result<()> {
        self.presented_error_with_reason(id, code, message, retryable, None)
    }

    fn presented_error_with_reason(
        &mut self,
        id: Option<EventId>,
        code: ErrorCode,
        message: &str,
        retryable: bool,
        reason: Option<&'static str>,
    ) -> io::Result<()> {
        if self.json {
            let mut value = json!({"type":"error","error":{"code":code,"cause":crate::explain::machine_cause(code),"message":message,"retryable":retryable}});
            if let Some(reason) = reason {
                value["error"]["reason"] = json!(reason);
            }
            let text = if message.is_empty() {
                "Request could not start"
            } else {
                message
            };
            if let Some(recovery) = squad_core::router::error(code, text).recovery {
                value["error"]["recovery"] =
                    serde_json::to_value(crate::failure::recovery(&recovery))?;
            }
            if let Some(id) = id {
                value["requestId"] = json!(id);
            }
            self.record_presented(value)
        } else {
            writeln!(self.stderr, "{}", crate::presentation::text(message))
        }
    }
    pub fn error_in_session(
        &mut self,
        id: Option<EventId>,
        code: ErrorCode,
        message: &str,
        retryable: bool,
        session: Option<&str>,
    ) -> io::Result<()> {
        if session.is_none() {
            return self.error(id, code, message, retryable);
        }
        let message = crate::failure::render_with_session(code, message, session);
        if self.json {
            let mut value = json!({"type":"error","error":{"code":code,"cause":crate::explain::machine_cause(code),"message":message,"retryable":retryable}});
            if let Some(id) = id {
                value["requestId"] = json!(id);
            }
            self.record_presented(value)
        } else {
            writeln!(self.stderr, "{}", crate::presentation::text(&message))
        }
    }
    pub fn plan_copy_failure(
        &mut self,
        session: Option<&str>,
        retained: &std::path::Path,
        destination: &std::path::Path,
        contest_id: ContestId,
        error: &io::Error,
    ) -> io::Result<()> {
        #[cfg(unix)]
        let symlink_refusal = error.raw_os_error() == Some(libc::ELOOP);
        #[cfg(not(unix))]
        let symlink_refusal = false;
        let cause = match error.kind() {
            io::ErrorKind::IsADirectory => "The requested destination is a directory.",
            _ if symlink_refusal => {
                "The requested destination path contains a symbolic link that Squad could not follow. Choose a regular path for the copy."
            }
            io::ErrorKind::NotFound => "The requested destination folder does not exist.",
            io::ErrorKind::PermissionDenied => "The requested destination is not writable.",
            _ => "Squad could not write the requested copy.",
        };
        let message = format!(
            "{cause} Your PRD is saved.\n1. Recommended: open the retained PRD.\n2. Copy it to a writable folder.\n3. Exit and keep the saved PRD."
        );
        if self.json {
            let mut command = vec!["squad".to_owned()];
            if let Some(session) = session {
                command.extend(["-r".to_owned(), session.to_owned()]);
            }
            command.extend([
                "export".to_owned(),
                "bass_ackwards_prd".to_owned(),
                contest_id.to_string(),
            ]);
            self.record_presented(json!({"type":"error","error":{
                "code":ErrorCode::DATA_DIR_NOT_WRITABLE,"message":message,"retryable":false,
                "sessionId":session,"contestId":contest_id,
                "recovery":{"action":"export","scope":"bass_ackwards_prd","contestId":contest_id,"command":command}
            }}))
        } else {
            writeln!(
                self.stderr,
                "{message}\nRequested destination: {}\nSaved PRD: {}",
                squad_tui::markdown::sanitize(&destination.to_string_lossy()),
                squad_tui::markdown::sanitize(&retained.to_string_lossy())
            )
        }
    }
    pub fn payload_error(&mut self, id: Option<EventId>, error: &ErrorPayload) -> io::Result<()> {
        self.presented_error(
            id,
            error.code,
            &crate::failure::render_payload(error),
            error.retryable,
        )
    }
    pub fn refusal(
        &mut self,
        id: EventId,
        error: &ErrorPayload,
        cause: Option<&crate::failure::PublicCause>,
    ) -> io::Result<()> {
        let message = if let Some(cause) = cause {
            crate::failure::render_public(error.code, cause)
        } else {
            format!(
                "{}\n{}",
                crate::failure::render(error.code, "")
                    .replace(squad_protocol::public_failure::UNKNOWN_CHARGE, ""),
                crate::failure::charge_text(crate::failure::Charge::NotStarted)
            )
        };
        if self.json {
            self.record_presented(json!({"type":"error", "requestId":id, "error":{"code":error.code,"cause":crate::explain::machine_cause(error.code),"message":message,"retryable":error.retryable,"recovery":error.recovery.as_ref().map(crate::failure::recovery)}}))
        } else {
            writeln!(self.stderr, "{}", crate::presentation::text(&message))
        }
    }
    pub(crate) fn question_review_refusal(
        &mut self,
        request_id: EventId,
        code: ErrorCode,
        run_id: EventId,
        reason: QuestionReviewReason,
    ) -> io::Result<()> {
        let what = match reason {
            QuestionReviewReason::Expired => "The question quote expired.",
            _ => "The question quote changed.",
        };
        let message = format!(
            "{what}\n1. Get a fresh quote (recommended): repeat the original squad send command without --yes.\n2. Cancel this review: squad -r send --cancel-question {run_id}.\n{}",
            crate::failure::charge_text(crate::failure::Charge::NotStarted),
        );
        if self.json {
            self.record_presented(json!({
                "type": "error",
                "requestId": request_id,
                "error": {
                    "code": code,
                    "cause": crate::explain::machine_cause(code),
                    "message": message,
                    "retryable": false,
                    "questionReview": { "runId": run_id, "reason": reason }
                }
            }))
        } else {
            writeln!(self.stderr, "{}", crate::presentation::text(&message))
        }
    }
    pub fn ack(
        &mut self,
        request_id: EventId,
        event_ids: Vec<EventId>,
        cursor: Option<Cursor>,
    ) -> io::Result<()> {
        if self.json {
            let mut value = json!({"type":"ack","requestId":request_id,"eventIds":event_ids});
            if let Some(cursor) = cursor {
                value["cursor"] = json!(cursor);
            }
            self.record(value)
        } else if !self.quiet {
            writeln!(self.stderr, "Accepted.")
        } else {
            Ok(())
        }
    }
    pub fn preflight(
        &mut self,
        request_id: EventId,
        preflight: &PendingPreflight,
    ) -> io::Result<()> {
        let (kind, mut value) = match preflight {
            PendingPreflight::Question(p) if !self.json => {
                let bound = p.quote.upper_bound_micros;
                return writeln!(
                    self.stdout,
                    "Question maximum: ${}.{:06} USD. Review {} (run {}, expires {}).",
                    bound / 1_000_000,
                    bound % 1_000_000,
                    p.receipt_id,
                    p.run_id,
                    p.expires_at,
                );
            }
            PendingPreflight::Question(p) => ("question".to_owned(), json!(p)),

            PendingPreflight::Debate(p) => ("debate".to_owned(), json!(p)),
            PendingPreflight::Contest(p) => (
                serde_json::to_value(p.kind)?
                    .as_str()
                    .unwrap_or("contest")
                    .to_owned(),
                json!(p),
            ),
        };
        if self.json {
            value["type"] = json!(format!("{kind}.preflight"));
            value["requestId"] = json!(request_id);
            self.record(value)
        } else {
            let estimate = match preflight {
                PendingPreflight::Question(_) => unreachable!(),
                PendingPreflight::Debate(p) => &p.estimate,
                PendingPreflight::Contest(p) => &p.estimate,
            };
            writeln!(
                self.stdout,
                "{kind} preflight: {} model calls; estimate {}; reserved {}; remaining {}",
                estimate.model_calls,
                squad_protocol::human_money::quote_usd(
                    estimate.estimated_usd,
                    estimate.reserved_usd,
                    estimate.remaining_usd
                )[0],
                squad_protocol::human_money::quote_usd(
                    estimate.estimated_usd,
                    estimate.reserved_usd,
                    estimate.remaining_usd
                )[1],
                squad_protocol::human_money::quote_usd(
                    estimate.estimated_usd,
                    estimate.reserved_usd,
                    estimate.remaining_usd
                )[2]
            )?;
            writeln!(
                self.stdout,
                "Search fees: Sonar Pro Search per request; unbounded fees refused."
            )?;
            match preflight {
                PendingPreflight::Question(_) => unreachable!(),
                PendingPreflight::Debate(p) => {
                    writeln!(
                        self.stdout,
                        "Rounds: {}; debaters: {}, {}; judge: {}",
                        p.rounds,
                        p.debaters[0],
                        p.debaters[1],
                        sanitize(p.judge_model.as_deref().unwrap_or("none"))
                    )?;
                    if let Some(warning) = &p.warning {
                        writeln!(self.stdout, "Warning: {}", sanitize(warning.as_str()))?;
                    }
                }
                PendingPreflight::Contest(p) => {
                    writeln!(
                        self.stdout,
                        "Participants: {}",
                        p.participants
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    )?;
                    self.reasoning_notes(&p.settings)?;
                    if let Some(field) = p.settings.get("defaultField") {
                        writeln!(
                            self.stdout,
                            "Default: first {} of your {} members. Add @all for everyone or name entrants with @mentions.",
                            field["selected"], field["available"]
                        )?;
                    }
                    if let Some(settings) = public_settings(&p.settings).as_object() {
                        for (key, value) in settings {
                            if value.is_boolean() || value.is_number() || value.is_string() {
                                self.human_line(&format!(
                                    "{}: {}",
                                    human_key(key),
                                    value
                                        .as_str()
                                        .map_or_else(|| value.to_string(), str::to_owned)
                                ))?;
                            } else if let Some(items) = value.as_array() {
                                self.human_line(&format!(
                                    "{}: {} saved inputs",
                                    human_key(key),
                                    items.len()
                                ))?;
                            }
                        }
                    }
                    if let Some(warning) = &p.warning {
                        writeln!(self.stdout, "Warning: {}", sanitize(warning.as_str()))?;
                    }
                }
            }
            Ok(())
        }
    }
    /// Members run with a lower reasoning effort than asked, in plain words.
    pub fn reasoning_notes(&mut self, settings: &serde_json::Value) -> io::Result<()> {
        for note in settings["reasoningNotes"].as_array().into_iter().flatten() {
            if let Some(note) = note.as_str() {
                writeln!(self.stdout, "Note: {}", sanitize(note))?;
            }
        }
        Ok(())
    }
    /// Human send output deliberately has no catch-all event serialization.
    /// Protocol receipts and provider diagnostics belong only to --json.
    pub fn human_event(
        &mut self,
        event: &CommittedEnvelope,
        latest_round: Option<u32>,
    ) -> io::Result<()> {
        self.human_event_with_context(event, latest_round, &mut HumanContext::default())
    }

    pub fn human_event_with_context(
        &mut self,
        event: &CommittedEnvelope,
        latest_round: Option<u32>,
        context: &mut HumanContext,
    ) -> io::Result<()> {
        if let EnvelopePayload::SystemNotice(notice) = &event.content
            && squad_protocol::billing::is_notice(notice.code.as_str())
        {
            // Money warnings stay visible even when ordinary progress is quiet.
            return writeln!(
                self.stderr,
                "{}",
                crate::presentation::text(notice.text.as_str())
            );
        }
        // Fast work can already be terminal when the durable page is read.
        // We still collect its result; do not require observing a transient state.
        if matches!(event.content, EnvelopePayload::WorkState(_))
            && !self.quiet
            && !context.progress_shown
        {
            writeln!(self.stderr, "Collecting results. Press Ctrl+C to cancel.")?;
            context.progress_shown = true;
        }
        if let EnvelopePayload::SurveyVote(vote) | EnvelopePayload::SurveyRevote(vote) =
            &event.content
        {
            context.survey_ballots.push((
                matches!(event.content, EnvelopePayload::SurveyRevote(_)),
                vote.clone(),
            ));
        }
        let value = serde_json::to_value(event)?;
        let kind = value["kind"].as_str().unwrap_or("");
        if matches!(
            &event.content,
            EnvelopePayload::GrillPlan(_)
                | EnvelopePayload::GrillAnswer(_)
                | EnvelopePayload::GrillComplete(_)
        ) {
            self.human_line(squad_core::export::advice::GRILL)?;
        }
        let payload = &value["payload"];
        let author = value["sender"].as_str().unwrap_or("system");
        if let EnvelopePayload::DebateRoundScore(score) = &event.content {
            let late = if latest_round.is_some_and(|round| round > score.round) {
                " (late)"
            } else {
                ""
            };
            let status = if score.scores.is_some() {
                "score"
            } else {
                "unscored"
            };
            self.human_line(&format!("Round {} {status}{late}:", score.round))?;
            if let Some(scores) = payload["scores"].as_object() {
                for (nick, score) in scores {
                    self.human_line(&format!(
                        "{nick}: {} — {}",
                        score["score"],
                        score["reason"].as_str().unwrap_or("")
                    ))?;
                }
            }
            if let Some(tally) = payload["tally"].as_object() {
                let totals = tally
                    .iter()
                    .map(|(nick, total)| format!("{nick}: {total}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                self.human_line(&format!("Tally: {totals}"))?;
            }
            return Ok(());
        }
        if let EnvelopePayload::ContestArtifact(artifact) = &event.content
            && !matches!(artifact.audience, Some(ArtifactAudience::Human))
        {
            return Ok(());
        }
        if kind == "contest.pick_requested" {
            if let Some(banner) = payload["banner"].as_str() {
                self.human_line(banner)?;
            }
            let names = payload["eligible"]
                .as_array()
                .map(|names| {
                    names
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            return self.human_line(&format!(
                "Choose {} members: {names}",
                payload["requiredPicks"].as_u64().unwrap_or(1)
            ));
        }
        if kind == "contest.picked"
            && let Some(names) = payload["nicks"].as_array()
        {
            return self.human_line(&format!(
                "Selected: {}",
                names
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if let EnvelopePayload::TournamentChampion(champion) = &event.content {
            return self.human_line(&format!("Champion: {}", champion.champion));
        }
        if let EnvelopePayload::TournamentResult(result) = &event.content {
            self.human_line(&format!(
                "{}: rank {}{}",
                result.entrant,
                result.rank,
                if result.survived {
                    "; advances"
                } else {
                    "; eliminated"
                }
            ))?;
            if let Some(critique) = &result.critique {
                self.human_line(critique)?;
            }
            return Ok(());
        }
        if let EnvelopePayload::ContestArtifact(artifact) = &event.content
            && artifact.artifact_kind.as_str() == "bass_ackwards_prd.saved"
            && matches!(artifact.audience, Some(ArtifactAudience::Human))
            && let Some(path) = artifact
                .body
                .as_ref()
                .and_then(|body| body["path"].as_str())
        {
            return writeln!(self.stdout, "PRD saved to {}", sanitize(path));
        }
        if let EnvelopePayload::ContestArtifact(artifact) = &event.content {
            let value = artifact.body.as_ref().unwrap_or(&artifact.data);
            if artifact.artifact_kind.as_str().starts_with("tune.") {
                return self.human_tune_artifact(artifact.artifact_kind.as_str(), value);
            }
            if let Some(report) = human_typed_report(artifact.artifact_kind.as_str(), value) {
                return self.human_line(&report);
            }
            return self.human_result(value);
        }
        match &event.content {
            EnvelopePayload::CrosscheckReport(report) => {
                self.human_line(squad_core::export::advice::CROSSCHECK)?;
                self.human_line("Crosscheck coverage report")?;
                for (index, item) in report.ledger.iter().enumerate() {
                    let topic = item
                        .cell
                        .items
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ");
                    if let Some(review) = item.ruling.as_ref().or(item.review.as_ref()) {
                        self.human_line(&format!(
                            "Check {}: {} · {topic}. {}",
                            index + 1,
                            squad_protocol::human::label(&review.status),
                            review.reason
                        ))?;
                        if let Some(fix) = &review.proposed_fix {
                            self.human_line(&format!("Proposed fix: {fix}"))?;
                        }
                    } else {
                        self.human_line(&format!("Check {}: open · {topic}", index + 1))?;
                    }
                }
                for risk in &report.residual_risks {
                    self.human_line(&format!(
                        "Residual risk: {}. Proposed fix: {}",
                        risk.case, risk.proposed_fix
                    ))?;
                }
                return Ok(());
            }
            EnvelopePayload::SurveyClaims(claims) => {
                for claim in &claims.extraction.claims {
                    context
                        .survey_claims
                        .insert(claim.id.clone(), claim.claim.clone());
                }
                return Ok(());
            }
            EnvelopePayload::SurveyReport(report) => {
                self.human_line(squad_core::export::advice::SURVEY)?;
                self.human_line("Survey claim map")?;
                for (label, entries) in [
                    ("Consensus", &report.report.consensus),
                    ("Contested", &report.report.contested),
                    ("Lone insight", &report.report.lone_insights),
                    ("Lone dissent", &report.report.lone_dissents),
                    ("Rejected outlier", &report.report.rejected_outliers),
                ] {
                    for entry in entries {
                        let claim = context
                            .survey_claims
                            .get(&entry.claim_id)
                            .map(String::as_str)
                            .unwrap_or("Claim text is retained in the full room export");
                        self.human_line(&format!("{label}: {claim}. {}", entry.explanation))?;
                        for (second, ballot) in &context.survey_ballots {
                            if ballot.contest_id != report.contest_id {
                                continue;
                            }
                            for vote in ballot
                                .ballot
                                .votes
                                .iter()
                                .filter(|vote| vote.claim_id == entry.claim_id)
                            {
                                self.human_line(&format!(
                                    "Recorded {} ballot @{}: {} — {}",
                                    if *second { "second" } else { "first" },
                                    ballot.voter,
                                    squad_protocol::human::label(&vote.vote),
                                    vote.reason
                                ))?;
                                if let Some(change) = &vote.change_evidence {
                                    self.human_line(&format!("Change evidence: {change}"))?;
                                }
                            }
                        }
                        self.human_line(&format!("Check next: {}", entry.settling_question))?;
                    }
                }
                self.human_line(&format!("Limitations: {}", report.report.limitations))?;
                return Ok(());
            }
            EnvelopePayload::ProbeReport(report) => {
                self.human_line("Probe decision tree")?;
                let steps = report
                    .data
                    .decision_tree
                    .nodes
                    .keys()
                    .enumerate()
                    .map(|(index, id)| (id.as_str(), index + 1))
                    .collect::<std::collections::BTreeMap<_, _>>();
                let step = |id: &str| {
                    steps.get(id).map_or_else(
                        || "unavailable step; inspect the full export".into(),
                        |number| format!("step {number}"),
                    )
                };
                self.human_line(&format!(
                    "Start at {}.",
                    step(report.data.decision_tree.root.as_str())
                ))?;
                for (id, node) in &report.data.decision_tree.nodes {
                    match node {
                        ProbeNode::Check {
                            measurement,
                            branches,
                            unexpected,
                            ..
                        } => {
                            self.human_line(&format!("{}: {measurement}", step(id)))?;
                            for (outcome, next) in branches {
                                self.human_line(&format!(
                                    "If {outcome}: go to {}.",
                                    step(next.as_str())
                                ))?;
                            }
                            self.human_line(&format!(
                                "Unexpected result: go to {}.",
                                step(unexpected.as_str())
                            ))?;
                        }
                        ProbeNode::Leaf {
                            remaining,
                            next_action,
                            reassess,
                        } => {
                            self.human_line(&format!(
                                "{}: {} possibilities remain. {next_action}{}",
                                step(id),
                                remaining.len(),
                                if *reassess {
                                    " Reassess the evidence."
                                } else {
                                    ""
                                }
                            ))?;
                        }
                    }
                }
                for limit in &report.data.limitations {
                    self.human_line(&format!("Limitation: {limit}"))?;
                }
                return Ok(());
            }
            EnvelopePayload::GrillQuestion(question) => {
                for (index, text) in question.questions.iter().enumerate() {
                    self.human_line(&format!(
                        "{} asks {} (question {}): {text}",
                        question.griller,
                        question.leader,
                        index + 1
                    ))?;
                }
                return Ok(());
            }
            EnvelopePayload::GrillAnswer(answer) => {
                for item in &answer.answers {
                    self.human_line(&format!(
                        "{} (answer {}): {}",
                        answer.leader,
                        item.question_index + 1,
                        item.answer
                    ))?;
                    if !item.plan_changes.is_empty() {
                        self.human_line(&format!("Plan changes: {}", item.plan_changes))?;
                    }
                }
                return Ok(());
            }
            _ => {}
        }
        match kind {
            "user.message" | "system.notice" | "work.state" | "budget.state" | "usage.record"
            | "presence" | "contest.step" => Ok(()),
            "message.final" | "agent.reply" | "case.ruling" => {
                if !self.quiet && matches!(event.content, EnvelopePayload::MessageFinal(_)) {
                    let mut provenance = squad_core::export::advice::Provenance::default();
                    provenance.observe(&event.content);
                    self.human_line(&provenance.line())?;
                }
                let text = payload["content"]
                    .as_str()
                    .or_else(|| payload["body"].as_str());
                if let Some(text) = text {
                    self.reply_line(&format!("{author}: {text}"))?;
                }
                Ok(())
            }
            "error" => {
                if let EnvelopePayload::Error(error) = &event.content {
                    writeln!(
                        self.stderr,
                        "{}",
                        crate::presentation::text(&committed_failure(error))
                    )
                } else {
                    Ok(())
                }
            }
            "tournament.entry" | "debate.turn" => {
                let speaker = payload["entrant"]
                    .as_str()
                    .or_else(|| payload["speaker"].as_str())
                    .unwrap_or(author);
                let outcome = &payload["outcome"];
                if outcome["status"].as_str() == Some("forfeit") {
                    return self.error(
                        None,
                        if outcome["reasonCode"] == "timeout" {
                            ErrorCode::PROVIDER_TIMEOUT
                        } else {
                            ErrorCode::PROVIDER_ERROR
                        },
                        "",
                        false,
                    );
                }
                let text = outcome["content"]
                    .as_str()
                    .or_else(|| outcome["text"].as_str());
                if let Some(text) = text {
                    self.reply_line(&format!("{speaker}: {text}"))?;
                }
                Ok(())
            }
            _ => {
                if kind.ends_with(".state") || kind == "contest.collecting" {
                    if !self.quiet
                        && let Some(status) = payload["status"]
                            .as_str()
                            .or_else(|| payload["state"].as_str())
                            .or_else(|| payload["question"].as_str())
                    {
                        writeln!(self.stderr, "{}", human_key(status))?;
                    }
                    return Ok(());
                }
                if let EnvelopePayload::CensusReport(report) = &event.content {
                    return self.human_line(&squad_core::export::census::report_text(report));
                }
                // Render public result prose, never identifiers or provider fields.
                // New protocol fields are hidden until explicitly supported here.
                self.human_result(payload)
            }
        }
    }

    fn human_tune_artifact(&mut self, kind: &str, value: &Value) -> io::Result<()> {
        match kind {
            "tune.candidate" => {
                if let Ok(candidate) = serde_json::from_value::<tune::TuneCandidate>(value.clone())
                {
                    let author = candidate
                        .author
                        .map_or_else(|| "Original prompt".into(), |nick| nick.to_string());
                    self.reply_line(&format!("{author}: {}", candidate.prompt))?;
                    for change in candidate.changes {
                        self.human_line(&format!("Change: {}. {}", change.what, change.why))?;
                    }
                    if candidate.incomplete {
                        self.human_line(&crate::failure::render(
                            ErrorCode::INTERNAL_ERROR,
                            "Tune evaluation did not finish.",
                        ))?;
                    }
                }
            }
            "tune.report" => {
                if let Ok(report) = serde_json::from_value::<tune::TuneReport>(value.clone()) {
                    self.human_line("Tune result")?;
                    self.human_line(&report.result_line)?;
                    self.human_line("Winning prompt:")?;
                    self.reply_line(&report.prompt)?;
                    if !report.diff.trim().is_empty() {
                        self.human_line("Changes:")?;
                        self.reply_line(&report.diff)?;
                    }
                } else {
                    self.human_line(&crate::failure::render(
                        ErrorCode::UNAVAILABLE,
                        "Tune result could not be read.",
                    ))?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn human_result(&mut self, value: &Value) -> io::Result<()> {
        if let Some(text) = value.as_str() {
            return self.human_line(text);
        }
        if let Some(items) = value.as_array() {
            for item in items {
                self.human_result(item)?;
            }
        } else if let Some(fields) = value.as_object() {
            if let (Some(low), Some(high)) = (fields.get("low"), fields.get("high")) {
                self.human_line(&format!("Estimate: {low} to {high}"))?;
            }
            for key in [
                "title",
                "content",
                "text",
                "body",
                "summary",
                "banner",
                "question",
                "report",
                "data",
                "findings",
                "recommendations",
                "skippedMembers",
                "caveat",
                "estimate",
                "unexpectedResult",
                "bands",
                "nicks",
                "answer",
                "rationale",
                "critique",
                "reason",
                "winner",
                "champion",
            ] {
                if let Some(value) = fields.get(key) {
                    if key == "skippedMembers" {
                        self.human_line("Unavailable members:")?;
                    }
                    self.human_result(value)?;
                }
            }
        }
        Ok(())
    }

    // Reply payloads may legitimately contain JSON or identifiers requested by
    // the user. They are not application-generated protocol records.
    fn reply_line(&mut self, text: &str) -> io::Result<()> {
        let width = crossterm::terminal::size().map_or(80, |(width, _)| usize::from(width.max(1)));
        self.human_line_at_width(text, width)
    }

    pub fn human_line(&mut self, text: &str) -> io::Result<()> {
        let width = crossterm::terminal::size().map_or(80, |(width, _)| usize::from(width.max(1)));
        self.human_line_at_width(&crate::presentation::document(text), width)
    }

    fn human_line_at_width(&mut self, text: &str, width: usize) -> io::Result<()> {
        let clean = sanitize(text);
        let lines = clean
            .lines()
            .map(ratatui::text::Line::from)
            .collect::<Vec<_>>();
        // The shared document wrapper reserves two cells at each edge. Remove
        // its padding while retaining its word and grapheme wrapping policy.
        for line in squad_tui::markdown::wrap_lines(&lines, width.max(1).saturating_add(4)) {
            for span in &line.spans[1..line.spans.len() - 1] {
                write!(self.stdout, "{}", span.content)?;
            }
            writeln!(self.stdout)?;
        }
        Ok(())
    }

    /// Serialize the shared event intact, including scores, unscored markers,
    /// tallies and mode-specific reports. No ephemeral deltas reach this method.
    pub fn event(&mut self, event: &CommittedEnvelope) -> io::Result<()> {
        self.event_with_round(event, None)
    }
    pub fn event_with_round(
        &mut self,
        event: &CommittedEnvelope,
        latest_round: Option<u32>,
    ) -> io::Result<()> {
        if let EnvelopePayload::ContestArtifact(a) = &event.content
            && a.artifact_kind.as_str() == "bass_ackwards_prd.saved"
            && matches!(a.audience, Some(ArtifactAudience::Human))
            && let Some(body) = &a.body
            && let (Some(filename), Some(path)) = (body["filename"].as_str(), body["path"].as_str())
        {
            return if self.json {
                self.record(json!({"type":"export.ready","scope":"bass_ackwards_prd","filename":filename,"path":path}))
            } else {
                writeln!(self.stdout, "PRD saved to {}", sanitize(path))
            };
        }
        if self.json {
            let value = json!({"type":"event","cursor":event.commit.seq,"event":event});
            self.record(value)
        } else {
            self.human_event(event, latest_round)
        }
    }
}

/// The committed error event has no durable send receipt. Discard legacy
/// transport hints that could claim no charge, then keep the producer's cause.
fn committed_failure(error: &ErrorPayload) -> String {
    use squad_protocol::public_failure::NOT_SENT;
    let mut rendered_error = error.clone();
    if rendered_error.provider_message.as_deref() == Some(NOT_SENT) {
        rendered_error.provider_message = None;
    }
    if rendered_error.text.as_str().contains(NOT_SENT)
        || rendered_error.text.as_str().contains("No request was sent")
    {
        rendered_error.text = squad_protocol::Text::diagnostic("Provider failure");
    }
    let rendered = crate::failure::render_payload(&rendered_error);
    if let Some(cause) = error
        .public_cause()
        .filter(|cause| !cause.proves_request_not_sent())
        && let Some((_, rest)) = rendered.split_once('\n')
    {
        return format!("{}\n{rest}", cause.sentence());
    }
    rendered
}

fn terminal_json(json: String) -> String {
    use std::fmt::Write as _;
    let mut output = String::with_capacity(json.len());
    for ch in json.chars() {
        if ('\u{80}'..='\u{9f}').contains(&ch) {
            let _ = write!(output, "\\u{:04x}", ch as u32);
        } else {
            output.push(ch);
        }
    }
    output
}

/// Plan settings without the frozen internals the store reads (per-attempt
/// reservation shares and per-step input bounds).
fn public_settings(settings: &serde_json::Value) -> serde_json::Value {
    let mut settings = settings.clone();
    if let Some(map) = settings.as_object_mut() {
        map.remove("attemptShares");
        map.remove("stepInputBounds");
        map.remove("reasoningNotes");
    }
    settings
}

/// Public setting/status names, including camelCase fields, as readable words.
fn human_key(key: &str) -> String {
    if key == key.to_ascii_uppercase() {
        return key.to_ascii_lowercase().replace(['_', '.'], " ");
    }
    let mut result = String::new();
    for (i, ch) in key.chars().enumerate() {
        if ch == '_' || ch == '.' {
            result.push(' ');
        } else {
            if i > 0 && ch.is_uppercase() {
                result.push(' ');
            }
            result.push(ch.to_ascii_lowercase());
        }
    }
    result
}

#[cfg(test)]
mod human_tests {
    use super::*;

    #[test]
    fn tune_keeps_named_proposals_and_winning_content_without_candidate_metadata() {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let mut output = Output {
            quiet: false,
            json: false,
            stdout: &mut stdout,
            stderr: &mut stderr,
        };
        output.human_tune_artifact("tune.candidate", &json!({"id":"candidate-private","parent":"private-parent","generation":1,"author":"alice","prompt":"{\"answer\":\"user data\"}","changes":[{"what":"Add precision","why":"Avoid incomplete answers","targets":["private-target"]}],"incomplete":false})).unwrap();
        output
            .human_tune_artifact(
                "tune.holdout",
                &json!({"winner":"private-holdout","scores":{"private-score":9}}),
            )
            .unwrap();
        output.human_tune_artifact("tune.report", &json!({"reason":"private-reason","resultLine":"Improved on unseen cases.","winner":"candidate-private","prompt":"42","diff":"--- original\n+++ tuned\n-41\n+42"})).unwrap();
        let text = String::from_utf8(stdout).unwrap();
        assert!(text.contains("alice: {\"answer\":\"user data\"}"), "{text}");
        assert!(text.contains("Avoid incomplete answers"), "{text}");
        assert!(text.contains("Winning prompt:\n42\n"), "{text}");
        assert!(text.contains("Changes:\n--- original"), "{text}");
        for private in [
            "candidate-private",
            "private-parent",
            "private-target",
            "private-holdout",
            "private-score",
            "private-reason",
        ] {
            assert!(!text.contains(private), "{text}");
        }
        assert!(stderr.is_empty());
    }

    #[test]
    fn human_wrap_preserves_graphemes_and_sanitizes_controls() {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let mut output = Output {
            quiet: false,
            json: false,
            stdout: &mut stdout,
            stderr: &mut stderr,
        };
        output
            .human_line_at_width("A 漢字 e\u{301} 😀 end\nsecond\x1b[31m line", 12)
            .unwrap();
        let text = String::from_utf8(stdout).unwrap();
        assert!(!text.contains('\x1b'));
        assert!(text.contains("e\u{301}"));
        assert!(text.contains("漢字"));
        assert!(text.contains("😀"));
        assert!(text.lines().count() >= 3, "{text}");
        for line in text.lines() {
            assert!(ratatui::text::Line::from(line).width() <= 12, "{line}");
        }
    }
}

#[cfg(test)]
mod plan_copy_tests {
    use super::*;

    #[test]
    fn retained_plan_reference_keeps_local_path_out_of_json() {
        let path = std::path::Path::new("/tmp/request body: project/private-title-prd.md");
        let directory = tempfile::tempdir().unwrap();
        let destination = directory.path().join("delivery-prd.md");
        std::fs::create_dir(&destination).unwrap();
        let artifact_id = ContestId::new();
        #[cfg(unix)]
        let error = {
            let error = crate::export::write_private_with_prompt(&destination, "fixture", false)
                .unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::IsADirectory);
            std::fs::remove_dir(&destination).unwrap();
            std::os::unix::fs::symlink(directory.path(), &destination).unwrap();
            error
        };
        #[cfg(not(unix))]
        let error = io::Error::from(io::ErrorKind::IsADirectory);
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        for json in [true, false] {
            Output {
                quiet: false,
                json,
                stdout: &mut stdout,
                stderr: &mut stderr,
            }
            .plan_copy_failure(
                Some("fixture-session"),
                path,
                &destination,
                artifact_id,
                &error,
            )
            .unwrap();
        }
        let record: Value = serde_json::from_slice(&stdout).unwrap();
        assert_eq!(record["error"]["contestId"], json!(artifact_id));
        assert!(record["error"].get("artifactId").is_none());
        assert_eq!(
            record["error"]["recovery"]["command"],
            json!([
                "squad",
                "-r",
                "fixture-session",
                "export",
                "bass_ackwards_prd",
                artifact_id.to_string()
            ])
        );
        assert_eq!(record["error"]["sessionId"], "fixture-session");
        let json = String::from_utf8(stdout).unwrap();
        assert!(!json.contains("request body: project"));
        assert!(!json.contains("private-title-prd.md"));
        assert!(!json.contains(destination.to_str().unwrap()));
        let human = String::from_utf8(stderr).unwrap();
        assert!(human.contains(path.to_str().unwrap()));
        assert!(human.contains(destination.to_str().unwrap()));
        assert!(human.contains("The requested destination is a directory."));
    }

    #[cfg(unix)]
    #[test]
    fn plan_copy_refuses_a_symlink_without_calling_it_a_directory() {
        let root = tempfile::tempdir().unwrap();
        let destination = root.path().join("delivery-prd.md");
        std::os::unix::fs::symlink(root.path(), &destination).unwrap();
        let error =
            crate::export::write_private_with_prompt(&destination, "fixture", false).unwrap_err();
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        Output {
            quiet: false,
            json: false,
            stdout: &mut stdout,
            stderr: &mut stderr,
        }
        .plan_copy_failure(
            Some("fixture-session"),
            &root.path().join("retained.md"),
            &destination,
            ContestId::new(),
            &error,
        )
        .unwrap();
        let human = String::from_utf8(stderr).unwrap();
        assert!(human.contains("contains a symbolic link"));
        assert!(human.contains("Choose a regular path for the copy."));
        assert!(!human.contains("The requested destination is a directory."));
    }
}
