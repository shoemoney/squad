//! Deterministic Markdown from one committed read snapshot.
//!
//! Store adapters must load all events and public artifact projections in one read
//! transaction. Neither this renderer nor `ExportSource` opens the room runtime.
//! Opaque generic artifact/report data is deliberately never serialized here.
pub mod census;
mod crosscheck;
pub(crate) mod owned;
mod probe;
pub(crate) mod readable;
pub mod result;
pub mod survey;
pub(crate) mod tournament;
pub use tournament::{
    entry_diagnostics, entry_usage, honorary_judge_labels, rank_movement, revision_feedback_label,
};
pub mod tournament_votes;
use crate::banner::{Banner, render_default};
use squad_protocol::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write};

pub const TOURNAMENT_EXCHANGE_HEADING: &str = "\n### Tournament exchange (verbatim)\n\n";

/// A store adapter supplies a consistent, committed snapshot, without a runtime lock.
pub trait ExportSource {
    fn snapshot(&self) -> Result<ExportSnapshot, ExportError>;
}

#[derive(Debug, Clone, Default)]
pub struct ExportSnapshot {
    /// Identity persisted by the managed-session registry, never a contest ID.
    pub session_id: Option<String>,
    pub events: Vec<CommittedEnvelope>,
    pub prices: Vec<advice::WorkPrice>,
    /// Explicit public projections of committed tournament/grill artifacts.
    /// Keys must identify an artifact/report event in `events`.
    pub artifacts: BTreeMap<EventId, PublicArtifact>,
    /// Mode adapter derives these only from owning committed generic state boundaries.
    pub boundaries: BTreeMap<EventId, Banner>,
    /// Post-judgment legends from the exact stored round/replay. Never derive
    /// these from ranking order, which differs from blind assignment order.
    pub tournament_labels: BTreeMap<CaseId, Vec<(String, MemberNick)>>,
    /// Candidate identities are public only after an accepted Forge judgment.
    pub forge_candidates: BTreeMap<ContestId, BTreeMap<String, forge::Candidate>>,
}

/// Only human-visible mode fields belong here. No settings, prompts, label maps,
/// work metadata, or arbitrary JSON may cross this projection boundary.
#[derive(Debug, Clone)]
pub enum PublicArtifact {
    Tournament {
        round: u32,
        entries: Vec<(MemberNick, String)>,
        rankings: Vec<Ranking>,
        champion: Option<MemberNick>,
    },
    Grill {
        plans: Vec<PlanVersion>,
        questions: Vec<GrillQuestion>,
    },
}
#[derive(Debug, Clone)]
pub struct Ranking {
    pub nick: MemberNick,
    pub placement: u32,
    pub score: f64,
    pub critique: String,
    pub eliminated: bool,
    pub failed_replay: bool,
}
#[derive(Debug, Clone)]
pub struct PlanVersion {
    pub version: u32,
    pub author: MemberNick,
    pub content: String,
    pub final_plan: bool,
}
#[derive(Debug, Clone)]
pub struct GrillQuestion {
    pub round: u32,
    pub griller: MemberNick,
    pub question: String,
    pub leader: MemberNick,
    pub answer: String,
    pub plan_changes: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportError {
    RoomIdForbidden,
    ContestIdRequired,
    ContestNotFound,
    /// The contest exists but has not produced its terminal report yet.
    ReportNotReady,
    ScopeMismatch,
    UnsupportedScope,
    InvalidSnapshot,
    ReadFailed,
}
impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::RoomIdForbidden => "room export does not accept an ID",
            Self::ContestIdRequired => "contest export requires an ID",
            Self::ContestNotFound => "contest not found",
            Self::ReportNotReady => "contest has no terminal report yet",
            Self::ScopeMismatch => "contest does not match export scope",
            Self::UnsupportedScope => "export scope is not implemented",
            Self::InvalidSnapshot => "invalid committed export snapshot",
            Self::ReadFailed => "could not read export snapshot",
        })
    }
}
impl ExportError {
    pub fn public_cause(&self) -> squad_protocol::PublicCause {
        squad_protocol::PublicCause::source(match self {
            Self::RoomIdForbidden => "Room export does not accept a contest identifier.",
            Self::ContestIdRequired => "This export needs the saved contest identifier.",
            Self::ContestNotFound => "The selected contest could not be found.",
            Self::ReportNotReady => "The contest has no completed report yet.",
            Self::ScopeMismatch => "The selected contest does not match this export type.",
            Self::UnsupportedScope => "This export type is not available in this build.",
            Self::InvalidSnapshot => "The saved export history does not match its expected format.",
            Self::ReadFailed => "The saved export history could not be read.",
        })
    }
}
impl std::error::Error for ExportError {}

/// Shared live/offline entry point. The source controls read transaction ownership.
pub fn export(
    source: &impl ExportSource,
    scope: ExportScope,
    id: Option<ContestId>,
) -> Result<String, ExportError> {
    export_with_checkpoint_scrubber(source, scope, id, &|text| {
        squad_protocol::config::redact_checkpoint_credentials(&crate::session_log::strip_controls(
            text,
        ))
    })
}

pub(crate) fn export_with_checkpoint_scrubber(
    source: &impl ExportSource,
    scope: ExportScope,
    id: Option<ContestId>,
    scrub_checkpoint: &impl Fn(&str) -> String,
) -> Result<String, ExportError> {
    check_scope(&scope, id)?;
    let mut snapshot = source.snapshot()?;
    if matches!(scope, ExportScope::Room | ExportScope::Tournament) {
        scrub_tournament_checkpoints(&mut snapshot.events, scrub_checkpoint);
    }
    let (display, sources) = id
        .map(|id| owned::protect(&snapshot, id))
        .unwrap_or_else(|| (snapshot.clone(), Vec::new()));
    let mut body = render(&display, scope.clone(), id)?;
    for event in &snapshot.events {
        if let EnvelopePayload::UserMessage(message) = &event.content
            && saved_followup_source(message.input.text.as_str()).is_some()
            && (scope == ExportScope::Room || message.contest_id.or(message.debate_id) == id)
        {
            heading(&mut body, "Saved follow-up source reference");
            paragraph(
                &mut body,
                &format!(
                    "Reference: event {}\n{}",
                    event.base.id,
                    squad_protocol::public_failure::redact_text(message.input.text.as_str())
                ),
            );
        }
    }
    let kind = scope_kind(&scope);
    let body = squad_protocol::public_failure::shareable_report_with_causes(
        &body,
        &failure_causes(&snapshot),
    );
    let protected_document = result::render_export_with_sources(&body, kind, &sources);
    let mut output = owned::restore(&protected_document, &sources);
    if let Some(session_id) = &snapshot.session_id
        && scope != ExportScope::Tune
    {
        output.push_str(&format!(
            "\n### Managed session provenance\n\n```json\n{}\n```\n",
            serde_json::to_string(session_id).map_err(|_| ExportError::InvalidSnapshot)?
        ));
    }
    let tournament_ids = match scope {
        ExportScope::Tournament => id.into_iter().collect(),
        ExportScope::Room => snapshot
            .events
            .iter()
            .filter_map(|event| match &event.content {
                EnvelopePayload::TournamentSetup(setup) => Some(setup.contest_id),
                _ => None,
            })
            .collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    let mut archive = String::new();
    for id in tournament_ids {
        let evidence = tournament::verbatim_exchange(&snapshot.events, id, scrub_checkpoint);
        if !evidence.is_empty() {
            archive.push_str(TOURNAMENT_EXCHANGE_HEADING);
            archive.push_str(&evidence);
        }
    }
    if !archive.is_empty() {
        let before_record = readable::heading_range(&output, "## Complete record")
            .map_or(output.len(), |range| range.start);
        output.insert_str(before_record, &archive);
    }
    if scope == ExportScope::Tune
        && let Some(id) = id
        && let Some(archive) = tune::reusable_archive(&snapshot, id, scrub_checkpoint)?
    {
        output.push_str(&archive);
    }
    let originals = original_inputs(&snapshot.events, id)
        .into_iter()
        .collect::<BTreeSet<_>>();
    if !originals.is_empty() {
        output.push_str("\n### Verbatim user input\n\n");
        for source in originals {
            readable::verbatim(&mut output, &source);
        }
    }
    if let (Some(kind), Some(id)) = (kind, id) {
        let mut meta = document_metadata(&snapshot, kind, id)?;
        if kind == ContestKind::Tune {
            meta.contest_id = None;
            meta.session_id = None;
            output
                .push_str("\n### Saved contest references\n\nRecord 1 in the retained contest.\n");
        }
        meta.sources = sources.clone();
        meta.source_document = Some(protected_document);
        use std::fmt::Write;
        let _ = write!(
            output,
            "\n### Document metadata\n\n```json\n{}\n```\n",
            serde_json::to_string_pretty(&meta).map_err(|_| ExportError::InvalidSnapshot)?
        );
    }
    let output = canonical_markdown(&output);
    Ok(if scope == ExportScope::Tune {
        tune::anonymous_references(&output, &tune::retained_identities(&snapshot, id))
    } else {
        output
    })
}

/// Store reads keep original chunks. Public projections redact the joined
/// text before any writer can register a fragment as independently safe.
fn scrub_tournament_checkpoints(events: &mut [CommittedEnvelope], scrub: &impl Fn(&str) -> String) {
    let mut checkpoints = BTreeMap::<(WorkId, u32), (usize, String)>::new();
    for (index, event) in events.iter_mut().enumerate() {
        if let EnvelopePayload::ContestReport(report) = &mut event.content
            && let Some(chunk) = report.entry_checkpoint()
        {
            let (latest, text) = checkpoints
                .entry((chunk.generation.work_id, chunk.generation.attempt))
                .or_default();
            *latest = index;
            text.push_str(&chunk.text);
            report.data["tournamentEntryChunk"]["text"] = serde_json::Value::String(String::new());
        }
    }
    for (index, text) in checkpoints.into_values() {
        if let EnvelopePayload::ContestReport(report) = &mut events[index].content {
            report.data["tournamentEntryChunk"]["text"] = scrub(&canonical_markdown(&text)).into();
        }
    }
}

pub fn canonical_markdown(markdown: &str) -> String {
    let mut result = crate::session_log::strip_controls(markdown);
    result.retain(|ch| !is_bidi_control(ch));
    squad_protocol::config::redact_credentials(&result)
}
pub(crate) fn is_bidi_control(ch: char) -> bool {
    matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn original_user_input(event: &CommittedEnvelope) -> Option<String> {
    let EnvelopePayload::UserMessage(message) = &event.content else {
        return None;
    };
    let text = message.input.text.as_str();
    saved_followup_source(text)
        .is_none()
        .then(|| text.to_owned())
}

fn original_inputs(events: &[CommittedEnvelope], id: Option<ContestId>) -> Vec<String> {
    let start = events
        .iter()
        .rposition(|event| matches!(event.content, EnvelopePayload::RoomCleared(_)))
        .map_or(0, |index| index + 1);
    let events = &events[start..];
    let questions = transcript_source_messages(events, id);
    let cases = transcript_cases(events, id);
    events
        .iter()
        .filter(|event| {
            id.is_none()
                || contest_id(&event.content) == id
                || matches!(&event.content, EnvelopePayload::UserMessage(message)
                if questions.contains(&message.input.message_id)
                    || message.case_id.is_some_and(|case| cases.contains(&case)))
        })
        .filter_map(original_user_input)
        .collect()
}

/// Read-only adapter entry point; no model, runtime, credential, or terminal access.
/// The store integration constructs the source from its data directory and room.
pub fn export_offline(
    source: &impl ExportSource,
    scope: ExportScope,
    id: Option<ContestId>,
) -> Result<String, ExportError> {
    export(source, scope, id)
}
/// Standalone document for file output. Both interfaces use the same result
/// builder; the full event/archive export remains available to machine callers.
pub fn saved_document(
    source: &impl ExportSource,
    scope: ExportScope,
    id: Option<ContestId>,
) -> Result<String, ExportError> {
    let snapshot = source.snapshot()?;
    struct Frozen(ExportSnapshot);
    impl ExportSource for Frozen {
        fn snapshot(&self) -> Result<ExportSnapshot, ExportError> {
            Ok(self.0.clone())
        }
    }
    let Some(kind) = scope_kind(&scope) else {
        let body = render_document(&snapshot, scope.clone(), id, true)?;
        let full = result::render_export_with_sources(&body, None, &[]);
        return Ok(result::render_room(
            &full,
            &snapshot.events,
            snapshot.session_id.clone(),
            original_inputs(&snapshot.events, id),
        ));
    };
    let full = export(&Frozen(snapshot.clone()), scope.clone(), id)?;
    let id = id.ok_or(ExportError::ContestIdRequired)?;
    let meta = document_metadata(&snapshot, kind, id)?;
    Ok(result::render(&full, kind, &meta))
}

fn document_metadata(
    snapshot: &ExportSnapshot,
    kind: ContestKind,
    id: ContestId,
) -> Result<result::ResultMeta, ExportError> {
    let key = match kind {
        ContestKind::Rank => "criterion",
        ContestKind::Forge | ContestKind::Debugging => "brief",
        ContestKind::Decide => "decision",
        ContestKind::Negotiate => "ourSide",
        ContestKind::Readback => "spec",
        ContestKind::BlowItUp | ContestKind::NegativeNancy => "target",
        ContestKind::BassAckwardsPrd => "endResult",
        ContestKind::Tune => "prompt",
        _ => "question",
    };
    let mut topic = None;
    let mut partial = false;
    let state_kind = format!("{}.state", kind.as_str());
    for event in &snapshot.events {
        if contest_id(&event.content) != Some(id) {
            continue;
        }
        if topic.is_none()
            && let EnvelopePayload::UserMessage(message) = &event.content
        {
            topic = Some(
                if let Some(source) = saved_followup_source(message.input.text.as_str()) {
                    resolve_saved_followup(&source, |event_id| {
                        snapshot
                            .events
                            .iter()
                            .find(|event| event.base.id == event_id)
                            .map(|event| event.content.clone())
                    })
                    .map(|content| content.question)
                    .unwrap_or_else(|_| "Saved material".into())
                } else {
                    message.body.to_string()
                },
            );
        }
        let value = serde_json::to_value(event).map_err(|_| ExportError::InvalidSnapshot)?;
        let payload = &value["payload"];
        if value["kind"]
            .as_str()
            .is_some_and(|kind| kind.ends_with(".setup"))
        {
            topic = payload["settings"][key]
                .as_str()
                .or_else(|| payload["topicText"].as_str())
                .or_else(|| payload["prompt"].as_str())
                .or_else(|| payload["focus"].as_str())
                .or_else(|| payload["initialPlan"].as_str())
                .or_else(|| payload["plan"].as_str())
                .or_else(|| payload["plan"]["text"].as_str())
                .or_else(|| payload["brief"]["observation"].as_str())
                .or_else(|| payload[key].as_str())
                .map(str::to_owned)
                .or(topic);
        }
        if value["kind"].as_str() == Some(state_kind.as_str()) {
            let state = payload["state"]
                .as_str()
                .or_else(|| payload["status"].as_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            partial = !matches!(
                state.as_str(),
                "complete"
                    | "completed"
                    | "complete_with_open_items"
                    | "complete_unjudged"
                    | "unjudged"
            );
        }
    }
    let mut meta = result::metadata(
        &snapshot.events,
        id,
        kind,
        topic
            .as_deref()
            .unwrap_or(&squad_protocol::human::label(&kind)),
        partial,
    );
    meta.provenance =
        advice::provenance_with_prices(&snapshot.events, Some(id), None, &snapshot.prices);
    meta.session_id.clone_from(&snapshot.session_id);
    Ok(meta)
}

fn scope_kind(scope: &ExportScope) -> Option<ContestKind> {
    Some(match scope {
        ExportScope::Debate => ContestKind::Debate,
        ExportScope::Tournament => ContestKind::Tournament,
        ExportScope::Grill => ContestKind::Grill,
        ExportScope::Census => ContestKind::Census,
        ExportScope::Crosscheck => ContestKind::Crosscheck,
        ExportScope::Survey => ContestKind::Survey,
        ExportScope::Probe => ContestKind::Probe,
        ExportScope::Forge => ContestKind::Forge,
        ExportScope::Tune => ContestKind::Tune,
        ExportScope::BassAckwardsPrd => ContestKind::BassAckwardsPrd,
        ExportScope::Forecast => ContestKind::Forecast,
        ExportScope::Decide => ContestKind::Decide,
        ExportScope::Negotiate => ContestKind::Negotiate,
        ExportScope::BlowItUp => ContestKind::BlowItUp,
        ExportScope::NegativeNancy => ContestKind::NegativeNancy,
        ExportScope::Readback => ContestKind::Readback,
        ExportScope::Debugging => ContestKind::Debugging,
        ExportScope::Trace => ContestKind::Trace,
        ExportScope::Rank => ContestKind::Rank,

        _ => return None,
    })
}

fn failure_causes(
    snapshot: &ExportSnapshot,
) -> BTreeMap<(String, u32), squad_protocol::PublicCause> {
    snapshot
        .events
        .iter()
        .filter_map(|event| {
            let EnvelopePayload::WorkState(work) = &event.content else {
                return None;
            };
            let cause = work.error.as_ref()?.public_cause()?.clone();
            Some(((work.work_id.to_string(), work.attempt), cause))
        })
        .collect()
}

fn check_scope(scope: &ExportScope, id: Option<ContestId>) -> Result<(), ExportError> {
    if *scope == ExportScope::Room {
        return if id.is_some() {
            Err(ExportError::RoomIdForbidden)
        } else {
            Ok(())
        };
    }
    if id.is_none() {
        return Err(ExportError::ContestIdRequired);
    }
    Ok(())
}

/// Render only accepted human-visible fields. Input order is canonicalized by cursor.
/// Retain a typed controller reason for explicit archive/JSON output only.
fn terminal_reason_archive(out: &mut String, reason: &impl serde::Serialize) {
    use std::fmt::Write;
    let record = serde_json::json!({"terminalReason": reason});
    let _ = writeln!(
        out,
        "\n```squad-archive\n{}\n```\n",
        serde_json::to_string_pretty(&record).expect("terminal reason serialization")
    );
}

fn public_probe_label(text: &str, kind: &str, number: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    let first = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();
    let first = first.split_whitespace().collect::<Vec<_>>().join(" ");
    if first.is_empty() {
        return format!("{kind} {number}");
    }
    if first.graphemes(true).count() <= 64 && text.lines().count() == 1 {
        return readable::inline(&first);
    }
    let mut excerpt = String::new();
    for word in first.split_whitespace() {
        let next = if excerpt.is_empty() {
            word.to_owned()
        } else {
            format!("{excerpt} {word}")
        };
        if next.graphemes(true).count() > 64 {
            break;
        }
        excerpt = next;
    }
    if excerpt.is_empty() {
        format!("{kind} {number}")
    } else {
        format!("{kind} {number}: {} …", readable::inline(&excerpt))
    }
}

// Retain prose from fields that older projections did not know about.
fn frozen_finding_prose(value: &serde_json::Value, output: &mut Vec<String>) {
    match value {
        serde_json::Value::String(text) if !text.is_empty() => {
            output.push(result::literal_answer(text));
        }
        serde_json::Value::Array(items) => {
            for item in items {
                frozen_finding_prose(item, output);
            }
        }
        serde_json::Value::Object(fields) => {
            for (key, value) in fields {
                if !owned::identity(key) && !matches!(key.as_str(), "status" | "kind") {
                    frozen_finding_prose(value, output);
                }
            }
        }
        _ => {}
    }
}

/// Quote the available authored details of a finding, without transport metadata.
pub fn frozen_finding_details(value: &serde_json::Value) -> String {
    let mut prose = Vec::new();
    frozen_finding_prose(value, &mut prose);
    prose.join("\n")
}

fn followup_document(input: &UserMessageInput, events: &[CommittedEnvelope]) -> Option<String> {
    let source = saved_followup_source(input.text.as_str())?;
    let content = match resolve_saved_followup(&source, |id| {
        events
            .iter()
            .find(|event| event.base.id == id)
            .map(|event| event.content.clone())
    }) {
        Ok(content) => content,
        Err(reason) => {
            let issue = reason
                .split_once(". ")
                .map_or(reason.as_str(), |(issue, _)| issue);
            let mut retained = format!(
                "Frozen input unavailable. {}.\n",
                issue.trim_end_matches('.')
            );
            let event = |id| {
                events
                    .iter()
                    .find(|event| event.base.id == id)
                    .map(|event| &event.content)
            };
            let mut inputs = vec![(
                "Original question".into(),
                event(source.question).and_then(stored_question),
            )];
            if let Some(plan) = source.plan {
                inputs.push(("Saved plan".into(), event(plan).and_then(stored_plan)));
            }
            for (index, id) in source.final_entries.iter().enumerate() {
                inputs.push((
                    format!("Final entry {}", index + 1),
                    event(*id).and_then(stored_plan),
                ));
            }
            for (label, text) in inputs {
                let text = text
                    .as_deref()
                    .map(result::literal_answer)
                    .unwrap_or_else(|| "Unavailable in the saved record.\n".into());
                let _ = writeln!(retained, "\n{label}:\n\n{text}");
            }
            for (index, id) in source.findings.iter().enumerate() {
                let mut prose = Vec::new();
                if let Some(evidence) = event(*id).and_then(stored_findings) {
                    if let Ok(value) = serde_json::from_str::<serde_json::Value>(&evidence) {
                        frozen_finding_prose(&value, &mut prose);
                    } else {
                        prose.push(result::literal_answer(&evidence));
                    }
                }
                if prose.is_empty() {
                    let _ = writeln!(retained, "\nFinding evidence {} is unavailable.", index + 1);
                } else {
                    let _ = writeln!(
                        retained,
                        "\nFrozen finding evidence {}\n\n{}",
                        index + 1,
                        prose.join("\n")
                    );
                }
            }
            return Some(retained);
        }
    };
    let finding_contests: BTreeSet<_> = events
        .iter()
        .filter(|event| source.findings.contains(&event.base.id))
        .filter_map(|event| contest_id(&event.content))
        .collect();
    let display_events: Vec<_> = events
        .iter()
        .filter(|event| {
            !matches!(&event.content, EnvelopePayload::ContestArtifact(artifact)
                if !finding_contests.contains(&artifact.contest_id)
                    && !source.findings.contains(&event.base.id)
                    && source.plan != Some(event.base.id)
                    && !source.final_entries.contains(&event.base.id))
        })
        .cloned()
        .collect();
    let display = followup_display(input, &display_events)?;
    // The display projection resolves member attribution from the source
    // vector ledger. Preserve it as evidence without granting its titles
    // any authority over document structure.
    let mut rows: Vec<_> = display
        .rows
        .iter()
        .take(content.findings.len())
        .map(|row| result::literal_answer(row))
        .collect();
    for (index, finding) in content.findings.iter().enumerate() {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(finding) else {
            continue;
        };
        rows.push(format!("Source finding {}", index + 1));
        for (field, label) in [
            ("title", "Finding"),
            ("exploit", "How failure occurs"),
            ("text", "Evidence"),
            ("evidence", "Evidence"),
            ("blastRadius", "Impact"),
            ("mitigation", "Proposed mitigation"),
            ("residual", "Residual risk"),
        ] {
            if let Some(text) = value["detail"][field]
                .as_str()
                .filter(|text| !text.is_empty())
            {
                rows.push(format!("{label}:\n\n{}", result::literal_answer(text)));
            }
        }
        if let Some(text) = value["handling"].as_str() {
            rows.push(format!(
                "Disposition rationale:\n\n{}",
                result::literal_answer(text)
            ));
        }
        if let Some(mut remaining) = value["detail"].as_object().cloned() {
            for field in [
                "title",
                "exploit",
                "text",
                "evidence",
                "blastRadius",
                "mitigation",
                "residual",
            ] {
                remaining.remove(field);
            }
            let mut prose = Vec::new();
            frozen_finding_prose(&serde_json::Value::Object(remaining), &mut prose);
            if !prose.is_empty() {
                rows.push(format!("Recorded source evidence:\n\n{}", prose.join("\n")));
            }
        }
    }
    rows.push(format!(
        "Original question:\n\n{}",
        result::literal_answer(&content.question)
    ));
    if !content.plan.is_empty() {
        rows.push(format!(
            "Saved plan:\n\n{}",
            result::literal_answer(&content.plan)
        ));
    }
    for (i, entry) in content.final_entries.iter().enumerate() {
        rows.push(format!(
            "Final entry {}:\n\n{}",
            i + 1,
            result::literal_answer(entry)
        ));
    }
    Some(format!(
        "Accepted source material at admission.\n\n{}",
        rows.join("\n")
    ))
}

fn admitted_followup(event: &CommittedEnvelope, events: &[CommittedEnvelope]) -> Option<String> {
    let EnvelopePayload::UserMessage(message) = &event.content else {
        return None;
    };
    saved_followup_source(message.input.text.as_str())?;
    let admitted: Vec<_> = events
        .iter()
        .filter(|candidate| candidate.commit.seq <= event.commit.seq)
        .cloned()
        .collect();
    followup_document(&message.input, &admitted)
}

pub fn render(
    snapshot: &ExportSnapshot,
    scope: ExportScope,
    id: Option<ContestId>,
) -> Result<String, ExportError> {
    let tune = scope == ExportScope::Tune;
    let output = render_document(snapshot, scope, id, false)?;
    Ok(if tune {
        tune::anonymous_references(&output, &tune::retained_identities(snapshot, id))
    } else {
        output
    })
}

fn render_document(
    snapshot: &ExportSnapshot,
    scope: ExportScope,
    id: Option<ContestId>,
    shareable_room: bool,
) -> Result<String, ExportError> {
    let mut public = snapshot.clone();
    for event in &mut public.events {
        let result_unknown = matches!(&event.content, EnvelopePayload::WorkState(work)
            if work.error.as_ref().and_then(|error| error.recovery.as_ref())
                .is_some_and(|decision| decision.details["resultUnknown"] == true));
        let mut value = serde_json::to_value(&*event).map_err(|_| ExportError::InvalidSnapshot)?;
        squad_protocol::public_failure::sanitize_value(&mut value);
        let answer = match &event.content {
            EnvelopePayload::MessageFinal(completion) | EnvelopePayload::AgentReply(completion) => {
                Some(completion.content.as_str())
            }
            EnvelopePayload::CaseRuling(ruling) => Some(ruling.content.as_str()),
            _ => None,
        };
        if let Some(answer) = answer {
            value["payload"]["content"] = serde_json::Value::String(
                squad_protocol::public_failure::redact_credentials(answer),
            );
        }
        *event = serde_json::from_value(value).map_err(|_| ExportError::InvalidSnapshot)?;
        // Preserve the saved accounting fact in this private render projection.
        // The public sanitizer still drops arbitrary recovery payloads and options.
        if result_unknown
            && let EnvelopePayload::WorkState(work) = &mut event.content
            && let Some(error) = &mut work.error
        {
            error.recovery = Some(squad_protocol::RecoveryDecision {
                options: vec![],
                details: serde_json::json!({"resultUnknown": true}),
            });
        }
    }
    for e in &snapshot.events {
        let EnvelopePayload::UserMessage(m) = &e.content else {
            continue;
        };
        let Some(material) = admitted_followup(e, &snapshot.events) else {
            continue;
        };
        let contest = m
            .contest_id
            .or(m.debate_id)
            .unwrap_or_else(|| m.input.message_id.to_string().parse().expect("same UUID"));
        for projected in &mut public.events {
            match &mut projected.content {
                EnvelopePayload::UserMessage(p) if p.input.message_id == m.input.message_id => {
                    p.body = material.clone()
                }
                EnvelopePayload::BlowItUpSetup(p)
                | EnvelopePayload::NegativeNancySetup(p)
                | EnvelopePayload::ForgeSetup(p)
                | EnvelopePayload::BassAckwardsPrdSetup(p)
                    if p.contest_id == contest =>
                {
                    for key in ["target", "brief", "endResult"] {
                        if p.settings.get(key).is_some() {
                            p.settings[key] = material.clone().into();
                        }
                    }
                }
                EnvelopePayload::GrillSetup(p) if p.contest_id == contest => {
                    p.initial_plan = material.clone()
                }
                _ => {}
            }
        }
    }
    let mut rendered = render_public(&public, scope.clone(), id, shareable_room)?;
    // Frozen public titles give every reference the same meaning throughout the report.
    for event in &public.events {
        if let EnvelopePayload::CaseOpened(case) = &event.content
            && let CaseMaterial::Probe(material) = &case.material
        {
            for (index, item) in material.explanations.iter().enumerate() {
                let label =
                    public_probe_label(item.data.explanation.as_str(), "Explanation", index + 1);
                rendered =
                    readable::replace_public_reference(&rendered, &item.id.to_string(), &label);
            }
            for (index, item) in material.checks.iter().enumerate() {
                let label = public_probe_label(item.data.check.as_str(), "Check", index + 1);
                rendered =
                    readable::replace_public_reference(&rendered, &item.id.to_string(), &label);
            }
        }
    }
    // Mode-specific exports return early from their projections. Include the same
    // terminal failure facts for those modes as for transcript-based modes.
    let mut work = BTreeMap::new();
    let mut ordered = public.events.iter().collect::<Vec<_>>();
    ordered.sort_by_key(|event| event.commit.seq);
    for event in ordered {
        if let EnvelopePayload::WorkState(state) = &event.content
            && (scope == ExportScope::Room || state.contest_id.or(state.debate_id) == id)
        {
            work.insert(state.work_id, state);
        }
    }
    let has_failure = |out: &str, target: &str| {
        out.lines().any(|line| {
            line.starts_with("## Call failure details ·")
                && line.split(" · ").nth(1) == Some(target)
        })
    };
    if scope == ExportScope::Tournament {
        let mut receipts = BTreeMap::new();
        for event in &public.events {
            if let EnvelopePayload::UsageRecord(receipt) = &event.content {
                receipts.insert((receipt.work_id, receipt.attempt), receipt);
            }
        }
        let mut details = Vec::new();
        for state in work.values() {
            let Some(error) = &state.error else {
                continue;
            };
            let outcome_unknown = error
                .recovery
                .as_ref()
                .is_some_and(|recovery| recovery.details["resultUnknown"] == true);
            if error.provider_status.is_none() && !outcome_unknown {
                continue;
            }
            let cause =
                squad_protocol::public_failure::cause(error.code, error.provider_status, "");
            let status = error
                .provider_status
                .map_or_else(String::new, |status| format!(" · HTTP {status}"));
            let settled = receipts
                .get(&(state.work_id, state.attempt))
                .is_some_and(|receipt| {
                    receipt.outcome != UsageOutcome::Unknown
                        && (receipt
                            .usage
                            .as_ref()
                            .and_then(|usage| usage.cost_usd)
                            .is_some()
                            || receipt.estimated_cost_usd.is_some())
                });
            let charge = if settled {
                ""
            } else {
                squad_protocol::public_failure::UNKNOWN_CHARGE
            };
            details.push(format!(
                "- {} · attempt {}{status}: {cause} {charge}",
                state.target, state.attempt
            ));
        }
        if !details.is_empty() {
            block(&mut rendered, "Call failure details", &details.join("\n"));
        }
    }
    for state in work.into_values() {
        if state.status == WorkStatus::Failed
            && let Some(error) = &state.error
            && !shareable_room
            && !has_failure(&rendered, &state.target.to_string())
        {
            block(
                &mut rendered,
                &format!(
                    "Call failure details · {} · attempt {}",
                    state.target, state.attempt
                ),
                &format!(
                    "Code: {:?}; status: {}\nReference: {}",
                    error.code,
                    error
                        .provider_status
                        .map_or_else(|| "unavailable".into(), |code| code.to_string()),
                    state.work_id,
                ),
            );
        }
    }
    for event in &public.events {
        if let EnvelopePayload::UsageRecord(usage) = &event.content
            && let Some(provider) = usage.provider_metadata.get("provider_error")
        {
            block(
                &mut rendered,
                "Provider call could not complete",
                &squad_protocol::public_failure::message(
                    ErrorCode::PROVIDER_ERROR,
                    provider
                        .get("status")
                        .and_then(serde_json::Value::as_u64)
                        .and_then(|n| u16::try_from(n).ok()),
                    "",
                    &usage.work_id.to_string(),
                ),
            );
        }
    }
    // A malformed Grill question becomes a pass even when its transport call
    // succeeded. Preserve that participant failure for the result summary too.
    for event in &public.events {
        if let EnvelopePayload::GrillPass(pass) = &event.content
            && (scope == ExportScope::Room || Some(pass.contest_id) == id)
            && pass.reason != GrillPassReason::Pass
            && !has_failure(&rendered, pass.griller.as_str())
        {
            block(
                &mut rendered,
                &format!("Call failure details · {}", pass.griller),
                if pass.reason == GrillPassReason::Timeout {
                    "Code: PROVIDER_TIMEOUT"
                } else {
                    "Code: MODE_INVALID_OUTPUT"
                },
            );
        }
    }
    Ok(
        squad_protocol::public_failure::shareable_report_with_causes(
            &rendered,
            &failure_causes(&public),
        ),
    )
}
fn transcript_source_messages<'a>(
    events: impl IntoIterator<Item = &'a CommittedEnvelope>,
    id: Option<ContestId>,
) -> BTreeSet<MessageId> {
    let mut references = BTreeSet::new();
    for e in events {
        if id.is_some() && contest_id(&e.content) == id {
            match &e.content {
                EnvelopePayload::SurveySetup(s) => {
                    references.insert(s.question_message_id);
                    references.extend(s.answers.iter().map(|a| a.message_id));
                }
                EnvelopePayload::DebateSetup(s) => {
                    references.insert(s.topic_message_id);
                    references.extend(s.solutions.iter().map(|s| s.message_id));
                }
                EnvelopePayload::ContestCollecting(s) => {
                    references.insert(s.question_message_id);
                }
                EnvelopePayload::ContestPicked(s) => {
                    references.extend(&s.source_message_ids);
                }
                EnvelopePayload::ContestState(ContestState::Selection(s)) => {
                    references.insert(s.question_message_id);
                    references.extend(s.answers.iter().map(|a| a.message_id));
                }
                _ => {}
            }
        }
    }
    references
}

fn transcript_cases<'a>(
    events: impl IntoIterator<Item = &'a CommittedEnvelope>,
    id: Option<ContestId>,
) -> BTreeSet<CaseId> {
    events
        .into_iter()
        .filter_map(|e| match &e.content {
            EnvelopePayload::CaseOpened(s)
                if s.contest_id.or(s.debate_id) == id && id.is_some() =>
            {
                Some(s.case_id)
            }
            _ => None,
        })
        .collect()
}

fn render_public(
    snapshot: &ExportSnapshot,
    scope: ExportScope,
    id: Option<ContestId>,
    shareable_room: bool,
) -> Result<String, ExportError> {
    check_scope(&scope, id)?;
    match scope {
        ExportScope::Tune => {
            return tune::render(snapshot, id.ok_or(ExportError::ContestIdRequired)?);
        }
        ExportScope::BassAckwardsPrd => {
            return bass_ackwards_prd::render(snapshot, id.ok_or(ExportError::ContestIdRequired)?);
        }
        ExportScope::Forge => {
            return forge::render(snapshot, id.ok_or(ExportError::ContestIdRequired)?);
        }
        ExportScope::Forecast => {
            return forecast::render(snapshot, id.ok_or(ExportError::ContestIdRequired)?);
        }
        ExportScope::Decide => {
            return decide::render(snapshot, id.ok_or(ExportError::ContestIdRequired)?);
        }
        ExportScope::Negotiate => {
            return negotiate::render(snapshot, id.ok_or(ExportError::ContestIdRequired)?);
        }
        ExportScope::BlowItUp => {
            return blow_it_up::render(snapshot, id.ok_or(ExportError::ContestIdRequired)?);
        }
        ExportScope::NegativeNancy => {
            return negative_nancy::render(snapshot, id.ok_or(ExportError::ContestIdRequired)?);
        }
        ExportScope::Readback => {
            return readback::render(snapshot, id.ok_or(ExportError::ContestIdRequired)?);
        }
        ExportScope::Debugging => {
            return debugging::render(snapshot, id.ok_or(ExportError::ContestIdRequired)?);
        }
        ExportScope::Trace => {
            return trace::render(snapshot, id.ok_or(ExportError::ContestIdRequired)?);
        }
        ExportScope::Rank => {
            return rank::render(snapshot, id.ok_or(ExportError::ContestIdRequired)?);
        }
        _ => {}
    }
    let mut events: Vec<_> = snapshot.events.iter().collect();
    events.sort_by_key(|e| e.commit.seq);
    let mut ids = BTreeSet::new();
    let mut seqs = BTreeSet::new();
    for e in &events {
        if !e.content.is_durable() || !ids.insert(e.base.id) || !seqs.insert(e.commit.seq) {
            return Err(ExportError::InvalidSnapshot);
        }
    }
    // A snapshot may include clear history; only the current room epoch is visible.
    let start = events
        .iter()
        .rposition(|e| matches!(e.content, EnvelopePayload::RoomCleared(_)))
        .map_or(0, |i| i + 1);
    let events = &events[start..];
    let mut kinds = BTreeMap::new();
    for (id, kind) in events.iter().filter_map(|e| contest_kind(&e.content)) {
        if kinds
            .insert(id, kind)
            .is_some_and(|previous| previous != kind)
        {
            return Err(ExportError::InvalidSnapshot);
        }
    }
    for (event_id, artifact) in &snapshot.artifacts {
        let event = snapshot
            .events
            .iter()
            .find(|e| e.base.id == *event_id)
            .ok_or(ExportError::InvalidSnapshot)?;
        if !matches!(
            event.content,
            EnvelopePayload::ContestArtifact(_) | EnvelopePayload::ContestReport(_)
        ) {
            return Err(ExportError::InvalidSnapshot);
        }
        // Old-epoch projections are ignored with their events.
        if let Some(kind) = contest_id(&event.content).and_then(|id| kinds.get(&id))
            && !matches!(
                (kind, artifact),
                (ContestKind::Tournament, PublicArtifact::Tournament { .. })
                    | (ContestKind::Grill, PublicArtifact::Grill { .. })
            )
        {
            return Err(ExportError::InvalidSnapshot);
        }
    }
    if let Some(id) = id {
        let kind = kinds.get(&id).ok_or(ExportError::ContestNotFound)?;
        let expected = scope_kind(&scope).ok_or(ExportError::UnsupportedScope)?;
        if *kind != expected {
            return Err(ExportError::ScopeMismatch);
        }
    }
    let mut references = transcript_source_messages(events.iter().copied(), id);
    // Replies and regenerations are linked by logical message identity. Expand
    // within this contest's selected source chain without including other room replies.
    loop {
        let before = references.len();
        for e in events {
            match &e.content {
                EnvelopePayload::MessageFinal(s)
                    if references.contains(&s.in_reply_to_message_id) =>
                {
                    references.insert(s.completed.generation.message_id);
                }
                EnvelopePayload::MessageSuperseded(s)
                    if references.contains(&s.superseded_message_id) =>
                {
                    references.insert(s.replacement_message_id);
                }
                _ => {}
            }
        }
        if references.len() == before {
            break;
        }
    }
    let cases = transcript_cases(events.iter().copied(), id);
    let superseded: BTreeSet<_> = events
        .iter()
        .filter_map(|e| match &e.content {
            EnvelopePayload::MessageSuperseded(s) => Some(s.superseded_message_id),
            _ => None,
        })
        .collect();
    let typed_crosscheck_work: BTreeSet<_> = events
        .iter()
        .filter_map(|e| match &e.content {
            EnvelopePayload::CrosscheckInventory(v) => Some(v.work_id),
            EnvelopePayload::CrosscheckReview(v) => Some(v.work_id),
            EnvelopePayload::CrosscheckAudit(v) => Some(v.work_id),
            _ => None,
        })
        .collect();
    let mut out = String::from("# Squad transcript\n\n");
    let mut boundaries: BTreeMap<ContestId, BTreeSet<String>> = BTreeMap::new();
    let peer_ids: BTreeSet<_> = events
        .iter()
        .filter_map(|e| match &e.content {
            EnvelopePayload::TournamentSetup(s) if s.jury == TournamentJury::Peers => {
                Some(s.contest_id)
            }
            _ => None,
        })
        .collect();
    let peer_cases: BTreeSet<_> = events
        .iter()
        .filter_map(|e| match &e.content {
            EnvelopePayload::CaseOpened(c)
                if c.contest_id.is_some_and(|id| peer_ids.contains(&id)) =>
            {
                Some(c.case_id)
            }
            _ => None,
        })
        .collect();
    let peer_rankings: BTreeMap<_, _> = events
        .iter()
        .filter_map(|e| match &e.content {
            EnvelopePayload::TournamentRanking(r) if r.peer.is_some() => {
                Some(((r.contest_id, r.round), r))
            }
            _ => None,
        })
        .collect();
    let mut provider_diagnostics = BTreeSet::new();
    for e in events {
        let message_id = match &e.content {
            EnvelopePayload::MessageFinal(s) => Some(s.completed.generation.message_id),
            EnvelopePayload::UserMessage(s) => Some(s.input.message_id),
            _ => None,
        };
        if id.is_some()
            && contest_id(&e.content) != id
            && !message_id.is_some_and(|m| references.contains(&m))
            && !matches!(&e.content, EnvelopePayload::CaseRuling(s) if cases.contains(&s.case_id))
            && !matches!(&e.content, EnvelopePayload::UserMessage(s) if s.case_id.is_some_and(|case| cases.contains(&case)))
        {
            continue;
        }
        if let EnvelopePayload::UsageRecord(u) = &e.content
            && (shareable_room
                || !u.provider_metadata.contains_key("provider_error")
                || !provider_diagnostics.insert((u.work_id, u.attempt)))
        {
            continue;
        }
        if census::render(&mut out, &e.content) {
            continue;
        }
        if let EnvelopePayload::ContestArtifact(a) = &e.content
            && a.work_id
                .is_some_and(|w| !typed_crosscheck_work.contains(&w))
            && let Some(text) = crosscheck::partial(a, &e.base.sender)
        {
            out.push_str(&text);
            continue;
        }
        if let Some(text) = crosscheck::render_committed(&e.content, events) {
            out.push_str(&text);
            continue;
        }
        let survey_claims = if let Some(current_contest) = contest_id(&e.content) {
            events
                .iter()
                .rev()
                .find_map(|event| match &event.content {
                    EnvelopePayload::SurveyClaims(claims)
                        if claims.contest_id == current_contest =>
                    {
                        Some(claims.extraction.claims.as_slice())
                    }
                    _ => None,
                })
                .unwrap_or(&[])
        } else {
            &[]
        };
        let ballots = events
            .iter()
            .filter_map(|event| match &event.content {
                EnvelopePayload::SurveyVote(vote) => Some((false, vote)),
                EnvelopePayload::SurveyRevote(vote) => Some((true, vote)),
                _ => None,
            })
            .collect::<Vec<_>>();
        if let Some(text) = survey::render_document(&e.content, survey_claims, &ballots) {
            out.push_str(&text);
            continue;
        }
        if probe::render(&mut out, &e.content) {
            continue;
        }
        match &e.content {
            EnvelopePayload::CaseRuling(r) if peer_cases.contains(&r.case_id) => continue,
            EnvelopePayload::TournamentChampion(c) if peer_ids.contains(&c.contest_id) => {
                banner(&mut out, Banner::Champion);
                heading(
                    &mut out,
                    &format!("Champion: {} · trophies {}", c.champion, c.trophies),
                );
                if let Some((_, r)) = peer_rankings
                    .iter()
                    .rev()
                    .find(|((id, _), _)| *id == c.contest_id)
                    && let Some(p) = &r.peer
                    && let Some(other) = r.ranking.iter().find(|r| r.nick != c.champion)
                {
                    paragraph(
                        &mut out,
                        &format!(
                            "Final: {} {} over {} {} · participants judging.",
                            c.champion,
                            tournament_votes::score(p, &c.champion)
                                .unwrap_or_else(|| "forfeit".into()),
                            other.nick,
                            tournament_votes::score(p, &other.nick)
                                .unwrap_or_else(|| "forfeit".into())
                        ),
                    );
                }
                for p in &c.placements {
                    paragraph(&mut out, &format!("{}. {}", p.placement, p.nick));
                }
                continue;
            }
            _ => {}
        }
        match &e.content {
            EnvelopePayload::UserMessage(s) => {
                heading(&mut out, &e.base.sender.to_string());
                for q in &s.resolved_quotes {
                    block(&mut out, &format!("Quote from {}", q.author), &q.text);
                }
                readable::verbatim(&mut out, s.body.as_str());
            }
            EnvelopePayload::MessageFinal(s) => {
                heading(
                    &mut out,
                    &format!(
                        "{}{}",
                        e.base.sender,
                        if superseded.contains(&s.completed.generation.message_id) {
                            " · superseded"
                        } else {
                            ""
                        }
                    ),
                );
                if shareable_room {
                    readable::verbatim(&mut out, s.content.as_str());
                } else {
                    readable::verbatim_clean(&mut out, &canonical_markdown(s.content.as_str()));
                }
            }
            EnvelopePayload::DebateSetup(s) => {
                heading(&mut out, "Debate");
                block(&mut out, "Topic", &s.topic_text);
                paragraph(&mut out, &format!("Judge: {}", s.judge_model));
                for solution in &s.solutions {
                    heading(&mut out, &format!("Original solution · {}", solution.nick));
                    readable::verbatim(&mut out, solution.text.as_str());
                }
            }
            EnvelopePayload::DebateState(s)
            | EnvelopePayload::ContestState(ContestState::Debate(s)) => {
                let boundary = if s.state == DebateStatus::RoundRunning {
                    Some(Banner::debate_round(
                        s.round as usize,
                        s.total_rounds as usize,
                    ))
                } else if s.state == DebateStatus::Judging {
                    Some(Banner::Verdict)
                } else {
                    None
                };
                if let Some(b) = boundary {
                    let seen = boundaries.entry(s.debate_id).or_default();
                    if seen.insert(b.text()) {
                        banner(&mut out, b);
                    }
                }
                if s.state.is_terminal() {
                    block(
                        &mut out,
                        &format!("Debate · {}", squad_protocol::human::label(&s.state)),
                        &s.terminal_reason
                            .as_ref()
                            .map(squad_protocol::human::label)
                            .unwrap_or_default(),
                    );
                    if let Some(reason) = &s.terminal_reason {
                        terminal_reason_archive(&mut out, reason);
                    }
                }
            }
            EnvelopePayload::DebateTurn(s) => {
                heading(&mut out, &format!("{} · round {}", s.speaker, s.round));
                match &s.outcome {
                    DebateTurnOutcome::Completed { content, .. } => {
                        readable::verbatim(&mut out, content.as_str())
                    }
                    DebateTurnOutcome::Forfeit { reason_code, text } => paragraph(
                        &mut out,
                        &format!(
                            "Forfeit ({}): {text}",
                            squad_protocol::human::label(&reason_code)
                        ),
                    ),
                }
            }
            EnvelopePayload::DebateRoundScore(s) => {
                heading(&mut out, &format!("Debate · round {} score", s.round));
                if let Some(scores) = &s.scores {
                    for (nick, score) in scores {
                        paragraph(
                            &mut out,
                            &format!("{nick}: {}/10\n\n> {}", score.score, score.reason),
                        );
                    }
                } else {
                    paragraph(&mut out, "Unscored");
                }
                for (nick, tally) in &s.tally {
                    paragraph(&mut out, &format!("Tally · {nick}: {tally}"));
                }
            }
            EnvelopePayload::Verdict(s) => {
                let v = &s.verdict;
                heading(&mut out, &format!("Verdict · judge {}", s.completed.model));
                paragraph(&mut out, &format!("Winner: {}", v.verdict.winner));
                // These are committed public adjudication reasons, not provider reasoning traces.
                block(&mut out, "Decision", &v.verdict.reasoning);
                for score in &v.verdict.scores {
                    for c in &score.criteria {
                        block(
                            &mut out,
                            &format!(
                                "{} · {} · {}/10",
                                score.nick,
                                squad_protocol::human::label(&c.criterion_id),
                                c.score
                            ),
                            &c.reasoning,
                        );
                    }
                }
                for total in &v.weighted_totals {
                    paragraph(
                        &mut out,
                        &format!("Weighted total · {}: {}", total.nick, total.total),
                    );
                }
                for (nick, tally) in &v.round_tally {
                    paragraph(
                        &mut out,
                        &format!("Round score total (points, not rounds won) · {nick}: {tally}"),
                    );
                }
                if let Some(reason) = &v.verdict.tally_override_reason {
                    block(&mut out, "Why the judge overrode the round score", reason);
                }
                for suggestion in &v.verdict.what_to_steal_from_loser {
                    block(&mut out, "What to steal from loser", suggestion);
                }
            }
            payload if tournament::render(&mut out, payload) => {
                if let EnvelopePayload::TournamentRanking(ranking) = payload
                    && ranking.peer.is_none()
                    && ranking
                        .ranking
                        .iter()
                        .filter_map(|row| row.critique.as_deref())
                        .any(tournament::has_comparison_reference)
                {
                    tournament::comparison_legend(
                        &mut out,
                        snapshot.tournament_labels.get(&ranking.case_id),
                    );
                }
                if let EnvelopePayload::TournamentEntry(entry) = payload {
                    let failed=events.iter().any(|e|matches!(&e.content,EnvelopePayload::TournamentState(s) if s.contest_id==entry.contest_id && ((s.round==entry.round && s.replay>entry.replay) || (s.state==TournamentStatus::Failed && s.round==entry.round && s.replay==entry.replay))));
                    if failed {
                        paragraph(
                            &mut out,
                            "Failed replay run: no accepted ranking or elimination from this execution.",
                        );
                    }
                }
            }
            EnvelopePayload::CaseOpened(s) => {
                if let CaseMaterial::Standalone { messages, question } = &s.material {
                    block(
                        &mut out,
                        &format!("Case · judge {}", s.judge_model),
                        question.as_str(),
                    );
                    for q in messages {
                        block(&mut out, &format!("Source · {}", q.author), &q.text);
                    }
                }
            }
            EnvelopePayload::CaseRuling(s) => block(
                &mut out,
                &format!("Judge {}", s.completed.model),
                s.content.as_str(),
            ),
            EnvelopePayload::ContestCollecting(s) => block(
                &mut out,
                &format!("{} · question", s.kind.as_str()),
                &s.question,
            ),
            EnvelopePayload::ContestPickRequested(s) => paragraph(
                &mut out,
                &format!(
                    "Pick {}: {}",
                    s.required_picks,
                    s.eligible
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ),
            EnvelopePayload::ContestPicked(s) => paragraph(
                &mut out,
                &format!(
                    "Selected: {}",
                    s.nicks
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ),
            EnvelopePayload::ContestState(ContestState::Selection(s)) => {
                heading(
                    &mut out,
                    &format!("Selection · {}", squad_protocol::human::label(&s.state)),
                );
                for a in &s.answers {
                    block(&mut out, &format!("Answer · {}", a.nick), &a.text);
                }
            }
            EnvelopePayload::ContestState(ContestState::Generic(s)) => {
                if let Some(b) = snapshot.boundaries.get(&e.base.id) {
                    let valid = matches!(
                        (s.kind, b),
                        (
                            ContestKind::Tournament,
                            Banner::Tournament
                                | Banner::TournamentRound { .. }
                                | Banner::Final
                                | Banner::Champion
                        ) | (
                            ContestKind::Grill,
                            Banner::Grill
                                | Banner::GrillRound(_)
                                | Banner::FinalPlan
                                | Banner::Survived
                        )
                    );
                    if !valid {
                        return Err(ExportError::InvalidSnapshot);
                    }
                    if boundaries.entry(s.contest_id).or_default().insert(b.text()) {
                        banner(&mut out, *b);
                    }
                }
                heading(
                    &mut out,
                    &format!(
                        "{} · {}",
                        s.kind.as_str(),
                        squad_protocol::human::label(&s.status)
                    ),
                );
                if let Some(reason) = &s.terminal_reason {
                    paragraph(&mut out, &squad_protocol::human::label(reason));
                    terminal_reason_archive(&mut out, reason);
                }
            }
            EnvelopePayload::ContestArtifact(_) | EnvelopePayload::ContestReport(_) => {
                if let Some(artifact) = snapshot.artifacts.get(&e.base.id) {
                    render_artifact(&mut out, artifact);
                }
            }
            EnvelopePayload::GrillSetup(v) => {
                banner(&mut out, Banner::Grill);
                heading(&mut out, &format!("Grill · leader @{}", v.leader));
                paragraph(
                    &mut out,
                    &format!(
                        "Shared floor: {}",
                        v.participants()
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                );
                paragraph(&mut out, &v.focus);
            }
            EnvelopePayload::GrillState(v) => {
                heading(
                    &mut out,
                    &format!(
                        "Grill round {} · {}",
                        v.round,
                        squad_protocol::human::label(&v.state)
                    ),
                );
                if let Some(reason) = &v.terminal_reason {
                    let readable = squad_protocol::human::label(reason);
                    paragraph(
                        &mut out,
                        match reason.as_str() {
                            "rounds_complete" => "All planned rounds are complete.",
                            "leader_failed" => "The plan author could not complete the revision.",
                            "grillers_exhausted" => "No more questioners are available.",
                            "survived" => "The plan survived the questions.",
                            "stopped" => "Stopped at the user's request.",
                            _ => &readable,
                        },
                    );
                    terminal_reason_archive(&mut out, reason);
                }
            }
            EnvelopePayload::GrillPlan(v) => {
                heading(
                    &mut out,
                    &format!("Plan v{} · round {}", v.version, v.round),
                );
                paragraph(&mut out, advice::GRILL);
                readable::verbatim(&mut out, &v.text);
            }
            EnvelopePayload::GrillQuestion(v) => {
                heading(
                    &mut out,
                    &format!(
                        "Round {} · @{} asks @{} · {}",
                        v.round, v.griller, v.leader, v.angle
                    ),
                );
                for (i, q) in v.questions.iter().enumerate() {
                    heading(&mut out, &format!("Question {}", i + 1));
                    readable::verbatim(&mut out, q);
                }
            }
            EnvelopePayload::GrillAnswer(v) => {
                heading(&mut out, &format!("@{} answers", v.leader));
                for answer in &v.answers {
                    heading(&mut out, &format!("Answer {}", answer.question_index + 1));
                    readable::verbatim(&mut out, &answer.answer);
                    paragraph(&mut out, advice::GRILL);
                    heading(&mut out, "Plan changes");
                    readable::verbatim(&mut out, &answer.plan_changes);
                }
            }
            EnvelopePayload::GrillPass(v) => heading(
                &mut out,
                &format!(
                    "Round {} · @{} · {}",
                    v.round,
                    v.griller,
                    match v.reason {
                        squad_protocol::GrillPassReason::Pass => "PASS",
                        squad_protocol::GrillPassReason::Timeout => "SKIPPED (timeout)",
                        squad_protocol::GrillPassReason::Error => "SKIPPED (error)",
                    }
                ),
            ),
            EnvelopePayload::GrillComplete(v) => {
                heading(&mut out, &format!("FINAL PLAN v{}", v.final_plan_version));
                paragraph(
                    &mut out,
                    "Selected final plan; earlier source proposals are not validated by this selection.",
                );
                paragraph(&mut out, advice::GRILL);
                if let Some(plan) = events.iter().find_map(|e| match &e.content {
                    EnvelopePayload::GrillPlan(p) if e.base.id == v.final_plan_event_id => Some(p),
                    _ => None,
                }) {
                    readable::verbatim(&mut out, &plan.text);
                    if let Some(setup) = events.iter().find_map(|event| match &event.content {
                        EnvelopePayload::GrillSetup(setup) if setup.contest_id == v.contest_id => {
                            Some(setup)
                        }
                        _ => None,
                    }) {
                        paragraph(
                            &mut out,
                            "Fixed user constraints (review against the final plan):",
                        );
                        readable::verbatim(&mut out, &setup.focus);
                        for warning in crate::constraints::plan_warnings(&setup.focus, &plan.text) {
                            paragraph(&mut out, &warning);
                        }
                    }
                }
                heading(&mut out, "Complete attributed question-and-answer appendix");
                for item in &v.appendix {
                    heading(
                        &mut out,
                        &format!("@{} · question {}", item.griller, item.question_index + 1),
                    );
                    readable::verbatim(&mut out, &item.question);
                    if let Some(answer) = &item.answer {
                        paragraph(&mut out, advice::GRILL);
                        heading(&mut out, "Answer");
                        readable::verbatim(&mut out, answer);
                    }
                    if let Some(changes) = &item.plan_changes {
                        heading(&mut out, "Plan changes");
                        readable::verbatim(&mut out, changes);
                    }
                }
            }
            EnvelopePayload::WorkState(w) if shareable_room && w.error.is_some() => {
                let error = w.error.as_ref().expect("checked");
                block(
                    &mut out,
                    &format!("Request status · {} · attempt {}", w.target, w.attempt),
                    &room_failure_prose(error, e.commit.accepted_at),
                );
            }
            EnvelopePayload::WorkState(w) if w.contest_id.is_some() && w.error.is_some() => {
                let error = w.error.as_ref().expect("checked");
                block(
                    &mut out,
                    &format!(
                        "Call failure details · {} · attempt {}",
                        w.target, w.attempt
                    ),
                    &squad_protocol::public_failure::message(
                        error.code,
                        error.provider_status,
                        error.provider_message.as_deref().unwrap_or(""),
                        &w.work_id.to_string(),
                    ),
                );
            }
            EnvelopePayload::SystemNotice(s) => block(&mut out, "Notice", s.text.as_str()),
            _ => {} // Explicit allowlist: private records and generic JSON never render.
        }
    }
    Ok(out)
}
fn room_failure_prose(error: &ErrorPayload, received: DateTime) -> String {
    let (cause, next_step) =
        squad_protocol::errors::public_failure(error.code, error.provider_status);
    if error
        .recovery
        .as_ref()
        .is_some_and(|decision| decision.details["resultUnknown"] == true)
    {
        return format!(
            "{cause} The result is unknown and the provider may still charge for this request. Review provider billing and reconcile any outstanding charge before starting new paid work."
        );
    }
    if free_quota::is_allowance_refusal(error) {
        let cause = "The account's daily free-request allowance is exhausted.";
        return match free_quota::provider_reset_at(error, received.timestamp_millis()) {
            Some(reset) => format!(
                "{cause} The recorded provider reset is {} UTC. Wait until that time before resuming free work.",
                reset.format("%Y-%m-%d %H:%M:%S")
            ),
            None => format!(
                "{cause} The provider reset time is unknown. Check the account's free-request allowance before resuming free work."
            ),
        };
    }
    format!("{cause} {next_step}")
}

fn contest_kind(p: &EnvelopePayload) -> Option<(ContestId, ContestKind)> {
    Some(match p {
        EnvelopePayload::TournamentSetup(s) => (s.contest_id, ContestKind::Tournament),
        EnvelopePayload::TournamentState(s) => (s.contest_id, ContestKind::Tournament),
        EnvelopePayload::ContestState(ContestState::Tournament(s)) => {
            (s.contest_id, ContestKind::Tournament)
        }
        EnvelopePayload::CensusSetup(s) => (s.contest_id, ContestKind::Census),
        EnvelopePayload::CensusState(s)
        | EnvelopePayload::ContestState(ContestState::Census(s)) => {
            (s.contest_id, ContestKind::Census)
        }
        EnvelopePayload::CrosscheckSetup(s) => (s.contest_id, ContestKind::Crosscheck),
        EnvelopePayload::CrosscheckState(s) => (s.contest_id, ContestKind::Crosscheck),
        EnvelopePayload::SurveySetup(s) => (s.contest_id, ContestKind::Survey),
        EnvelopePayload::SurveyState(s) => (s.contest_id, ContestKind::Survey),
        EnvelopePayload::ContestState(ContestState::Survey(s)) => {
            (s.contest_id, ContestKind::Survey)
        }
        EnvelopePayload::GrillSetup(s) => (s.contest_id, ContestKind::Grill),
        EnvelopePayload::GrillState(s) | EnvelopePayload::ContestState(ContestState::Grill(s)) => {
            (s.contest_id, ContestKind::Grill)
        }
        EnvelopePayload::GrillQuestion(s) => (s.contest_id, ContestKind::Grill),
        EnvelopePayload::GrillAnswer(s) => (s.contest_id, ContestKind::Grill),
        EnvelopePayload::GrillPass(s) => (s.contest_id, ContestKind::Grill),
        EnvelopePayload::GrillPlan(s) => (s.contest_id, ContestKind::Grill),
        EnvelopePayload::GrillComplete(s) => (s.contest_id, ContestKind::Grill),
        EnvelopePayload::ProbeSetup(s) => (s.contest_id, ContestKind::Probe),
        EnvelopePayload::ProbeState(s) | EnvelopePayload::ContestState(ContestState::Probe(s)) => {
            (s.contest_id, ContestKind::Probe)
        }
        EnvelopePayload::DebateSetup(s) => (s.debate_id, ContestKind::Debate),
        EnvelopePayload::DebateState(s) => (s.debate_id, ContestKind::Debate),
        EnvelopePayload::ContestSetup(s) => (s.contest_id, s.kind),
        EnvelopePayload::ContestCollecting(s) => (s.contest_id, s.kind),
        EnvelopePayload::ContestState(ContestState::Generic(s)) => (s.contest_id, s.kind),
        EnvelopePayload::ContestState(ContestState::Selection(s)) => (s.contest_id, s.kind),
        EnvelopePayload::ContestState(ContestState::Debate(s)) => {
            (s.debate_id, ContestKind::Debate)
        }
        _ => return None,
    })
}
fn contest_id(p: &EnvelopePayload) -> Option<ContestId> {
    if let Some((id, _)) = contest_kind(p) {
        return Some(id);
    }
    match p {
        EnvelopePayload::ForgeSetup(s) => Some(s.contest_id),
        EnvelopePayload::TuneSetup(s) => Some(s.contest_id),
        EnvelopePayload::BassAckwardsPrdSetup(s) => Some(s.contest_id),
        EnvelopePayload::ForgeState(s) => Some(s.contest_id),
        EnvelopePayload::TuneState(s) => Some(s.contest_id),
        EnvelopePayload::BassAckwardsPrdState(s) => Some(s.contest_id),
        EnvelopePayload::ForgePreflight(s) => Some(s.contest_id),
        EnvelopePayload::TunePreflight(s) => Some(s.contest_id),
        EnvelopePayload::BassAckwardsPrdPreflight(s) => Some(s.contest_id),
        EnvelopePayload::ForecastSetup(s) => Some(s.contest_id),
        EnvelopePayload::ForecastState(s) => Some(s.contest_id),
        EnvelopePayload::ForecastPreflight(s) => Some(s.contest_id),
        EnvelopePayload::DecideSetup(s) => Some(s.contest_id),
        EnvelopePayload::DecideState(s) => Some(s.contest_id),
        EnvelopePayload::DecidePreflight(s) => Some(s.contest_id),
        EnvelopePayload::NegotiateSetup(s) => Some(s.contest_id),
        EnvelopePayload::NegotiateState(s) => Some(s.contest_id),
        EnvelopePayload::NegotiatePreflight(s) => Some(s.contest_id),
        EnvelopePayload::BlowItUpSetup(s) => Some(s.contest_id),
        EnvelopePayload::NegativeNancySetup(s) => Some(s.contest_id),
        EnvelopePayload::BlowItUpState(s) => Some(s.contest_id),
        EnvelopePayload::NegativeNancyState(s) => Some(s.contest_id),
        EnvelopePayload::BlowItUpPreflight(s) => Some(s.contest_id),
        EnvelopePayload::NegativeNancyPreflight(s) => Some(s.contest_id),
        EnvelopePayload::ReadbackSetup(s) => Some(s.contest_id),
        EnvelopePayload::ReadbackState(s) => Some(s.contest_id),
        EnvelopePayload::ReadbackPreflight(s) => Some(s.contest_id),
        EnvelopePayload::DebuggingSetup(s) => Some(s.contest_id),
        EnvelopePayload::DebuggingState(s) => Some(s.contest_id),
        EnvelopePayload::DebuggingPreflight(s) => Some(s.contest_id),
        EnvelopePayload::TraceSetup(s) => Some(s.contest_id),
        EnvelopePayload::TraceState(s) => Some(s.contest_id),
        EnvelopePayload::TracePreflight(s) => Some(s.contest_id),
        EnvelopePayload::RankSetup(s) => Some(s.contest_id),
        EnvelopePayload::RankState(s) => Some(s.contest_id),
        EnvelopePayload::RankPreflight(s) => Some(s.contest_id),
        EnvelopePayload::ContestHumanRequested(s) => Some(s.pending.contest_id),
        EnvelopePayload::ContestHumanAnswered(s) => Some(s.contest_id),
        EnvelopePayload::TournamentPreflight(s) => Some(s.base.contest_id),
        EnvelopePayload::TournamentEntry(s) => Some(s.contest_id),
        EnvelopePayload::TournamentRanking(s) => Some(s.contest_id),
        EnvelopePayload::TournamentResult(s) => Some(s.contest_id),
        EnvelopePayload::TournamentChampion(s) => Some(s.contest_id),
        EnvelopePayload::CensusPlan(s) => Some(s.contest_id),
        EnvelopePayload::CensusHunt(s) => Some(s.contest_id),
        EnvelopePayload::CensusLedger(s) => Some(s.contest_id),
        EnvelopePayload::CensusRating(s) => Some(s.contest_id),
        EnvelopePayload::CensusReport(s) => Some(s.contest_id),
        EnvelopePayload::CrosscheckGoal(s) => Some(s.contest_id),
        EnvelopePayload::CrosscheckInventory(s) => Some(s.contest_id),
        EnvelopePayload::CrosscheckGrid(s) => Some(s.contest_id),
        EnvelopePayload::CrosscheckReview(s) => Some(s.contest_id),
        EnvelopePayload::CrosscheckAudit(s) => Some(s.contest_id),
        EnvelopePayload::CrosscheckRuling(s) => Some(s.contest_id),
        EnvelopePayload::CrosscheckAcceptance(s) => Some(s.contest_id),
        EnvelopePayload::CrosscheckReport(s) => Some(s.contest_id),
        EnvelopePayload::CrosscheckPreflight(s) => Some(s.base.contest_id),
        EnvelopePayload::SurveyClaims(s) => Some(s.contest_id),
        EnvelopePayload::SurveyVote(s) | EnvelopePayload::SurveyRevote(s) => Some(s.contest_id),
        EnvelopePayload::SurveySelection(s) => Some(s.contest_id),
        EnvelopePayload::SurveyReport(s) => Some(s.contest_id),
        EnvelopePayload::ProbeExplanation(s) => Some(s.contest_id),
        EnvelopePayload::ProbeCheck(s) => Some(s.contest_id),
        EnvelopePayload::ProbePrediction(s) => Some(s.contest_id),
        EnvelopePayload::ProbeReport(s) => Some(s.contest_id),
        EnvelopePayload::ProbePreflight(s) => Some(s.setup.contest_id),
        EnvelopePayload::UserMessage(s) => s.contest_id.or(s.debate_id),
        EnvelopePayload::DebateTurn(s) => Some(s.debate_id),
        EnvelopePayload::DebateOpening(s) => Some(s.debate_id),
        EnvelopePayload::DebateRoundScore(s) => Some(s.debate_id),
        EnvelopePayload::Verdict(s) => Some(s.debate_id),
        EnvelopePayload::CaseOpened(s) => s.contest_id.or(s.debate_id),
        EnvelopePayload::ContestPickRequested(s) => Some(s.contest_id),
        EnvelopePayload::ContestPicked(s) => Some(s.contest_id),
        EnvelopePayload::ContestArtifact(s) => Some(s.contest_id),
        EnvelopePayload::ContestReport(s) => Some(s.contest_id),
        EnvelopePayload::WorkState(s) => s.contest_id.or(s.debate_id),
        EnvelopePayload::UsageRecord(s) => s.contest_id.or(s.debate_id),
        EnvelopePayload::SystemNotice(s) => s.contest_id.or(s.debate_id),
        _ => None,
    }
}
fn heading(out: &mut String, text: &str) {
    let _ = writeln!(out, "## {}\n", text.replace(['\n', '\r'], " "));
}
fn paragraph(out: &mut String, text: &str) {
    let _ = writeln!(out, "{}\n", text.trim_end());
}
fn block(out: &mut String, title: &str, text: &str) {
    heading(out, title);
    paragraph(out, text);
}
fn banner(out: &mut String, b: Banner) {
    let _ = writeln!(out, "```text\n{}\n```\n", render_default(&b.text()));
}
fn render_artifact(out: &mut String, artifact: &PublicArtifact) {
    match artifact {
        PublicArtifact::Tournament {
            round,
            entries,
            rankings,
            champion,
        } => {
            heading(out, &format!("Tournament · round {round}"));
            for (nick, content) in entries {
                block(out, &format!("Entry · {nick}"), content);
            }
            for r in rankings {
                block(
                    out,
                    &format!(
                        "Placement {} · {} · score {}{}{}",
                        r.placement,
                        r.nick,
                        r.score,
                        if r.eliminated { " · eliminated" } else { "" },
                        if r.failed_replay {
                            " · failed replay"
                        } else {
                            ""
                        }
                    ),
                    &r.critique,
                );
            }
            if let Some(nick) = champion {
                block(out, "Champion", nick.as_str());
            }
        }
        PublicArtifact::Grill { plans, questions } => {
            for p in plans {
                paragraph(out, advice::GRILL);
                block(
                    out,
                    &format!(
                        "{} · version {} · {}",
                        if p.final_plan { "Final plan" } else { "Plan" },
                        p.version,
                        p.author
                    ),
                    &p.content,
                );
            }
            heading(out, "Question-and-answer appendix");
            for q in questions {
                block(
                    out,
                    &format!("Round {} · {} asks", q.round, q.griller),
                    &q.question,
                );
                paragraph(out, advice::GRILL);
                block(out, &format!("{} answers", q.leader), &q.answer);
                block(out, "Resulting plan changes", &q.plan_changes);
            }
        }
    }
}

/// Read-only SQLite source usable while an interactive process holds the room lock.
#[derive(Debug, Clone)]
pub struct StoreExportSource {
    path: std::path::PathBuf,
}
impl StoreExportSource {
    pub fn new(path: impl Into<std::path::PathBuf>) -> Self {
        Self { path: path.into() }
    }
}
impl ExportSource for StoreExportSource {
    fn snapshot(&self) -> Result<ExportSnapshot, ExportError> {
        squad_store::format_guard::check(&self.path).map_err(|_| ExportError::ReadFailed)?;
        let mut db = rusqlite::Connection::open_with_flags(
            &self.path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(|_| ExportError::ReadFailed)?;
        store_snapshot(&mut db).map_err(|_| ExportError::ReadFailed)
    }
}
impl ExportSource for squad_store::Store {
    fn snapshot(&self) -> Result<ExportSnapshot, ExportError> {
        self.call(store_snapshot)
            .map_err(|_| ExportError::ReadFailed)
    }
}

fn store_snapshot(db: &mut rusqlite::Connection) -> squad_store::Result<ExportSnapshot> {
    let tx = db.transaction()?;
    let events = squad_store::events::page(&tx, None, usize::MAX)?;
    let session_id = managed_session_id(&tx);
    let prices = advice::retained_prices(&tx)?;
    let mut tournament_labels = BTreeMap::new();
    for e in &events {
        if let EnvelopePayload::TournamentRanking(ranking) = &e.content {
            let labels = squad_store::tournaments::labels(
                &tx,
                ranking.contest_id,
                ranking.round,
                ranking.replay,
            )?;
            if !labels.is_empty() {
                tournament_labels.insert(ranking.case_id, labels);
            }
        }
    }
    let mut forge_candidates = BTreeMap::new();
    for event in &events {
        if let EnvelopePayload::ContestArtifact(artifact) = &event.content
            && artifact.artifact_kind.as_str() == "forge.judge"
            && let Ok(value) = squad_store::forge::get(&tx, artifact.contest_id, "candidates")
            && let Some(identities) = value["identities"].as_object()
        {
            let candidates = identities
                .iter()
                .filter_map(|(key, identity)| {
                    Some((
                        key.clone(),
                        forge::Candidate {
                            author: identity["author"].as_str()?.to_owned(),
                            fusion: identity["fusion"].as_bool()?,
                            body: value["bodies"][key].as_str()?.to_owned(),
                        },
                    ))
                })
                .collect();
            forge_candidates.insert(artifact.contest_id, candidates);
        }
    }
    tx.commit()?;
    Ok(ExportSnapshot {
        prices,
        session_id,
        events,
        tournament_labels,
        forge_candidates,
        ..Default::default()
    })
}

pub mod advice;

pub mod forge;

pub mod forecast;

pub mod decide;

pub mod negotiate;

pub mod blow_it_up;
pub mod negative_nancy;

pub mod readback;

pub mod debugging;

pub mod trace;

pub mod rank;

pub mod tune;

pub mod bass_ackwards_prd;

/// Durable destination, independent of the process working directory.
pub fn export_dir(data_dir: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    let path = std::path::absolute(data_dir)?.join("exports");
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&path)?;
    if !std::fs::symlink_metadata(&path)?.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotADirectory,
            "export destination is not a directory",
        ));
    }
    Ok(path)
}

/// Publish complete bytes atomically; a restart can safely repeat the same write.
pub fn write_export_file(
    data_dir: &std::path::Path,
    filename: &str,
    bytes: &[u8],
) -> std::io::Result<std::path::PathBuf> {
    if filename.is_empty()
        || std::path::Path::new(filename).components().count() != 1
        || !matches!(
            std::path::Path::new(filename).components().next(),
            Some(std::path::Component::Normal(_))
        )
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "export filename must be one path component",
        ));
    }
    let directory = export_dir(data_dir)?;
    let destination = directory.join(filename);
    let markdown = std::str::from_utf8(bytes).map_err(std::io::Error::other)?;
    squad_store::document::export_markdown(
        &destination,
        markdown,
        squad_store::document::ExportChoice::KeepBoth,
    )
}

/// Read only the persisted managed identity; absent legacy metadata stays absent.
pub(crate) fn managed_session_id(db: &rusqlite::Connection) -> Option<String> {
    db.prepare("SELECT id FROM session_meta ORDER BY created LIMIT 2")
        .ok()
        .and_then(|mut query| {
            let ids = query
                .query_map([], |row| row.get::<_, String>(0))
                .ok()?
                .collect::<Result<Vec<_>, _>>()
                .ok()?;
            (ids.len() == 1)
                .then(|| ids[0].clone())
                .filter(|id| uuid::Uuid::parse_str(id).is_ok())
        })
}

#[cfg(test)]
mod collision_regression {
    #[test]
    fn existing_annotated_export_is_never_silently_replaced() {
        let root = tempfile::tempdir().unwrap();
        let path =
            super::write_export_file(root.path(), "report.md", b"annotated original").unwrap();
        let result = super::write_export_file(root.path(), "report.md", b"replacement");
        assert_eq!(std::fs::read(path).unwrap(), b"annotated original");
        assert!(result.is_err() || result.unwrap().file_name().unwrap() != "report.md");
    }
}
