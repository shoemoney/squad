use serde_json::{Value, json};
use squad_protocol::*;
use squad_tui::markdown::sanitize;
use std::io::{self, Write};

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
            writeln!(
                self.stdout,
                "{} · AWAITING_HUMAN · {}",
                pending.kind.as_str(),
                pending.contest_id
            )?;
            for line in squad_tui::widgets::human_step::lines(pending) {
                writeln!(self.stdout, "{}", sanitize(&line))?;
            }
            Ok(())
        }
    }

    pub fn record(&mut self, mut value: Value) -> io::Result<()> {
        // Version the CLI record, leaving nested shared protocol payloads intact.
        value["schemaVersion"] = json!(1);
        // JSON escapes C0, but serde leaves Unicode C1 controls literal. Escape
        // those too so terminal output stays safe and decoded records stay intact.
        writeln!(
            self.stdout,
            "{}",
            terminal_json(serde_json::to_string(&value)?)
        )
    }
    pub fn error(
        &mut self,
        id: Option<EventId>,
        code: ErrorCode,
        message: &str,
        retryable: bool,
    ) -> io::Result<()> {
        if self.json
            && let Ok(report) = serde_json::from_str::<squad_core::ping::PingReport>(message)
        {
            return self.record(json!({"type":"error","error":{"code":code,"message":"Model ping check failed. Run squad doctor or squad setup in a terminal.","retryable":retryable,"models":report.models,"freeModelsNotice":report.notice,"recovery":squad_core::router::error(code, "Model checks failed before generation").recovery}}));
        }
        let message = diagnostic(code, message);
        if self.json {
            let mut value = json!({"type":"error","error":{"code":code,"message":message,"retryable":retryable}});
            let text = if message.is_empty() {
                "Request could not start"
            } else {
                &message
            };
            if let Some(recovery) = squad_core::router::error(code, text).recovery {
                value["error"]["recovery"] = serde_json::to_value(recovery)?;
            }
            if let Some(id) = id {
                value["requestId"] = json!(id);
            }
            self.record(value)
        } else {
            writeln!(self.stderr, "{}", sanitize(&message))
        }
    }
    pub fn refusal(&mut self, id: EventId, error: &ErrorPayload, message: &str) -> io::Result<()> {
        if self.json {
            self.record(json!({"type":"error", "requestId":id, "error": { "code":error.code, "message":diagnostic(error.code, message), "retryable":error.retryable, "recovery":error.recovery }}))
        } else {
            self.error(Some(id), error.code, message, error.retryable)?;
            if let Some(recovery) = &error.recovery {
                for option in &recovery.options {
                    writeln!(
                        self.stderr,
                        "{} {}. {}",
                        if option.selected { ">" } else { " " },
                        sanitize(&option.key),
                        sanitize(&option.label)
                    )?;
                }
                writeln!(
                    self.stderr,
                    "No work started. Edit and resend, change models with squad setup, or exit."
                )?;
            }
            Ok(())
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
        } else if let Some(cursor) = cursor {
            writeln!(self.stdout, "Accepted (cursor {}).", cursor.get())
        } else {
            writeln!(self.stdout, "Accepted.")
        }
    }
    pub fn preflight(
        &mut self,
        request_id: EventId,
        preflight: &PendingPreflight,
    ) -> io::Result<()> {
        let (kind, mut value) = match preflight {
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
                PendingPreflight::Debate(p) => &p.estimate,
                PendingPreflight::Contest(p) => &p.estimate,
            };
            writeln!(
                self.stdout,
                "{kind} preflight: {} model calls; estimate ${:.2}; reserved ${:.2}; remaining ${:.2}",
                estimate.model_calls,
                estimate.estimated_usd,
                estimate.reserved_usd,
                estimate.remaining_usd
            )?;
            writeln!(
                self.stdout,
                "Search fees: Sonar Pro Search per request; unbounded fees refused."
            )?;
            match preflight {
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
                    writeln!(
                        self.stdout,
                        "Settings: {}",
                        terminal_json(serde_json::to_string_pretty(&public_settings(&p.settings))?)
                    )?;
                    if let Some(warning) = &p.warning {
                        writeln!(self.stdout, "Warning: {}", sanitize(warning.as_str()))?;
                    }
                }
            }
            Ok(())
        }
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
            self.record(json!({"type":"event","cursor":event.commit.seq,"event":event}))
        } else {
            let value = serde_json::to_value(event)?;
            let author = value["sender"].as_str().unwrap_or("system");
            let kind = value["kind"].as_str().unwrap_or("event");
            let payload = &value["payload"];
            let progress =
                kind.ends_with(".state") || kind == "contest.collecting" || kind == "presence";
            if self.quiet && progress {
                return Ok(());
            }
            let destination: &mut dyn Write = if progress || kind == "error" {
                self.stderr
            } else {
                self.stdout
            };
            if let EnvelopePayload::ContestArtifact(artifact) = &event.content
                && artifact.artifact_kind.as_str().ends_with(".report")
                && matches!(artifact.audience, Some(ArtifactAudience::Human))
            {
                return writeln!(
                    destination,
                    "{}",
                    sanitize(&serde_json::to_string_pretty(&artifact.body)?)
                );
            }
            if let EnvelopePayload::CensusReport(report) = &event.content {
                return writeln!(
                    destination,
                    "{}",
                    squad_core::export::census::report_text(report)
                );
            }
            if let EnvelopePayload::CensusState(state) = &event.content {
                return writeln!(
                    destination,
                    "CENSUS · pass {} · plan {} · {}",
                    state.pass,
                    state.plan_version,
                    squad_protocol::human::label(&state.status)
                );
            }
            if let EnvelopePayload::DebateRoundScore(score) = &event.content {
                let late = if latest_round.is_some_and(|round| round > score.round) {
                    " (late)"
                } else {
                    ""
                };
                let status = if score.scores.is_none() {
                    "unscored"
                } else {
                    "score"
                };
                return writeln!(
                    destination,
                    "Round {} {status}{late}: {}",
                    score.round,
                    terminal_json(serde_json::to_string_pretty(payload)?)
                );
            }
            if let Some(text) = squad_core::export::survey::render(&event.content) {
                return writeln!(destination, "{text}");
            }
            if kind == "message.final" {
                writeln!(
                    destination,
                    "{author}: {}",
                    sanitize(
                        payload["content"]
                            .as_str()
                            .or_else(|| payload["body"].as_str())
                            .unwrap_or("")
                    )
                )
            } else {
                // Field labels retain the owning round/step and attribution even
                // for late scores; committed values are never recomputed here.
                writeln!(
                    destination,
                    "{author} [{kind}] {}",
                    terminal_json(serde_json::to_string_pretty(payload)?)
                )
            }
        }
    }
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

fn diagnostic(code: ErrorCode, message: &str) -> String {
    if code == ErrorCode::DEBATE_TOPIC_MISMATCH {
        format!(
            "{message} Send one shared question to both debaters (for example, @alice @bob your question), wait for both replies, then request the debate."
        )
    } else {
        message.to_owned()
    }
}

/// Plan settings without the frozen internals the store reads (per-attempt
/// reservation shares and per-step input bounds).
fn public_settings(settings: &serde_json::Value) -> serde_json::Value {
    let mut settings = settings.clone();
    if let Some(map) = settings.as_object_mut() {
        map.remove("attemptShares");
        map.remove("stepInputBounds");
    }
    settings
}
