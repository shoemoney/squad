//! `/save`: write a shareable result of the newest finished contest (or the last
//! assistant message) as Markdown next to where squad was launched. The result is
//! answer-first; `/export` stays the complete transcript and evidence.
#[path = "save_peer.rs"]
mod peer;
use crate::actions::scope_for;
use crate::session::{RoomPort, Session, contest_active};
use squad_core::export::result::{self, ResultMeta};
use squad_protocol::*;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum SaveSource {
    Export { scope: ExportScope, id: ContestId },
    Text(String),
    PartialText(String),
    Partial { scope: ExportScope, id: ContestId },
}
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SaveJob {
    pub request_id: EventId,
    pub source: SaveSource,
    pub mode: String,
    pub kind: Option<ContestKind>,
    pub prompt: String,
    pub explicit: Option<PathBuf>,
    pub cwd: PathBuf,
    /// Run facts for the "How this was produced" section.
    pub meta: ResultMeta,
}

pub(crate) fn kind_of(state: &ContestState) -> ContestKind {
    match state {
        ContestState::Tune(_) => ContestKind::Tune,
        ContestState::BassAckwardsPrd(_) => ContestKind::BassAckwardsPrd,
        ContestState::Forge(_) => ContestKind::Forge,
        ContestState::Forecast(_) => ContestKind::Forecast,
        ContestState::Decide(_) => ContestKind::Decide,
        ContestState::Negotiate(_) => ContestKind::Negotiate,
        ContestState::BlowItUp(_) => ContestKind::BlowItUp,
        ContestState::NegativeNancy(_) => ContestKind::NegativeNancy,
        ContestState::Readback(_) => ContestKind::Readback,
        ContestState::Debugging(_) => ContestKind::Debugging,
        ContestState::Trace(_) => ContestKind::Trace,
        ContestState::Rank(_) => ContestKind::Rank,
        ContestState::Generic(s) => s.kind,
        ContestState::Debate(_) => ContestKind::Debate,
        ContestState::Tournament(_) => ContestKind::Tournament,
        ContestState::Census(_) => ContestKind::Census,
        ContestState::Survey(_) => ContestKind::Survey,
        ContestState::Probe(_) => ContestKind::Probe,
        ContestState::Grill(_) => ContestKind::Grill,
        ContestState::Selection(s) => s.kind,
    }
}
/// A contest that ended on its own terms, not one that failed or was stopped.
fn finished_ok(state: &ContestState) -> bool {
    if contest_active(state) {
        return false;
    }
    let value = serde_json::to_value(state).unwrap_or_default();
    let value = value.get("state").unwrap_or(&value);
    let status = ["state", "status"]
        .iter()
        .find_map(|k| value.get(k).and_then(|v| v.as_str()))
        .unwrap_or("")
        .to_lowercase();
    !["fail", "stop", "cancel", "expire", "reject"]
        .iter()
        .any(|w| status.contains(w))
}
pub fn mode_name(kind: ContestKind) -> String {
    kind.as_str().into()
}
/// Slug of the first 20 characters of the prompt, once `@mentions` and `$mode`
/// tokens are dropped. Lowercase, runs of non-alphanumerics become one hyphen.
pub fn slug(text: &str) -> String {
    let words = text
        .split_whitespace()
        .filter(|w| !w.starts_with('@') && !w.starts_with('$'))
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = String::new();
    for c in words.chars().take(20) {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_owned();
    if out.is_empty() {
        "untitled".into()
    } else {
        out
    }
}
/// One more than the highest `<stem>-N.<ext>` already in `dir` (1 when none).
pub fn next_number(dir: &Path, stem: &str, ext: &str) -> u32 {
    let prefix = format!("{stem}-");
    let suffix = format!(".{ext}");
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.strip_prefix(&prefix)?
                .strip_suffix(&suffix)?
                .parse::<u32>()
                .ok()
        })
        .max()
        .map_or(1, |n| n + 1)
}

/// Decide what to save from the current session. Pure: no I/O.
pub fn plan(
    session: &Session,
    focused: Option<EventId>,
    path: Option<String>,
    request_id: EventId,
    cwd: PathBuf,
) -> Result<SaveJob, String> {
    let records = &session.snapshot.context.records;
    let explicit = path.map(PathBuf::from);
    let latest = session.contests.iter().rev().find_map(|(id, view)| {
        let state = view.state.as_ref()?;
        let picked = session.snapshot.events.iter().any(|e| {
            matches!(&e.content,
            EnvelopePayload::ContestPicked(p) if p.contest_id == *id)
        });
        (!contest_active(state) || picked).then(|| (*id, kind_of(state)))
    });
    if let Some((id, kind)) = latest {
        let view = &session.contests[&id];
        // Setup belongs to this contest, even when its initiating room message
        // had no contest id (or has been paged out of the transcript).
        let setup = view.setup.as_ref().or_else(|| {
            session.snapshot.events.iter().find_map(|event| {
                let setup = match &event.content {
                    EnvelopePayload::ContestSetup(s)
                    | EnvelopePayload::RankSetup(s)
                    | EnvelopePayload::ForgeSetup(s)
                    | EnvelopePayload::ForecastSetup(s)
                    | EnvelopePayload::DecideSetup(s)
                    | EnvelopePayload::NegotiateSetup(s)
                    | EnvelopePayload::BlowItUpSetup(s)
                    | EnvelopePayload::NegativeNancySetup(s)
                    | EnvelopePayload::ReadbackSetup(s)
                    | EnvelopePayload::DebuggingSetup(s)
                    | EnvelopePayload::TraceSetup(s)
                    | EnvelopePayload::TuneSetup(s)
                    | EnvelopePayload::BassAckwardsPrdSetup(s) => s,
                    _ => return None,
                };
                (setup.contest_id == id).then_some(setup)
            })
        });
        let key = match kind {
            ContestKind::Rank => "criterion",
            ContestKind::Forge | ContestKind::Debugging => "brief",
            ContestKind::Decide => "decision",
            ContestKind::Negotiate => "ourSide",
            ContestKind::Readback => "spec",
            ContestKind::BlowItUp => "target",
            ContestKind::NegativeNancy => "target",
            ContestKind::BassAckwardsPrd => "endResult",
            ContestKind::Tune => "prompt",
            _ => "question",
        };
        let prompt = setup
            .and_then(|setup| setup.settings.get(key)?.as_str().map(str::to_owned))
            .or_else(|| {
                session
                    .snapshot
                    .events
                    .iter()
                    .find_map(|event| match &event.content {
                        EnvelopePayload::ContestPreflight(p) if p.contest_id == id => {
                            p.settings.get(key)?.as_str().map(str::to_owned)
                        }
                        EnvelopePayload::CrosscheckSetup(c) if c.contest_id == id => {
                            Some(c.plan.to_string())
                        }
                        _ => None,
                    })
            })
            .or_else(|| {
                let view = session.debates.get(&id)?;
                view.setup
                    .as_ref()
                    .map(|setup| setup.topic_text.to_string())
                    .or_else(|| view.topic.clone())
            })
            .or_else(|| session.tournaments.get(&id).map(|v| v.prompt.clone()))
            .or_else(|| {
                session
                    .census
                    .get(&id)?
                    .setup
                    .as_ref()
                    .map(|s| s.plan.text.to_string())
            })
            .or_else(|| {
                session
                    .probes
                    .get(&id)?
                    .setup
                    .as_ref()
                    .map(|s| s.brief.observation.to_string())
            })
            .or_else(|| session.grills.get(&id).map(|v| v.focus.clone()))
            .or_else(|| {
                view.survey
                    .as_ref()?
                    .artifacts
                    .iter()
                    .find_map(|p| match p {
                        EnvelopePayload::SurveySetup(s) => Some(s.question.to_string()),
                        _ => None,
                    })
            })
            .or_else(|| match view.state.as_ref()? {
                ContestState::Selection(selection) => records
                    .iter()
                    .find(|record| record.message_id == Some(selection.question_message_id))
                    .map(|record| record.content.clone()),
                _ => None,
            })
            .or_else(|| {
                records
                    .iter()
                    .filter(|r| r.author == Actor::Me && r.contest_id == Some(id))
                    .min_by_key(|r| r.seq)
                    .map(|r| r.content.clone())
            })
            .unwrap_or_else(|| mode_name(kind));
        let partial = match view.state.as_ref() {
            Some(ContestState::Selection(s)) => matches!(
                s.state,
                ContestSelectionStatus::Stopped | ContestSelectionStatus::Failed
            ),
            state => !state.is_some_and(finished_ok),
        };
        let has_partial = matches!(view.state.as_ref(), Some(ContestState::Selection(selection)) if !selection.answers.is_empty())
            || !view.artifacts.is_empty()
            || !view.reports.is_empty()
            || view
                .work
                .values()
                .any(|w| w.status == WorkStatus::Completed)
            || session.snapshot.context.records.iter().any(|r| {
                r.contest_id == Some(id)
                    && matches!(r.author, Actor::Member(_))
                    && !r.content.trim().is_empty()
            })
            || session.transcript.cards.values().any(|c| {
                c.work_id.is_some_and(|w| view.work.contains_key(&w)) && !c.text.trim().is_empty()
            });
        if partial && !has_partial {
            return Err(format!(
                "No partial {} result is available for ‘{}’. Try /export {} to inspect this contest.",
                mode_name(kind),
                prompt,
                mode_name(kind)
            ));
        }
        let meta = run_meta(session, id, kind, &prompt, partial);
        return Ok(SaveJob {
            request_id,
            source: if let Some(ContestState::Selection(selection)) = view.state.as_ref() {
                let text = selection
                    .answers
                    .iter()
                    .map(|answer| format!("## @{}\n\n{}", answer.nick, answer.text))
                    .collect::<Vec<_>>()
                    .join("\n\n");
                if partial {
                    SaveSource::PartialText(text)
                } else {
                    SaveSource::Text(text)
                }
            } else if view.state.as_ref().is_some_and(finished_ok) {
                SaveSource::Export {
                    scope: scope_for(kind),
                    id,
                }
            } else {
                SaveSource::Partial {
                    scope: scope_for(kind),
                    id,
                }
            },
            mode: mode_name(kind),
            kind: Some(kind),
            prompt,
            explicit,
            cwd,
            meta,
        });
    }
    let message = focused
        .and_then(|id| records.iter().find(|r| r.event_id == id))
        .or_else(|| {
            records
                .iter()
                .filter(|r| matches!(r.author, Actor::Member(_)) && !r.content.trim().is_empty())
                .max_by_key(|r| r.seq)
        })
        .ok_or(
            "Nothing to save; ask a question or finish a contest first.\nTry: @all <question>",
        )?;
    Ok(SaveJob {
        request_id,
        source: SaveSource::Text(message.content.clone()),
        mode: "message".into(),
        kind: None,
        prompt: message.content.clone(),
        explicit,
        cwd,
        meta: result::answer_metadata(&session.snapshot.events, message.event_id),
    })
}

/// Facts about the run that the exporter cannot see: who took part, what it
/// cost, and when it finished. Read from the committed events of this contest.
fn run_meta(
    session: &Session,
    id: ContestId,
    kind: ContestKind,
    prompt: &str,
    partial: bool,
) -> ResultMeta {
    let mut meta = result::metadata(&session.snapshot.events, id, kind, prompt, partial);
    meta.provenance = squad_core::export::advice::provenance_with_prices(
        &session.snapshot.events,
        Some(id),
        None,
        &session.snapshot.document_prices,
    );
    if session.snapshot.events.iter().any(|e| matches!(&e.content, EnvelopePayload::TournamentSetup(s) if s.contest_id == id && s.jury == TournamentJury::Peers)) {
        meta.cost_usd = peer::cost(&session.snapshot.events, id);
        meta.judge = Some("Entrants (peer voting)".into());
    }
    meta
}

pub(crate) fn write_document(path: &Path, markdown: &str) -> std::io::Result<()> {
    squad_store::document::write_private(
        path,
        squad_core::export::canonical_markdown(markdown).as_bytes(),
        false,
    )
}
/// `<dir>/<slug>-N.md` with N one past the highest existing number; never overwrites.
pub fn write_numbered(dir: &Path, slug: &str, markdown: &str) -> std::io::Result<PathBuf> {
    write_document_numbered(dir, slug, &crate::markdown::sanitize(markdown))
}
// Only the structured document builder uses these byte-preserving disk writers.
// Generic Markdown exports retain their terminal-control safety contract.
fn write_document_numbered(dir: &Path, slug: &str, markdown: &str) -> std::io::Result<PathBuf> {
    let directory = std::path::absolute(dir)?;
    let dir = directory.as_path();
    let mut n = next_number(dir, slug, "md");
    loop {
        let path = dir.join(format!("{slug}-{n}.md"));
        match write_document(&path, markdown) {
            Ok(()) => {
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e),
        }
    }
}
/// An explicit destination is used as given; an existing file is refused with the
/// next free numbered name as a suggestion.
pub fn write_explicit(path: &Path, markdown: &str) -> std::io::Result<PathBuf> {
    write_document_explicit(path, &crate::markdown::sanitize(markdown))
}
fn write_document_explicit(path: &Path, markdown: &str) -> std::io::Result<PathBuf> {
    let absolute = std::path::absolute(path)?;
    let path = absolute.as_path();
    match write_document(path, markdown) {
        Ok(()) => Ok(absolute),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            let dir = path.parent().unwrap_or_else(|| Path::new("."));
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "save".into());
            let ext = path
                .extension()
                .map_or("md".into(), |e| e.to_string_lossy().into_owned());
            let n = next_number(dir, &stem, &ext);
            Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!(
                    "{} already exists; try {stem}-{n}.{ext}",
                    path.file_name().unwrap_or_default().to_string_lossy()
                ),
            ))
        }
        Err(e) => Err(e),
    }
}
fn write_error(_path: &Path, error: &std::io::Error) -> String {
    let cause = match error.kind() {
        std::io::ErrorKind::NotFound => "The save destination's folder does not exist.",
        std::io::ErrorKind::PermissionDenied => "File permissions prevented saving the result.",
        std::io::ErrorKind::AlreadyExists => "A file already exists at the save destination.",
        _ if error.raw_os_error() == Some(28) => "The save destination has no free space.",
        _ => "The result could not be written to the save destination.",
    };
    public_write_error(cause)
}

pub(crate) fn public_write_error(cause: &str) -> String {
    format!(
        "{cause} Saved evidence is kept.\n{}\n1. Recommended: choose a writable folder and save without generating more work: /save out.md\n2. Keep the result and repair the destination before saving again.\nEsc: leave this notice; keep the result.",
        squad_protocol::public_failure::NO_MODEL_CHARGE
    )
}

#[derive(Debug)]
struct SaveFailure {
    message: String,
    cause: squad_protocol::PublicCause,
}
impl SaveFailure {
    fn io(path: &Path, error: &std::io::Error) -> Self {
        Self {
            message: write_error(path, error),
            cause: squad_protocol::PublicCause::LocalIo {
                operation: squad_protocol::IoOperation::WriteResult,
                kind: squad_protocol::IoFailure::from_io(error),
            },
        }
    }
}
fn reject(request_id: EventId, failure: SaveFailure) -> RequestResult {
    RequestResult::Rejected {
        request_id,
        error: ErrorPayload {
            code: ErrorCode::INVALID_COMMAND,
            text: Text::diagnostic(failure.message).with_public_cause(failure.cause),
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
    }
}
/// A contest whose prompt never reached the session (a PRD's end result lives
/// only in the room's store) is named from the first line of its own export.
fn topic_from_export(md: &str) -> Option<String> {
    md.lines()
        .find_map(|l| l.strip_prefix("**End result:** "))
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty())
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SavedResult {
    pub path: PathBuf,
    pub markdown: String,
    pub acknowledgement: String,
}
impl SavedResult {
    /// Split only at directory boundaries so menu wrapping retains the filename.
    pub fn menu_location(&self) -> String {
        let path = crate::startup::wrap_path(&crate::startup::tidy_path(&self.path), 60);
        if self.path.is_file() {
            path
        } else {
            format!("{path}\n(file missing; use /save to save a fresh copy here)")
        }
    }
    pub fn reader_location(&self, width: usize) -> String {
        let name = self.path.file_name().unwrap_or_default().to_string_lossy();
        let name = crate::startup::shorten_middle(&name, width);
        let path = crate::startup::tidy_path(&self.path);
        if self.path.is_file() {
            format!("{name} · {path}")
        } else {
            format!("{name} · file missing; /save fresh copy · {path}")
        }
    }
    pub fn location(&self) -> String {
        let path = crate::startup::tidy_path(&self.path);
        if self.path.is_file() {
            path
        } else {
            format!("{path} (file missing; use /save to save a fresh copy here)")
        }
    }
}
/// Structured save completion used by guided chaining; no parsing of UI notices.
async fn prepare_artifact(
    room: &dyn RoomPort,
    job: &SaveJob,
) -> Result<(String, ResultMeta, String, bool), SaveFailure> {
    let partial = matches!(
        job.source,
        SaveSource::Partial { .. } | SaveSource::PartialText(_)
    );
    let mut meta = job.meta.clone();
    meta.partial = partial;
    // Native/text saves also obtain identity from the committed store export.
    meta.session_id = room
        .export(ExportScope::Room, None)
        .await
        .ok()
        .and_then(|full| result::managed_session(&full));
    let mut prompt = job.prompt.clone();
    let exported = match &job.source {
        SaveSource::Export { scope, id } | SaveSource::Partial { scope, id } => {
            Some(room.export(scope.clone(), Some(*id)).await)
        }
        _ => None,
    };
    if let Some(Ok(md)) = &exported
        && prompt == job.mode
        && let Some(topic) = topic_from_export(md)
    {
        meta.topic.clone_from(&topic);
        prompt = topic;
    }
    let kind = job.kind.unwrap_or(ContestKind::Debate);
    let markdown = match (&job.source, exported) {
        (SaveSource::PartialText(text) | SaveSource::Text(text), _) if job.kind.is_some() => {
            result::render_answers(text, &meta)
        }
        (SaveSource::Text(text) | SaveSource::PartialText(text), _) => {
            if meta.label == "Patch" {
                // This branch receives the app-owned Patch document builder.
                let mut document = text.clone();
                result::append_contributor_changes(&mut document, &meta.contributor_changes);
                result::finish_saved(&document, &meta)
            } else {
                result::render_reply(text, &meta)
            }
        }
        (SaveSource::Partial { .. }, Some(Ok(md))) if !md.trim().is_empty() => {
            render_saved_export(&md, kind, &meta)
        }
        (SaveSource::Partial { .. }, _) => {
            return Err(SaveFailure {
                message: format!(
                    "No partial {} result is available for ‘{}’. Try /export {} to inspect this contest.",
                    job.mode, prompt, job.mode
                ),
                cause: squad_protocol::PublicCause::source(
                    "No partial result is available for this contest.",
                ),
            });
        }
        (SaveSource::Export { .. }, Some(Ok(md))) => render_saved_export(&md, kind, &meta),
        (SaveSource::Export { .. }, Some(Err(e))) => {
            return Err(SaveFailure {
                cause: squad_protocol::PublicCause::Code { code: e.code },
                message: e.message,
            });
        }
        (SaveSource::Export { .. }, None) => unreachable!("export sources always export"),
    };
    Ok((
        squad_core::export::canonical_markdown(&markdown),
        meta,
        prompt,
        partial,
    ))
}

fn render_saved_export(md: &str, kind: ContestKind, meta: &result::ResultMeta) -> String {
    let mut rendered = result::render(md, kind, meta);
    if kind == ContestKind::Tournament
        && let Some(start) = md.find(squad_core::export::TOURNAMENT_EXCHANGE_HEADING)
    {
        let end = md.rfind("\n## Complete record\n").unwrap_or(md.len());
        if let Some(exchange) = md.get(start..end) {
            rendered.push_str(exchange);
        }
    }
    rendered
}

pub async fn save_artifact(room: &dyn RoomPort, job: SaveJob) -> Result<SavedResult, String> {
    save_artifact_typed(room, job)
        .await
        .map_err(|failure| failure.message)
}
async fn save_artifact_typed(
    room: &dyn RoomPort,
    job: SaveJob,
) -> Result<SavedResult, SaveFailure> {
    let (markdown, meta, prompt, partial) = prepare_artifact(room, &job).await?;
    write_prepared_artifact(job, markdown, &meta, &prompt, partial).await
}

async fn write_prepared_artifact(
    job: SaveJob,
    markdown: String,
    meta: &result::ResultMeta,
    prompt: &str,
    partial: bool,
) -> Result<SavedResult, SaveFailure> {
    let lines = result::line_count(&markdown);
    let cwd = job.cwd.clone();
    let explicit = job.explicit.as_ref().map(|p| {
        if p.is_absolute() {
            p.clone()
        } else {
            job.cwd.join(p)
        }
    });
    let name = if partial {
        format!("{}-partial", slug(prompt))
    } else {
        slug(prompt)
    };
    let destination = explicit
        .clone()
        .unwrap_or_else(|| cwd.join(format!("{name}-{}.md", next_number(&cwd, &name, "md"))));
    let saved_markdown = markdown.clone();
    match tokio::task::spawn_blocking(move || match explicit {
        Some(path) => write_document_explicit(&path, &markdown),
        None => write_document_numbered(&cwd, &name, &markdown),
    })
    .await
    {
        Ok(Ok(path)) => {
            let prefix = format!(
                "Saved {} ({lines} lines) → ",
                match job.kind {
                    None => "message".to_owned(),
                    Some(_) if partial => format!("partial {} result", meta.label),
                    Some(_) => format!("{} result", meta.label),
                }
            );
            Ok(SavedResult {
                path: path.clone(),
                markdown: saved_markdown,
                acknowledgement: format!("{prefix}{}", crate::startup::tidy_path(&path)),
            })
        }
        Ok(Err(e)) => Err(SaveFailure::io(&destination, &e)),
        Err(_) => Err(SaveFailure {
            message: public_write_error("The save operation stopped unexpectedly."),
            cause: squad_protocol::PublicCause::source("The save operation stopped unexpectedly."),
        }),
    }
}

/// Existing /save clients keep their acknowledgement contract.
pub type SaveAcknowledgement = (RequestResult, Option<(ContestId, SavedResult)>);
pub type GuidedSave = (ContestId, Result<SavedResult, String>);
pub async fn save_file_recorded(room: &dyn RoomPort, job: SaveJob) -> SaveAcknowledgement {
    let request_id = job.request_id;
    let contest = job
        .meta
        .contest_id
        .as_ref()
        .and_then(|s| s.parse::<ContestId>().ok());
    match save_artifact_typed(room, job).await {
        Ok(saved) => (
            RequestResult::Internal(InternalResult::Text {
                text: saved.acknowledgement.clone(),
            }),
            contest.map(|id| (id, saved)),
        ),
        Err(message) => (reject(request_id, message), None),
    }
}
pub async fn save_file(room: &dyn RoomPort, job: SaveJob) -> RequestResult {
    save_file_recorded(room, job).await.0
}

/// Reuse a result already saved by /save or an earlier TUI session. Only files
/// with this result's filename prefix and exact provenance marker are read.
pub async fn save_once(room: &dyn RoomPort, job: SaveJob) -> Result<SavedResult, String> {
    let (prepared, committed_meta, prompt, partial) = prepare_artifact(room, &job)
        .await
        .map_err(|failure| failure.message)?;
    let mut lookup = job.clone();
    lookup.meta = committed_meta.clone();
    let existing = tokio::task::spawn_blocking(move || {
        let marker = result::reference_line(&lookup.meta)?;
        let prefix = slug(&lookup.prompt);
        let suffix = match lookup.kind {
            Some(ContestKind::BlowItUp) => Some("-blown-up"),
            Some(ContestKind::Forge) => Some("-forged"),
            Some(ContestKind::BassAckwardsPrd) => Some("-prd"),
            Some(ContestKind::Grill) => Some("-grilled"),
            _ => None,
        };
        let mut paths = std::fs::read_dir(&lookup.cwd)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension().is_some_and(|e| e == "md")
                    && p.file_name().is_some_and(|n| {
                        n.to_string_lossy().starts_with(&prefix)
                            || suffix.is_some_and(|suffix| n.to_string_lossy().contains(suffix))
                    })
            })
            .collect::<Vec<_>>();
        if let Some(path) = lookup.explicit {
            paths.insert(0, path);
        }
        paths.into_iter().find_map(|path| {
            let markdown = std::fs::read_to_string(&path).ok()?;
            markdown.lines().any(|l| l == marker).then(|| SavedResult {
                acknowledgement: format!("Saved to {}", crate::startup::tidy_path(&path)),
                path,
                markdown,
            })
        })
    })
    .await
    .map_err(|e| e.to_string())?;
    match existing {
        Some(saved) if prepared == saved.markdown => Ok(saved),
        _ => write_prepared_artifact(job, prepared, &committed_meta, &prompt, partial)
            .await
            .map_err(|failure| failure.message),
    }
}

#[cfg(test)]
mod public_save_failure_tests {
    #[test]
    fn save_errors_keep_the_cause_without_os_messages_or_credentials() {
        let path = std::path::Path::new("sk-or-v1-private/Bearer-secret.md");
        for (kind, expected) in [
            (std::io::ErrorKind::PermissionDenied, "permissions"),
            (std::io::ErrorKind::NotFound, "does not exist"),
            (std::io::ErrorKind::Other, "could not be written"),
        ] {
            let text = super::write_error(
                path,
                &std::io::Error::new(kind, "Bearer secret {\"messages\":[\"private\"]}"),
            );
            assert!(text.contains(expected));
            assert!(text.contains("Recommended"));
            assert!(text.contains("Esc"));
            assert!(!text.contains("Bearer secret"));
            assert!(!text.contains("sk-or-v1-private"));
            assert!(!text.contains("messages"));
        }
    }
}

#[cfg(test)]
mod tournament_exchange_tests {
    #[test]
    fn saved_result_keeps_the_export_exchange_bytes() {
        let exchange = format!(
            "{}## Round 1\n\n```markdown\n  First | line  \n\tsecond\n```\n",
            squad_core::export::TOURNAMENT_EXCHANGE_HEADING
        );
        let export = format!("# Tournament\n{exchange}\n## Complete record\n");
        let saved = super::render_saved_export(
            &export,
            squad_protocol::ContestKind::Tournament,
            &Default::default(),
        );
        assert!(saved.ends_with(&exchange));
    }
}
