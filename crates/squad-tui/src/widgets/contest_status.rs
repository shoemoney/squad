//! Shared presentation of scripted contest progress: step labels, stable work
//! cards, retries, skipped members and stopped/failed/incomplete outcomes.
//! Everything shown is committed core state; no engine move runs in the client.
use squad_protocol::*;

pub fn move_label(m: &ContestMove) -> &'static str {
    match m {
        ContestMove::Collect => "collect",
        ContestMove::Pick => "pick",
        ContestMove::Fanout => "fan out",
        ContestMove::Turns => "turns",
        ContestMove::Judge => "judge",
        ContestMove::Tally => "tally",
        ContestMove::Barrier => "barrier",
        ContestMove::Report => "report",
    }
}
/// `Step 2 · fan out · 4 assignments`
pub fn step_label(step: &ContestStep) -> String {
    let n = step.assignments.len();
    let mut label = format!("Step {} · {}", step.ordinal, move_label(&step.move_name));
    if n > 0 {
        label.push_str(&format!(
            " · {n} assignment{}",
            if n == 1 { "" } else { "s" }
        ));
    }
    label
}
/// Visibility scope shown beside a step, so the human knows what members can see.
pub fn visibility_label(kind: ContestKind, step: &ContestStep) -> Option<&'static str> {
    let blind = matches!(step.move_name, ContestMove::Fanout);
    match kind {
        ContestKind::Census if blind && step.ordinal <= 1 => {
            Some("Blind: members cannot see one another's findings")
        }
        ContestKind::Crosscheck if blind && step.ordinal <= 1 => {
            Some("Plan hidden: inventory writers do not receive the plan")
        }
        ContestKind::Survey if blind => {
            Some("Blind: members receive claims without whole answers, authorship, or vote counts")
        }
        ContestKind::Probe if blind && step.ordinal <= 1 => {
            Some("Blind: checkers do not see explanations")
        }
        _ => None,
    }
}

/// One member's work in a step. Keyed by work id so the card never moves when
/// siblings finish, fail or retry.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkCard {
    pub work_id: WorkId,
    pub target: String,
    pub attempt: u32,
    pub status: WorkStatus,
    pub error: Option<String>,
}
impl WorkCard {
    pub fn from_event(w: &WorkStateEvent) -> Self {
        Self {
            work_id: w.work_id,
            target: match &w.target {
                Target::Member(n) => n.to_string(),
                other => format!("{other:?}").to_lowercase(),
            },
            attempt: w.attempt,
            status: w.status.clone(),
            error: w.error.as_ref().map(|e| {
                if w.contest_id.is_some() {
                    squad_core::contest_failure::reason(e)
                } else {
                    e.text.to_string()
                }
            }),
        }
    }
    pub fn line(&self) -> String {
        let status = match self.status {
            WorkStatus::Queued => "queued",
            WorkStatus::Running => "running",
            WorkStatus::Completed => "done",
            WorkStatus::Failed => "failed",
            WorkStatus::Cancelled => "stopped",
        };
        let retry = if self.attempt > 1 {
            format!(" · retry {}", self.attempt - 1)
        } else {
            String::new()
        };
        match &self.error {
            Some(e) if self.status == WorkStatus::Failed => {
                format!("{} · {status}{retry} · {e}", self.target)
            }
            _ => format!("{} · {status}{retry}", self.target),
        }
    }
    /// A newer attempt replaces an older one; stale events never regress a card.
    pub fn accepts(&self, next: &WorkCard) -> bool {
        next.attempt > self.attempt
            || (next.attempt == self.attempt
                && (self.status == next.status
                    || matches!(self.status, WorkStatus::Queued)
                    || (self.status == WorkStatus::Running && next.status != WorkStatus::Queued)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunOutcome {
    Running,
    Complete,
    Stopped,
    Failed,
    Cancelled,
}
pub fn outcome(state: &ContestState) -> RunOutcome {
    let word = match state {
        ContestState::Generic(s) => s.status.as_str().to_ascii_lowercase(),
        ContestState::Selection(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::Debate(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::Tournament(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::Census(s) => format!("{:?}", s.status).to_ascii_lowercase(),
        ContestState::Survey(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::Probe(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::Forge(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::Tune(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::BassAckwardsPrd(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::Forecast(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::Decide(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::Negotiate(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::BlowItUp(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::NegativeNancy(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::Readback(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::Debugging(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::Trace(s) => format!("{:?}", s.state).to_ascii_lowercase(),
        ContestState::Rank(s) => format!("{:?}", s.state).to_ascii_lowercase(),

        ContestState::Grill(s) => format!("{:?}", s.state).to_ascii_lowercase(),
    };
    match word.as_str() {
        "stopped" => {
            let value = serde_json::to_value(state).expect("serializable contest state");
            if value["state"]["terminalReason"]
                .as_str()
                .is_some_and(|r| r.to_ascii_lowercase().contains("cancel"))
            {
                RunOutcome::Cancelled
            } else {
                RunOutcome::Stopped
            }
        }
        "cancelled" | "canceled" => RunOutcome::Cancelled,
        "failed" | "rejected" | "expired" => RunOutcome::Failed,
        "complete" | "completed" | "completeunjudged" => RunOutcome::Complete,
        _ => RunOutcome::Running,
    }
}

/// Header line for a contest report. A stopped or failed run is incomplete and
/// never shows a completion or success message.
pub fn report_header(outcome: RunOutcome, skipped: &[String]) -> String {
    let base = match outcome {
        RunOutcome::Running => "Report in progress",
        RunOutcome::Complete if skipped.is_empty() => "Report complete",
        RunOutcome::Complete => "Report complete · some members skipped",
        RunOutcome::Stopped => "Stopped · incomplete report",
        RunOutcome::Failed => "Failed · incomplete report",
        RunOutcome::Cancelled => "Cancelled · no report",
    };
    if skipped.is_empty() {
        base.to_owned()
    } else {
        format!("{base} · skipped: {}", skipped.join(", "))
    }
}
/// Lines for one step: label, visibility and the stable work cards.
pub fn step_lines(kind: ContestKind, step: &ContestStep, cards: &[&WorkCard]) -> Vec<String> {
    let mut lines = vec![step_label(step)];
    lines.extend(visibility_label(kind, step).map(str::to_owned));
    lines.extend(cards.iter().map(|c| format!("  {}", c.line())));
    lines
}
/// Tally progress counts only applications the core committed.
pub fn tally_progress(applied: u32, total: u32) -> String {
    format!("tally {applied}/{total} applications committed")
}

/// A single terminal presentation contract, independent of the last engine phase.
/// Report bodies are projected separately; progress and executor state never enter here.
pub fn terminal_lines(state: &ContestState) -> Option<Vec<String>> {
    let result = outcome(state);
    let (heading, fallback, action) = match result {
        RunOutcome::Running => return None,
        RunOutcome::Complete => (
            "Complete",
            "The contest has finished.",
            "Save the result: /save",
        ),
        RunOutcome::Stopped => (
            "Stopped",
            "The contest ended before all work finished.",
            "Recommended: review retained evidence before another call. m: change models; new calls may cost money. q: keep work and return to room.",
        ),
        RunOutcome::Failed => (
            "Failed",
            "The contest could not produce a complete result.",
            "Recommended: review retained evidence before another call. m: change models; new calls may cost money. q: keep work and return to room.",
        ),
        RunOutcome::Cancelled => (
            "Cancelled",
            "The contest was cancelled before it finished.",
            "Recommended: review retained evidence before another call. m: change models; new calls may cost money. q: keep work and return to room.",
        ),
    };
    // All state variants share this public field; selection states have no reason.
    let value = serde_json::to_value(state).expect("serializable contest state");
    let reason = value["state"]["terminalReason"].as_str().unwrap_or("");
    let no_judge = reason == "MODEL_UNAVAILABLE" && matches!(state, ContestState::Debate(_));
    let explanation = match reason {
        // The core refuses a debate with this reason only when no model outside it can judge.
        _ if no_judge => "A debate needs a judge that is not debating.".into(),
        "JUDGE_INVALID_VERDICT" | "JUDGE_INVALID_MODE_OUTPUT" => {
            "The judge could not return a usable decision. Recommended: review retained answers; changing judges starts new potentially billable calls.".into()
        }
        "PROVIDER_ERROR" => "The model provider could not finish the request.".into(),
        "PROVIDER_TIMEOUT" => "The model timed out.".into(),
        "PROVIDER_NETWORK_ERROR" => "The connection dropped.".into(),
        "no_shared_done" | "insufficient_done" => {
            "The squad did not agree on completion criteria.".into()
        }
        "insufficient_comparisons" => {
            "Too few valid comparisons were returned to rank the items.".into()
        }
        "ranked" => "The accepted comparisons have been used to rank the items.".into(),
        "reported" => "The report is ready to review.".into(),
        "fusion_won" | "fusion won" => "The combined plan was selected.".into(),
        "" | "stopped" | "cancelled" | "completed" | "complete" => fallback.into(),
        other => serde_json::from_value::<squad_protocol::ErrorCode>(serde_json::Value::String(other.into())).ok()
            .map(|code| squad_protocol::public_failure::cause(code, None, "").to_owned())
            .unwrap_or_else(|| "The run ended without a recognized public explanation; retained evidence is kept.".into()),
    };
    let heading = if matches!(state, ContestState::Debate(s) if s.state == DebateStatus::CompleteUnjudged)
    {
        "Complete · unjudged"
    } else {
        heading
    };
    let action = if result == RunOutcome::Complete {
        format!("Save the result: {}", command("/save"))
    } else if no_judge {
        format!(
            "Draft kept for editing.\n\nRecommended: review retained evidence before another call.\n\n▶ Enter: send the edited draft as chat; new calls may cost money.\n\nModels: type {}, press Enter, then r to retry.\n\nCredits: open openrouter.ai/credits.\n\nEsc: dismiss · Ctrl+C: quit",
            command("/models")
        )
    } else {
        action.into()
    };
    let action = if result != RunOutcome::Complete {
        format!(
            "{action}\n{}",
            squad_protocol::public_failure::UNKNOWN_CHARGE
        )
    } else {
        action
    };
    Some(vec![heading.into(), explanation, action])
}

/// Only accepted human report fields are rendered after a terminal heading.
/// Reuse the export projections so private judge material cannot leak into cards.
pub fn terminal_report(payload: &EnvelopePayload) -> Option<String> {
    terminal_report_details(payload, false)
}
pub fn terminal_report_details(payload: &EnvelopePayload, details: bool) -> Option<String> {
    let EnvelopePayload::ContestArtifact(a) = payload else {
        return None;
    };
    if a.audience != Some(ArtifactAudience::Human) {
        return None;
    }
    let body = a.body.as_ref()?;

    macro_rules! report {
        ($ty:ty, $render:expr) => {{
            let report = serde_json::from_value::<$ty>(body.clone()).ok()?;
            Some(($render)(&report))
        }};
    }
    let rendered = match a.artifact_kind.as_str() {
        "forecast.report" => report!(
            forecast::ForecastReport,
            squad_core::export::forecast::report_text
        ),
        "rank.report" => report!(rank::RankReport, |r: &rank::RankReport| {
            let mut report = r.clone();
            if report.reason == "insufficient_comparisons" {
                report.reason = "Too few valid comparisons were returned to rank the items.".into();
            }
            squad_core::export::rank::report_text(&report, details)
        }),
        "forge.report" => report!(forge::ForgeReport, |r: &forge::ForgeReport| {
            if details {
                squad_core::export::forge::report(r)
            } else {
                format!(
                    "{}\n\n{}",
                    squad_core::export::forge::verdict_line(r),
                    r.body
                )
            }
        }),
        "decide.report" => report!(
            decide::DecideReport,
            squad_core::export::decide::report_text
        ),
        "negotiate.report" => report!(
            negotiate::NegotiateReport,
            squad_core::export::negotiate::report
        ),
        "blow_it_up.report" => report!(blow_it_up::BlowItUpReport, |r| {
            squad_core::export::blow_it_up::report_text(r, details)
        }),
        "negative_nancy.report" => report!(negative_nancy::NegativeNancyReport, |r| {
            squad_core::export::negative_nancy::report_text(r, details)
        }),
        "readback.report" => report!(readback::ReadbackReport, |r| {
            squad_core::export::readback::report_text(r, details)
        }),
        "debug.report" => report!(debugging::DebuggingReport, |r| {
            squad_core::export::debugging::report_text(r, details)
        }),
        "trace.report" => report!(trace::TraceReport, |r| {
            squad_core::export::trace::report_text(r, details)
        }),
        "bass_ackwards_prd.saved" => report!(
            bass_ackwards_prd::BassAckwardsPrdSaved,
            |r: &bass_ackwards_prd::BassAckwardsPrdSaved| format!("PRD saved to {}", r.path)
        ),
        "bass_ackwards_prd.report" => report!(
            bass_ackwards_prd::BassAckwardsPrdReport,
            |r: &bass_ackwards_prd::BassAckwardsPrdReport| r.markdown.clone()
        ),
        "tune.report" => report!(tune::TuneReport, |r: &tune::TuneReport| format!(
            "{}\n\n{}\n\n{}",
            r.result_line, r.prompt, r.diff
        )),
        _ => None,
    };
    rendered.map(|text| presentation_report_for(artifact_mode(a), &text))
}

/// Public state identity, without allocating a JSON projection.
pub fn identity(state: &ContestState) -> (ContestId, u64, ContestKind) {
    macro_rules! fields {
        ($s:expr, $kind:expr) => {
            ($s.contest_id, $s.state_version, $kind)
        };
    }
    match state {
        ContestState::Generic(s) => fields!(s, s.kind),
        ContestState::Selection(s) => fields!(s, s.kind),
        ContestState::Debate(s) => (s.debate_id, s.state_version, ContestKind::Debate),
        ContestState::Tournament(s) => fields!(s, ContestKind::Tournament),
        ContestState::Census(s) => fields!(s, ContestKind::Census),
        ContestState::Survey(s) => fields!(s, ContestKind::Survey),
        ContestState::Probe(s) => fields!(s, ContestKind::Probe),
        ContestState::Grill(s) => fields!(s, ContestKind::Grill),
        ContestState::Forge(s) => fields!(s, ContestKind::Forge),
        ContestState::Tune(s) => fields!(s, ContestKind::Tune),
        ContestState::BassAckwardsPrd(s) => fields!(s, ContestKind::BassAckwardsPrd),
        ContestState::Forecast(s) => fields!(s, ContestKind::Forecast),
        ContestState::Decide(s) => fields!(s, ContestKind::Decide),
        ContestState::Negotiate(s) => fields!(s, ContestKind::Negotiate),
        ContestState::BlowItUp(s) => fields!(s, ContestKind::BlowItUp),
        ContestState::NegativeNancy(s) => fields!(s, ContestKind::NegativeNancy),
        ContestState::Readback(s) => fields!(s, ContestKind::Readback),
        ContestState::Debugging(s) => fields!(s, ContestKind::Debugging),
        ContestState::Trace(s) => fields!(s, ContestKind::Trace),
        ContestState::Rank(s) => fields!(s, ContestKind::Rank),
    }
}

/// Scope names come from the protocol inventory used by the export parser.
pub(crate) fn command(name: &str) -> &'static str {
    squad_protocol::parser::SLASH_COMMANDS
        .iter()
        .find_map(|(command, _)| (*command == name).then_some(*command))
        .expect("terminal action must exist in the parser inventory")
}
/// Registered artifact types identify legacy reports whose optional kind is absent.
/// Report prose and topic headings never supply mode identity.
pub(crate) fn artifact_mode(a: &ContestArtifact) -> Option<ContestKind> {
    let declared = a
        .artifact_kind
        .as_str()
        .split_once('.')
        .and_then(|(mode, _)| {
            serde_json::from_value::<ContestKind>(serde_json::Value::String(mode.into())).ok()
        });
    match (a.kind, declared) {
        (Some(metadata), Some(declared)) if metadata != declared => None,
        (metadata, declared) => metadata.or(declared),
    }
}

/// Whether an older result card must name its owning contest in an export.
pub fn export_needs_id(session: &crate::session::Session, state: &ContestState) -> bool {
    let (id, _, kind) = identity(state);
    let latest = session.snapshot.events.iter().rev().find_map(|event| {
        let (owner, mode) = match &event.content {
            EnvelopePayload::ContestState(s) => {
                let (id, _, kind) = identity(s);
                (id, kind)
            }
            EnvelopePayload::DebateState(s) => (s.debate_id, ContestKind::Debate),
            EnvelopePayload::TournamentState(s) => (s.contest_id, ContestKind::Tournament),
            EnvelopePayload::CensusState(s) => (s.contest_id, ContestKind::Census),
            EnvelopePayload::SurveyState(s) => (s.contest_id, ContestKind::Survey),
            EnvelopePayload::ProbeState(s) => (s.contest_id, ContestKind::Probe),
            EnvelopePayload::GrillState(s) => (s.contest_id, ContestKind::Grill),
            EnvelopePayload::ForgeState(s) => (s.contest_id, ContestKind::Forge),
            EnvelopePayload::TuneState(s) => (s.contest_id, ContestKind::Tune),
            EnvelopePayload::BassAckwardsPrdState(s) => {
                (s.contest_id, ContestKind::BassAckwardsPrd)
            }
            EnvelopePayload::ForecastState(s) => (s.contest_id, ContestKind::Forecast),
            EnvelopePayload::DecideState(s) => (s.contest_id, ContestKind::Decide),
            EnvelopePayload::NegotiateState(s) => (s.contest_id, ContestKind::Negotiate),
            EnvelopePayload::BlowItUpState(s) => (s.contest_id, ContestKind::BlowItUp),
            EnvelopePayload::NegativeNancyState(s) => (s.contest_id, ContestKind::NegativeNancy),
            EnvelopePayload::ReadbackState(s) => (s.contest_id, ContestKind::Readback),
            EnvelopePayload::DebuggingState(s) => (s.contest_id, ContestKind::Debugging),
            EnvelopePayload::TraceState(s) => (s.contest_id, ContestKind::Trace),
            EnvelopePayload::RankState(s) => (s.contest_id, ContestKind::Rank),
            EnvelopePayload::CrosscheckState(s) => (s.contest_id, ContestKind::Crosscheck),
            _ => return None,
        };
        (mode == kind).then_some(owner)
    });
    latest.is_some_and(|latest| latest != id)
}
/// Bare mode exports address that mode's latest contest; older cards name their owner.
pub fn export_action(session: &crate::session::Session, state: &ContestState) -> String {
    let (id, _, kind) = identity(state);
    let base = format!("{} {}", command("/export"), kind.as_str());
    if export_needs_id(session, state) {
        format!("{base} {id}")
    } else {
        base
    }
}
/// The result action shared by the outcome bar and contextual recovery help.
pub fn result_action(session: &crate::session::Session, state: &ContestState) -> String {
    let (id, _, _) = identity(state);
    let view = session.contests.get(&id);
    let has_result = outcome(state) == RunOutcome::Complete
        || matches!(state, ContestState::Selection(s) if !s.answers.is_empty())
        || view.is_some_and(|v| {
            !v.artifacts.is_empty()
                || !v.reports.is_empty()
                || v.work.values().any(|w| w.status == WorkStatus::Completed)
                || session.transcript.cards.values().any(|c| {
                    !c.text.trim().is_empty() && c.work_id.is_some_and(|w| v.work.contains_key(&w))
                })
        })
        || session.snapshot.context.records.iter().any(|r| {
            r.contest_id == Some(id)
                && matches!(r.author, Actor::Member(_))
                && !r.content.trim().is_empty()
        });
    if has_result {
        command("/save").into()
    } else {
        export_action(session, state)
    }
}
/// Modes whose renderer has a distinct expanded evidence view.
pub fn has_details(state: &ContestState) -> bool {
    matches!(
        identity(state).2,
        ContestKind::Debate
            | ContestKind::Tournament
            | ContestKind::Grill
            | ContestKind::Census
            | ContestKind::Survey
            | ContestKind::Probe
            | ContestKind::Forge
            | ContestKind::BassAckwardsPrd
            | ContestKind::Decide
            | ContestKind::BlowItUp
            | ContestKind::NegativeNancy
            | ContestKind::Readback
            | ContestKind::Debugging
            | ContestKind::Trace
            | ContestKind::Rank
    )
}
pub fn any_details(session: &crate::session::Session) -> bool {
    // Typed setup events can publish a live widget before its first state event.
    session
        .transcript
        .cards
        .values()
        .any(|card| card.author != Actor::Me && crate::transcript::structured_body(&card.text))
        || !session.provider_limit_details().is_empty()
        || !session.debates.is_empty()
        || !crate::failure_groups::collapse(session, false)
            .leaders
            .is_empty()
        || !session.grills.is_empty()
        || !session.tournaments.is_empty()
        || !session.census.is_empty()
        || !session.probes.is_empty()
        || session.contests.values().any(|c| c.survey.is_some())
        || session
            .contests
            .values()
            .filter_map(|c| c.state.as_ref())
            .any(has_details)
}
pub fn action_row(session: &crate::session::Session, state: &ContestState) -> String {
    let action = result_action(session, state);
    let export = export_action(session, state);
    let result = if action == command("/save") {
        format!("{action} · {export}")
    } else {
        action
    };
    let details = crate::help::bindings::key(crate::help::bindings::Action::Detail);
    if has_details(state) {
        format!("{result} · {details} details")
    } else {
        result
    }
}

pub(crate) fn event_contest_id(payload: &EnvelopePayload) -> Option<ContestId> {
    Some(match payload {
        EnvelopePayload::DebateState(s) => s.debate_id,
        EnvelopePayload::TournamentState(s) => s.contest_id,
        EnvelopePayload::CensusState(s) => s.contest_id,
        EnvelopePayload::SurveyState(s) => s.contest_id,
        EnvelopePayload::ProbeState(s) => s.contest_id,
        EnvelopePayload::GrillState(s) => s.contest_id,
        EnvelopePayload::ForgeState(s) => s.contest_id,
        EnvelopePayload::TuneState(s) => s.contest_id,
        EnvelopePayload::BassAckwardsPrdState(s) => s.contest_id,
        EnvelopePayload::ForecastState(s) => s.contest_id,
        EnvelopePayload::DecideState(s) => s.contest_id,
        EnvelopePayload::NegotiateState(s) => s.contest_id,
        EnvelopePayload::BlowItUpState(s) => s.contest_id,
        EnvelopePayload::NegativeNancyState(s) => s.contest_id,
        EnvelopePayload::ReadbackState(s) => s.contest_id,
        EnvelopePayload::DebuggingState(s) => s.contest_id,
        EnvelopePayload::TraceState(s) => s.contest_id,
        EnvelopePayload::RankState(s) => s.contest_id,
        EnvelopePayload::CrosscheckState(s) => s.contest_id,
        EnvelopePayload::ContestState(s) => identity(s).0,
        _ => return None,
    })
}

pub(crate) fn is_contest_control(text: &str) -> bool {
    let text = text.trim_start();
    ["/answer", "/continue", "/stop", "/accept", "/cancel"]
        .iter()
        .any(|cmd| {
            text == *cmd
                || text
                    .strip_prefix(cmd)
                    .is_some_and(|tail| tail.starts_with(char::is_whitespace))
        })
}

pub fn latest_contest(session: &crate::session::Session) -> Option<ContestId> {
    if let Some(state) = &session.snapshot.context.active_contest
        && crate::session::contest_active(state)
    {
        return Some(identity(state).0);
    }
    for event in session.snapshot.events.iter().rev() {
        if let EnvelopePayload::UserMessage(m) = &event.content {
            if is_contest_control(m.input.text.as_str()) {
                continue;
            }
            return None;
        }
        if let Some(id) = event_contest_id(&event.content) {
            return Some(id);
        }
    }
    None
}

/// Collapse diagnostics without discarding the full report available through Details.
pub fn compact_report(text: &str) -> String {
    compact_rows(text)
        .into_iter()
        .filter(|row| row.text.trim() != ".")
        .map(|row| row.text)
        .collect::<Vec<_>>()
        .join("\n")
}
/// Fit file locators only when painting; the report retains its usable path.
pub fn compact_report_for_width(text: &str, width: usize) -> String {
    compact_report(text)
        .lines()
        .map(|line| {
            for prefix in ["PRD saved to ", "Saved report: "] {
                if let Some(path) = line.strip_prefix(prefix) {
                    let shown = crate::startup::path_line(
                        std::path::Path::new(path),
                        width.saturating_sub(prefix.len()),
                    );
                    return format!("{prefix}{shown}");
                }
            }
            line.to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

struct CompactRow {
    source: usize,
    text: String,
    redactions: Vec<std::ops::Range<usize>>,
}
fn compact_rows(text: &str) -> Vec<CompactRow> {
    compact_rows_policy(text, true)
}
fn compact_rows_policy(text: &str, collapse: bool) -> Vec<CompactRow> {
    let mut visible = Vec::new();
    let mut hidden = false;
    for (source, line) in text.lines().enumerate() {
        // File locators must remain usable, including their UUID path components.
        if collapse && (line.starts_with("PRD saved to ") || line.starts_with("Saved report: ")) {
            visible.push(CompactRow {
                source,
                text: line.to_owned(),
                redactions: vec![],
            });
            continue;
        }
        let heading = line.trim_start_matches('#').trim();
        if collapse
            && [
                "Complete attributed question-and-answer appendix",
                "Borda",
                "Provenance",
                "Steals and fatal flaws",
                "Judge reasons and seams",
                "CYCLES",
                "Prediction matrix",
                "Dropped check",
                "Chao1 provenance",
                "Split pairs:",
                "Skipped",
                "Diagnostics",
                "Checks and provenance",
            ]
            .iter()
            .any(|prefix| heading.starts_with(prefix))
        {
            hidden = true;
        }
        if hidden
            && [
                "Decision tree",
                "Final spec",
                "ORDER",
                "Limitations",
                "Discovery curve",
            ]
            .iter()
            .any(|h| heading.starts_with(h))
        {
            hidden = false;
        }
        if !hidden {
            let words = line.split_inclusive(|c: char| !(c.is_ascii_hexdigit() || c == '-'));
            let mut clean = String::new();
            let mut redactions = Vec::new();
            let mut offset = 0;
            for word in words {
                let token = word.trim_end_matches(|c: char| !(c.is_ascii_hexdigit() || c == '-'));
                if token.len() == 36
                    && token.bytes().enumerate().all(|(i, b)| {
                        if [8, 13, 18, 23].contains(&i) {
                            b == b'-'
                        } else {
                            b.is_ascii_hexdigit()
                        }
                    })
                {
                    redactions.push(offset..offset + token.len());
                    clean.push_str("item");
                    clean.push_str(&word[token.len()..]);
                } else {
                    clean.push_str(word);
                }
                offset += word.len();
            }
            visible.push(CompactRow {
                source,
                text: clean,
                redactions,
            });
        }
    }
    visible
}

/// Keep semantic styling while collapsing report sections and replacing identifiers.
pub fn compact_styled_report(
    lines: &[ratatui::text::Line<'static>],
) -> Vec<ratatui::text::Line<'static>> {
    compact_styled_report_for_width(lines, 52)
}

pub fn compact_styled_report_for_width(
    lines: &[ratatui::text::Line<'static>],
    width: usize,
) -> Vec<ratatui::text::Line<'static>> {
    styled_rows_policy(lines, width, true)
}
/// Remove machine identifiers from live widgets without changing their row geometry.
/// F7 retains the original rows and export commands.
pub fn human_styled_rows(
    lines: &[ratatui::text::Line<'static>],
) -> Vec<ratatui::text::Line<'static>> {
    styled_rows_policy(lines, usize::MAX, false)
}
fn styled_rows_policy(
    lines: &[ratatui::text::Line<'static>],
    width: usize,
    collapse: bool,
) -> Vec<ratatui::text::Line<'static>> {
    use ratatui::text::Span;
    let mut source = Vec::new();
    for line in lines {
        if !line.spans.iter().any(|span| span.content.contains('\n')) {
            source.push(line.clone());
            continue;
        }
        let mut row = line.clone();
        row.spans.clear();
        for span in &line.spans {
            for (index, part) in span.content.split('\n').enumerate() {
                if index > 0 {
                    source.push(row);
                    row = line.clone();
                    row.spans.clear();
                }
                row.spans.push(Span::styled(part.to_owned(), span.style));
            }
        }
        source.push(row);
    }
    let text = source
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    compact_rows_policy(&text, collapse)
        .into_iter()
        .map(|mut row| {
            if collapse {
                row.text = compact_report_for_width(&row.text, width);
            }
            let mut line = source[row.source].clone();
            if line.to_string() != row.text {
                if row.redactions.is_empty() {
                    return ratatui::text::Line::styled(row.text, line.style);
                }
                let mut spans = Vec::new();
                let mut offset = 0;
                for span in &line.spans {
                    let end = offset + span.content.len();
                    let mut cursor = 0;
                    for range in &row.redactions {
                        if range.end <= offset || range.start >= end {
                            continue;
                        }
                        let start = range.start.saturating_sub(offset);
                        if start > cursor {
                            spans.push(Span::styled(
                                span.content[cursor..start].to_owned(),
                                span.style,
                            ));
                        }
                        if range.start >= offset {
                            spans.push(Span::styled("item", span.style));
                        }
                        cursor = range.end.saturating_sub(offset).min(span.content.len());
                    }
                    if cursor < span.content.len() {
                        spans.push(Span::styled(span.content[cursor..].to_owned(), span.style));
                    }
                    offset = end;
                }
                line.spans = spans;
            }
            line
        })
        .collect()
}

/// Concise mode-owned result vocabulary; precision belongs to Details.
pub fn owned_summary(kind: ContestKind, text: &str) -> String {
    let label = match kind {
        ContestKind::Debate => "Winner",
        ContestKind::Tournament => "Champion",
        ContestKind::Grill => "Revised plan",
        ContestKind::Census => "Findings",
        ContestKind::Crosscheck => "Coverage",
        ContestKind::Survey => "Claim map",
        ContestKind::Probe => "Diagnostic brief",
        ContestKind::Forge => "Deliverable",
        ContestKind::Tune => "Winning prompt",
        ContestKind::BassAckwardsPrd => "Final spec",
        ContestKind::Forecast => "Pooled probability",
        ContestKind::Decide => "Winner",
        ContestKind::Negotiate => "Opening",
        ContestKind::BlowItUp => "Surviving attack",
        ContestKind::NegativeNancy => "Surviving attack",
        ContestKind::Readback => "Final reading",
        ContestKind::Debugging => "Next test",
        ContestKind::Trace => "Supported claims",
        ContestKind::Rank => "Top choice",
    };
    let mut rounded = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() {
            let mut number = String::from(c);
            while chars
                .peek()
                .is_some_and(|c| c.is_ascii_digit() || *c == '.')
            {
                number.push(chars.next().unwrap());
            }
            if number.contains('.')
                && !number.ends_with('.')
                && let Ok(value) = number.parse::<f64>()
            {
                rounded.push_str(
                    format!("{value:.2}")
                        .trim_end_matches('0')
                        .trim_end_matches('.'),
                );
            } else {
                rounded.push_str(&number);
            }
        } else {
            rounded.push(c);
        }
    }
    if rounded.starts_with(&format!("{label}:")) {
        rounded
    } else {
        format!("{label}: {rounded}")
    }
}

/// Clip by terminal cells, retaining whole words where possible and marking omission.
pub fn fit_summary(text: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    let plain = crate::markdown::plain_summary(text);
    let plain = crate::markdown::rendered_lines(
        &plain,
        crate::text::display_width(&plain).saturating_add(8),
    )
    .into_iter()
    .map(|line| line.to_string().trim().to_owned())
    .filter(|line| !line.is_empty())
    .collect::<Vec<_>>()
    .join(" ");
    let text = plain.as_str();
    use unicode_segmentation::UnicodeSegmentation;
    if crate::text::display_width(text) <= width {
        return text.into();
    }
    let mut used = 0usize;
    let mut end = 0;
    for (i, grapheme) in text.grapheme_indices(true) {
        let cells = crate::text::grapheme_width(grapheme);
        if used.saturating_add(cells) > width - 1 {
            break;
        }
        used = used.saturating_add(cells);
        end = i + grapheme.len();
    }
    let prefix = &text[..end];
    let prefix = if text[end..].starts_with(char::is_whitespace) {
        prefix
    } else {
        prefix
            .rfind(char::is_whitespace)
            .filter(|&i| i > 0)
            .map_or(prefix, |i| &prefix[..i])
    };
    format!("{}…", prefix.trim_end())
}

/// Summaries read accepted typed results, never a topic, heading or rendered row.
pub fn result_summary(session: &crate::session::Session, state: &ContestState) -> String {
    let (id, _, kind) = identity(state);
    let mut summary = session
        .snapshot
        .events
        .iter()
        .rev()
        .find_map(|event| match &event.content {
            EnvelopePayload::ContestArtifact(a)
                if a.contest_id == id
                    && artifact_mode(a) == Some(kind)
                    && a.audience == Some(ArtifactAudience::Human) =>
            {
                artifact_summary(a)
            }
            EnvelopePayload::CensusReport(r) if r.contest_id == id => Some(format!(
                "Findings: {} gaps · {} additions",
                r.gaps.len(),
                r.additions.len()
            )),
            EnvelopePayload::CrosscheckReport(r) if r.contest_id == id => {
                Some(format!("Coverage: {} cases", r.ledger.len()))
            }
            EnvelopePayload::SurveyReport(r) if r.contest_id == id => Some(format!(
                "Claim map: {} consensus · {} contested",
                r.report.consensus.len(),
                r.report.contested.len()
            )),
            EnvelopePayload::ProbeReport(r) if r.contest_id == id => Some(format!(
                "Diagnostic report: {} prediction rows",
                r.data.prediction_matrix.len()
            )),
            EnvelopePayload::GrillPlan(r) if r.contest_id == id && !r.text.trim().is_empty() => {
                Some(format!("Revised plan: {}", r.text))
            }
            _ => None,
        });
    if kind == ContestKind::Debate {
        summary = session
            .contests
            .get(&id)
            .and_then(|c| c.verdict.as_ref())
            .map(|v| {
                if super::verdict::score_tied(&v.verdict) {
                    format!("Tie on score · judge picked @{}", v.verdict.verdict.winner)
                } else {
                    format!("Winner: @{}", v.verdict.verdict.winner)
                }
            });
    } else if kind == ContestKind::Tournament {
        summary = session.tournaments.get(&id).and_then(|v| {
            v.champion.as_ref().map(|winner| {
                v.peer_verdict()
                    .map(|s| s.replace("/10", ""))
                    .unwrap_or_else(|| format!("Champion: @{winner}"))
                    + &format!(
                        "{} · {}",
                        {
                            let missing = v.missing_votes();
                            if missing.is_empty() {
                                String::new()
                            } else {
                                format!(" · {missing}")
                            }
                        },
                        crate::markdown::plain_summary(
                            v.champion_answer().unwrap_or("Did not answer")
                        )
                    )
            })
        });
    }
    match summary.filter(|s| !s.trim().is_empty()) {
        Some(summary) => {
            let partial = outcome(state) != RunOutcome::Complete;
            let summary = summary.split_whitespace().collect::<Vec<_>>().join(" ");
            if partial && !summary.starts_with("No ") {
                format!("Partial: {summary}")
            } else {
                summary
            }
        }
        None => match kind {
            ContestKind::Rank => "No ranking produced",
            ContestKind::Trace => "No verified claim ledger produced",
            ContestKind::Debate => "No verdict produced",
            ContestKind::Tournament => {
                if session
                    .tournaments
                    .get(&id)
                    .is_some_and(|v| v.judge_model == "peers")
                {
                    "No champion selected · peers"
                } else {
                    "No champion selected"
                }
            }
            _ => "No final result produced",
        }
        .into(),
    }
}

fn artifact_summary(a: &ContestArtifact) -> Option<String> {
    let body = a.body.as_ref()?;
    macro_rules! typed {
        ($ty:ty, $render:expr) => {{
            let report = validation::decode::<$ty>(body).ok()?;
            ($render)(&report)
        }};
    }
    match a.artifact_kind.as_str() {
        "forecast.aggregate" => typed!(
            forecast::ForecastAggregate,
            |r: &forecast::ForecastAggregate| Some(format!(
                "Pooled probability: {:.1}% (interim)",
                r.p * 100.0
            ))
        ),
        "trace.ledger" => typed!(trace::TraceLedger, |r: &trace::TraceLedger| Some(format!(
            "{} (interim ledger)",
            crate::widgets::trace::ledger_summary(r)
        ))),
        "rank.tally" => typed!(rank::RankTally, |r: &rank::RankTally| Some(
            if r.order.is_empty() {
                "No ranking produced".into()
            } else {
                format!("Fitted ranking: {} items (interim)", r.order.len())
            }
        )),
        "debug.merge" => typed!(
            debugging::DebuggingDifferential,
            |r: &debugging::DebuggingDifferential| Some(format!(
                "Candidate causes: {}",
                r.hypotheses.len()
            ))
        ),
        "debug.elimination" => typed!(
            debugging::DebuggingElimination,
            |r: &debugging::DebuggingElimination| Some(format!(
                "Differential: {} live causes",
                r.hypotheses
                    .iter()
                    .filter(|h| h.status == debugging::DebuggingHypothesisStatus::Live)
                    .count()
            ))
        ),
        "decide.matrix" => typed!(decide::DecideMatrix, |r: &decide::DecideMatrix| Some(
            format!(
                "Decision matrix: {} ranked options (interim)",
                r.ranking.len()
            )
        )),
        "bass_ackwards_prd.saved" => typed!(
            bass_ackwards_prd::BassAckwardsPrdSaved,
            |r: &bass_ackwards_prd::BassAckwardsPrdSaved| (!r.path.trim().is_empty())
                .then(|| "Saved spec available".into())
        ),
        "negotiate.playbook" => typed!(
            negotiate::NegotiatePlaybook,
            |r: &negotiate::NegotiatePlaybook| (!r.opening.trim().is_empty())
                .then(|| format!("Opening: {}", r.opening))
        ),
        "rank.report" => typed!(rank::RankReport, |r: &rank::RankReport| Some(
            crate::widgets::rank::summary(r)
        )),
        "trace.report" => typed!(trace::TraceReport, |r: &trace::TraceReport| Some(
            crate::widgets::trace::summary(r)
        )),
        "forecast.report" => typed!(forecast::ForecastReport, |r: &forecast::ForecastReport| {
            Some(format!(
                "Pooled probability: {:.1}%",
                r.final_aggregate.p * 100.0
            ))
        }),
        "forge.report" => typed!(forge::ForgeReport, |r: &forge::ForgeReport| Some(format!(
            "Deliverable: @{}",
            r.winner
        ))),
        "tune.report" => typed!(tune::TuneReport, |r: &tune::TuneReport| (!r
            .winner
            .trim()
            .is_empty())
        .then(|| format!("Winning prompt: {}", r.winner))),
        "decide.report" => typed!(decide::DecideReport, |r: &decide::DecideReport| Some(
            r.matrix.winner.as_ref().map_or_else(
                || "No unique winner".into(),
                |id| {
                    let name = r
                        .options
                        .iter()
                        .find(|o| &o.option_id == id)
                        .map_or(id.as_str(), |o| o.name.as_str());
                    format!("Winner: {name}")
                }
            )
        )),
        "negotiate.report" => typed!(
            negotiate::NegotiateReport,
            |r: &negotiate::NegotiateReport| r
                .playbook
                .as_ref()
                .filter(|p| !p.opening.trim().is_empty())
                .map(|p| format!("Opening: {}", p.opening))
        ),
        "blow_it_up.report" => typed!(
            blow_it_up::BlowItUpReport,
            |r: &blow_it_up::BlowItUpReport| Some(format!(
                "Surviving findings: {}",
                r.findings.len()
            ))
        ),
        "negative_nancy.report" => typed!(
            negative_nancy::NegativeNancyReport,
            |r: &negative_nancy::NegativeNancyReport| Some(r.summary.clone())
        ),
        "readback.report" => typed!(readback::ReadbackReport, |r: &readback::ReadbackReport| {
            let open = r.rounds.last().and_then(|round| {
                round.ledger.as_ref().map(|ledger| {
                    ledger
                        .entries
                        .iter()
                        .filter(|e| {
                            round
                                .choices
                                .as_ref()
                                .and_then(|c| c.answers.get(&e.entry_id))
                                .is_none()
                        })
                        .count()
                })
            });
            open.map(|n| format!("Final reading: {n} open items"))
                .or_else(|| {
                    (!r.final_spec.trim().is_empty())
                        .then(|| "Final spec available; no ambiguity ledger".into())
                })
        }),
        "debug.report" => typed!(
            debugging::DebuggingReport,
            |r: &debugging::DebuggingReport| {
                r.narrative
                    .as_ref()
                    .and_then(|n| {
                        n.next_test
                            .as_ref()
                            .filter(|t| !t.trim().is_empty())
                            .map(|t| format!("Next test: {t}"))
                    })
                    .or_else(|| {
                        Some(format!(
                            "Differential: {} live causes",
                            r.differential
                                .iter()
                                .filter(|h| h.status == debugging::DebuggingHypothesisStatus::Live)
                                .count()
                        ))
                    })
            }
        ),
        "bass_ackwards_prd.report" => typed!(
            bass_ackwards_prd::BassAckwardsPrdReport,
            |r: &bass_ackwards_prd::BassAckwardsPrdReport| (!r.markdown.trim().is_empty())
                .then(|| "Final spec available".into())
        ),
        _ => None,
    }
}

/// Remove redundant mode titles and empty decorative sections from human reports.
/// Numeric display precision is reduced only for fitted Rank scores, not source data.
pub fn presentation_report(text: &str) -> String {
    presentation_report_for(None, text)
}

fn heading_level(line: &str) -> Option<usize> {
    let line = line.trim_start();
    let level = line.bytes().take_while(|b| *b == b'#').count();
    ((1..=6).contains(&level)
        && (line.len() == level || line[level..].starts_with(char::is_whitespace)))
    .then_some(level)
}

fn fitted_number(value: f64) -> String {
    if value != 0.0 && !(0.005..10_000.0).contains(&value.abs()) {
        format!("{value:.2e}")
    } else {
        format!("{:.2}", if value.abs() < 0.005 { 0.0 } else { value })
    }
}

pub(crate) fn presentation_report_for(owner: Option<ContestKind>, text: &str) -> String {
    let mut checked_title = false;
    let lines: Vec<_> = text.lines().collect();
    let first_content = lines
        .iter()
        .position(|line| !line.trim().is_empty())
        .unwrap_or(0);
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let level = heading_level(line);
        let heading = line.trim().trim_start_matches('#').trim();
        if !checked_title
            && (level.is_some() || (i == first_content && !line.trim_start().starts_with('#')))
        {
            let label = heading.to_ascii_lowercase().replace(' ', "_");
            let kind = serde_json::from_value::<ContestKind>(serde_json::Value::String(label)).ok();
            if kind.is_some() && (owner.is_none() || owner == kind) {
                checked_title = true;
                continue;
            }
            checked_title = level.is_some();
        }
        if level.is_some() && out.iter().any(|prior: &String| prior.trim() == heading) {
            continue;
        }
        if let Some(level) = level
            && lines[i + 1..]
                .iter()
                .find(|line| !line.trim().is_empty())
                .is_none_or(|next| {
                    heading_level(next).is_some_and(|next_level| next_level <= level)
                })
        {
            continue;
        }
        let mut row = (*line).to_owned();
        for prefix in ["PRD saved to ", "Saved report: "] {
            if let Some(path) = line.strip_prefix(prefix) {
                row = format!(
                    "{prefix}{}",
                    crate::startup::path_line(std::path::Path::new(path), 40)
                );
                break;
            }
        }
        if owner.is_none_or(|kind| kind == ContestKind::Rank) {
            let ranked_row = row
                .split_once('.')
                .is_some_and(|(ordinal, _)| ordinal.parse::<usize>().is_ok());
            if ranked_row && let Some(start) = row.rfind("(score ") {
                let number_start = start + "(score ".len();
                if let Some(end) = row[number_start..].find(';') {
                    let end = number_start + end;
                    if let Ok(value) = row[number_start..end].parse::<f64>() {
                        let displayed = if value.abs() < 0.005 { 0.0 } else { value };
                        row.replace_range(number_start..end, &format!("{displayed:.2}"));
                    }
                }
            }
            if let Some((prefix, values)) = row.split_once("; strength ")
                && prefix.split_once(':').is_some_and(|(id, _)| {
                    id.strip_prefix('I')
                        .is_some_and(|id| id.parse::<usize>().is_ok())
                })
                && let Some((strength, log)) = values.split_once("; ln strength ")
                && let (Ok(strength), Ok(log)) = (strength.parse::<f64>(), log.parse::<f64>())
            {
                row = format!(
                    "{prefix}; strength {}; ln strength {}",
                    fitted_number(strength),
                    fitted_number(log)
                );
            }
        }
        out.push(row);
    }
    out.join("\n").trim().to_owned()
}
