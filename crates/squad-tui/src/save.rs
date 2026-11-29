//! `/save`: write the headline deliverable of the newest finished contest (or the
//! last assistant message) as Markdown next to where squad was launched.
use crate::actions::scope_for;
use crate::session::{RoomPort, Session, contest_active};
use squad_protocol::*;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub enum SaveSource {
    Export { scope: ExportScope, id: ContestId },
    Text(String),
    PartialText(String),
    Partial { scope: ExportScope, id: ContestId },
}
#[derive(Debug, Clone)]
pub struct SaveJob {
    pub request_id: EventId,
    pub source: SaveSource,
    pub mode: String,
    pub kind: Option<ContestKind>,
    pub prompt: String,
    pub explicit: Option<PathBuf>,
    pub cwd: PathBuf,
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
        let prompt = setup
            .and_then(|setup| {
                let key = match kind {
                    ContestKind::Rank => "criterion",
                    ContestKind::Forge | ContestKind::Debugging => "brief",
                    ContestKind::Decide => "decision",
                    ContestKind::Negotiate => "ourSide",
                    ContestKind::Readback => "spec",
                    ContestKind::BlowItUp => "target",
                    ContestKind::BassAckwardsPrd => "endResult",
                    ContestKind::Tune => "prompt",
                    _ => "question",
                };
                setup.settings.get(key)?.as_str().map(str::to_owned)
            })
            .or_else(|| session.debates.get(&id).and_then(|v| v.topic.clone()))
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
    })
}

/// Locate exporter-owned headings without interpreting headings inside code fences.
fn heading_offsets(md: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    let mut offset = 0;
    for line in md.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let marker = trimmed.chars().next().unwrap_or(' ');
        let count = trimmed.chars().take_while(|c| *c == marker).count();
        if matches!(marker, '`' | '~') && count >= 3 {
            match fence {
                Some((c, n)) if c == marker && count >= n => fence = None,
                None => fence = Some((marker, count)),
                _ => {}
            }
        } else if fence.is_none()
            && let Some(title) = line.strip_prefix("## ")
        {
            out.push((offset, title.trim()));
        }
        offset += line.len();
    }
    out
}
/// Extract standalone artifacts only at known exporter boundaries. Reports with
/// multiple substantive sections stay intact; unknown or ambiguous shapes are lossless.
pub fn headline(md: &str, kind: ContestKind) -> String {
    let headings = heading_offsets(md);
    let unique = |title: &str| {
        let mut matches = headings.iter().filter(|(_, t)| *t == title);
        let offset = matches.next()?.0;
        matches.next().is_none().then_some(offset)
    };
    let unique_prefix = |prefix: &str| {
        let mut matches = headings.iter().filter(|(_, t)| t.starts_with(prefix));
        let offset = matches.next()?.0;
        matches.next().is_none().then_some(offset)
    };
    let section = |title: &str, end: &str| {
        let start = unique(title)?;
        let body = start + md[start..].find('\n')? + 1;
        let stop = unique(end)?;
        (stop >= body).then(|| md[body..stop].trim())
    };
    let picked = match kind {
        ContestKind::Debate => unique_prefix("Verdict · debate ").map(|start| md[start..].trim()),
        ContestKind::Grill => unique_prefix("FINAL PLAN v").and_then(|start| {
            let stop = unique("Complete attributed question-and-answer appendix")?;
            (stop > start).then(|| md[start..stop].trim())
        }),
        ContestKind::Decide => {
            unique("Committed proposals and tally inputs").map(|stop| md[..stop].trim())
        }
        ContestKind::Forge => unique("Borda").and_then(|end| {
            // The exporter writes a title, a verdict paragraph, then the full artifact.
            md[..end]
                .strip_prefix("# FORGE\n\n")?
                .split_once("\n\n")
                .map(|(_, body)| body.trim())
        }),
        ContestKind::Tune => section("Winning prompt", "Diff"),
        ContestKind::Readback => section("Final spec", "Convergence"),
        ContestKind::Tournament => {
            let mut champions = headings.iter().filter(|(_, t)| t.starts_with("Champion: "));
            let first = champions.next();
            champions
                .next()
                .is_none()
                .then_some(first)
                .flatten()
                .map(|(start, _)| md[*start..].trim())
        }
        _ => None,
    };
    picked.unwrap_or(md.trim()).to_owned() + "\n"
}

fn create_new(path: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}
fn write_all(mut file: std::fs::File, markdown: &str) -> std::io::Result<()> {
    use std::io::Write;
    file.write_all(markdown.as_bytes())?;
    file.flush()
}
/// `<dir>/<slug>-N.md` with N one past the highest existing number; never overwrites.
pub fn write_numbered(dir: &Path, slug: &str, markdown: &str) -> std::io::Result<PathBuf> {
    let mut n = next_number(dir, slug, "md");
    loop {
        let path = dir.join(format!("{slug}-{n}.md"));
        match create_new(&path) {
            Ok(file) => {
                write_all(file, markdown)?;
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
    match create_new(path) {
        Ok(file) => {
            write_all(file, markdown)?;
            Ok(path.to_path_buf())
        }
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
fn write_error(path: &Path, error: &std::io::Error) -> String {
    let parent = path.parent().unwrap_or_else(|| Path::new("/"));
    match error.kind() {
        std::io::ErrorKind::NotFound if !parent.exists() => format!(
            "Folder {} does not exist. Try: /save out.md",
            parent.display()
        ),
        std::io::ErrorKind::PermissionDenied => format!(
            "Permission denied saving {}. Try: /save out.md in a writable folder.",
            path.display()
        ),
        _ => format!("Could not save {}: {error}", path.display()),
    }
}
fn reject(request_id: EventId, message: String) -> RequestResult {
    RequestResult::Rejected {
        request_id,
        error: ErrorPayload {
            code: ErrorCode::INVALID_COMMAND,
            text: Text::new(message).expect("nonempty save error"),
            retryable: false,
            related_event_id: None,
            work_id: None,
            debate_id: None,
            case_id: None,
            earliest_cursor: None,
            retry_action: None,
            contest_id: None,
            provider_status: None,
            provider_message: None,
        },
    }
}
pub async fn save_file(room: &dyn RoomPort, job: SaveJob) -> RequestResult {
    let partial = matches!(
        job.source,
        SaveSource::Partial { .. } | SaveSource::PartialText(_)
    );
    let markdown = match &job.source {
        SaveSource::PartialText(text) => format!(
            "# Partial {} result\n\nPrompt: {}\n\n{}\n",
            job.mode, job.prompt, text
        ),
        SaveSource::Partial { scope, id } => match room.export(scope.clone(), Some(*id)).await {
            Ok(md) if !md.trim().is_empty() => format!(
                "# Partial {} result\n\nPrompt: {}\n\n{}",
                job.mode, job.prompt, md
            ),
            _ => {
                return reject(
                    job.request_id,
                    format!(
                        "No partial {} result is available for ‘{}’. Try /export {} to inspect this contest.",
                        job.mode, job.prompt, job.mode
                    ),
                );
            }
        },
        SaveSource::Text(text) => text.trim().to_owned() + "\n",
        SaveSource::Export { scope, id } => match room.export(scope.clone(), Some(*id)).await {
            Ok(md) => headline(&md, job.kind.unwrap_or(ContestKind::Debate)),
            Err(e) => return reject(job.request_id, e.message),
        },
    };
    let cwd = job.cwd.clone();
    let request_id = job.request_id;
    let explicit = job.explicit.as_ref().map(|p| {
        if p.is_absolute() {
            p.clone()
        } else {
            job.cwd.join(p)
        }
    });
    let name = if partial {
        format!("{}-partial", slug(&job.prompt))
    } else {
        slug(&job.prompt)
    };
    let destination = explicit
        .clone()
        .unwrap_or_else(|| cwd.join(format!("{name}-{}.md", next_number(&cwd, &name, "md"))));
    match tokio::task::spawn_blocking(move || match explicit {
        Some(path) => write_explicit(&path, &markdown),
        None => write_numbered(&cwd, &name, &markdown),
    })
    .await
    {
        Ok(Ok(path)) => RequestResult::Internal(InternalResult::Text {
            text: format!(
                "Saved {} → {} · {}: {}",
                job.kind.map_or_else(
                    || "message".into(),
                    |kind| format!("{} result", {
                        let label = squad_protocol::human::label(&kind);
                        let mut chars = label.chars();
                        chars
                            .next()
                            .map(|c| c.to_uppercase().to_string() + chars.as_str())
                            .unwrap_or_default()
                    })
                ),
                path.display(),
                if partial { "partial" } else { &job.mode },
                job.prompt
            ),
        }),
        Ok(Err(e)) => reject(request_id, write_error(&destination, &e)),
        Err(e) => reject(request_id, format!("Could not save: {e}")),
    }
}
