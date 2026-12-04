//! Blocking contest fronts. Preview, cap check and confirmation use core receipts.
use super::*;
use crate::mcp::types::ModeArgs;
use rmcp::{
    model::ProgressNotificationParam,
    service::{RequestContext, RoleServer},
};
use std::path::{Path, PathBuf};

/// Internal state ordinals are stages, not user-requested round counts.
fn progress_stage(tool: &str, state: &Value, rounds: u32) -> String {
    let phase = state["state"].as_str().unwrap_or("Preparing");
    let round = state["round"].as_u64().unwrap_or(0);
    if tool == "squad_negative_nancy" {
        return match phase {
            "ATTACKING" if round <= u64::from(rounds) => format!("Attack {round} of {rounds}"),
            "ATTACKING" => format!(
                "Attack {} of {rounds} (after revision)",
                round.saturating_sub(u64::from(rounds).saturating_add(1))
            ),
            "REVISING" => "Revision".into(),
            _ => phase.to_lowercase().replace('_', " "),
        };
    }
    if tool == "squad_grill" && round > 0 {
        return format!("Question {round} of {rounds}");
    }
    match phase {
        "RULING" => "Ruling".into(),
        "ATTACKING" => "Attack".into(),
        "CHALLENGING" => "Challenge".into(),
        _ => phase.to_lowercase().replace('_', " "),
    }
}

fn scrub_focus(args: &mut ModeArgs, key: &config::OpenRouterApiKey) {
    if let Some(focus) = &mut args.focus {
        *focus = key.redact(focus).replace("Bearer [REDACTED]", "[REDACTED]");
    }
}

const MAX_FILE: u64 = 1024 * 1024;

// JSON path fields must be lossless and must not ask json! to serialize an
// arbitrary Path: serde rejects non-Unicode paths, and json! panics on errors.
fn report_path_text(path: &Path) -> Result<&str, BackendError> {
    path.to_str().ok_or_else(|| {
        BackendError::new(
            ErrorCode::INVALID_REFERENCE,
            "Could not export report. The report path is not valid UTF-8.",
        )
    })
}

#[cfg(test)]
fn material(args: &ModeArgs, cwd: &Path, allow: &[PathBuf]) -> Result<String, BackendError> {
    material_with_policy(args, cwd, allow, None)
}

fn material_with_policy(
    args: &ModeArgs,
    cwd: &Path,
    allow: &[PathBuf],
    data_dir: Option<&Path>,
) -> Result<String, BackendError> {
    let refused = || {
        BackendError::new(
            ErrorCode::INVALID_REFERENCE,
            "Path is not safe review material. Set --allow-path DIR to an explicit project root, or supply subject text.",
        )
    };
    match (&args.subject, &args.path) {
        (Some(text), None) if !text.trim().is_empty() && text.len() as u64 <= MAX_FILE => {
            Ok(text.clone())
        }
        (None, Some(path)) => {
            let input = cwd.join(path);
            // Inspect both spellings: a harmless symlink must not hide a credential path.
            let path = input.canonicalize().map_err(|_| refused())?;
            let home = std::env::var_os("HOME").and_then(|p| PathBuf::from(p).canonicalize().ok());
            let data = data_dir.and_then(|p| p.canonicalize().ok());
            if data.as_ref().is_some_and(|d| path.starts_with(d)) {
                return Err(refused());
            }
            let real_cwd = cwd.canonicalize().map_err(|_| refused())?;
            let implicit_safe = real_cwd.parent().is_some()
                && home.as_deref() != Some(real_cwd.as_path())
                && !data.as_ref().is_some_and(|d| real_cwd.starts_with(d));
            // Keep both spellings. Platform aliases (for example /var on macOS)
            // must not break containment, and the supplied spelling must still
            // reject hidden credential paths even when a symlink resolves safely.
            let roots = implicit_safe
                .then(|| (cwd.to_path_buf(), real_cwd))
                .into_iter()
                .chain(allow.iter().filter_map(|p| {
                    let spelled = cwd.join(p);
                    spelled.canonicalize().ok().map(|real| (spelled, real))
                }));
            let allowed = roots
                .filter(|(_, real)| real.is_dir())
                .any(|(spelled_root, root)| {
                    let Ok(real) = path.strip_prefix(&root) else {
                        return false;
                    };
                    let Ok(spelled) = input.strip_prefix(&spelled_root) else {
                        return false;
                    };
                    safe_components(real)
                        && safe_components(spelled)
                        && !root.components().chain(spelled_root.components()).any(|c| {
                            matches!(
                                c.as_os_str().to_str(),
                                Some(".ssh" | ".aws" | ".gnupg" | ".config" | ".git")
                            )
                        })
                });
            if !allowed {
                return Err(refused());
            }
            // The canonical spelling can change after policy validation. Open
            // every component without following links, including directories.
            #[cfg(feature = "e2e-hooks")]
            if let Some(root) = std::env::var_os("SQUAD_E2E_RACE_BARRIER") {
                let root = std::path::PathBuf::from(root);
                std::fs::write(root.join("entered"), b"validated").map_err(|_| refused())?;
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
                while !root.join("release").exists() {
                    if std::time::Instant::now() >= deadline {
                        return Err(refused());
                    }
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            }
            let file = open_material_file(&path).map_err(|_| {
                BackendError::new(ErrorCode::INVALID_REFERENCE, "File cannot be read.")
            })?;
            if !file
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= MAX_FILE)
            {
                return Err(BackendError::new(
                    ErrorCode::MESSAGE_TOO_LARGE,
                    "Expected a regular UTF-8 file of at most 1048576 bytes.",
                ));
            }
            use std::io::Read;
            let mut text = String::new();
            file.take(MAX_FILE + 1)
                .read_to_string(&mut text)
                .map_err(|_| {
                    BackendError::new(
                        ErrorCode::INVALID_REFERENCE,
                        "File must contain UTF-8 text.",
                    )
                })?;
            if text
                .chars()
                .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
            {
                return Err(BackendError::new(
                    ErrorCode::INVALID_REFERENCE,
                    "Binary content is not review material.",
                ));
            }
            if text.len() as u64 > MAX_FILE || text.trim().is_empty() {
                return Err(BackendError::new(
                    ErrorCode::MESSAGE_TOO_LARGE,
                    "Expected 1 to 1048576 bytes of review material.",
                ));
            }
            Ok(text)
        }
        _ => Err(BackendError::new(
            ErrorCode::INVALID_COMMAND,
            "Supply exactly 1 nonempty subject or path, at most 1048576 bytes.",
        )),
    }
}

/// Resolve a previously canonicalized absolute path using directory handles.
/// O_NOFOLLOW on only the leaf does not prevent an intermediate directory from
/// being replaced with a symlink between policy validation and the open.
#[cfg(unix)]
fn open_material_file(path: &Path) -> std::io::Result<std::fs::File> {
    use rustix::fs::{Mode, OFlags, open, openat};
    let mut directory = open(
        "/",
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    let mut components = path.components();
    if !matches!(components.next(), Some(std::path::Component::RootDir)) {
        return Err(std::io::Error::from(std::io::ErrorKind::InvalidInput));
    }
    let mut components = components.peekable();
    while let Some(component) = components.next() {
        let std::path::Component::Normal(name) = component else {
            return Err(std::io::Error::from(std::io::ErrorKind::InvalidInput));
        };
        let mut flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        if components.peek().is_some() {
            flags |= OFlags::DIRECTORY;
        }
        directory = openat(&directory, name, flags, Mode::empty())?;
    }
    Ok(directory.into())
}

#[cfg(not(unix))]
fn open_material_file(path: &Path) -> std::io::Result<std::fs::File> {
    std::fs::File::open(path)
}

fn safe_components(path: &Path) -> bool {
    path.components().all(|c| {
        let std::path::Component::Normal(name) = c else {
            return false;
        };
        let name = name.to_string_lossy().to_ascii_lowercase();
        !name.starts_with('.')
            && !name.starts_with("id_")
            && !matches!(
                name.as_str(),
                "credentials" | "credential" | "authorized_keys" | "known_hosts"
            )
            && ![".pem", ".key", ".p12", ".pfx", ".env"]
                .iter()
                .any(|ext| name.ends_with(ext))
    })
}

pub fn fix(code: ErrorCode) -> Option<&'static str> {
    Some(match code {
        ErrorCode::DAILY_MAX_REACHED => {
            "Use verified free members, reduce rounds, or supply an authorized max_usd covering the quoted bound. The daily cap still applies."
        }
        ErrorCode::CONTEXT_TOO_LARGE => {
            "Shorten the material, reduce rounds where supported, or inspect larger-context members with squad_roster."
        }
        ErrorCode::CONFIG_INVALID => {
            "Configure the server with squad setup and restart it. Never put credentials in tool arguments."
        }
        ErrorCode::INVALID_REFERENCE | ErrorCode::MESSAGE_TOO_LARGE => {
            "Use a nonempty regular UTF-8 plan file of at most 1048576 bytes within the working directory or an allowed root, or pass plan text as subject."
        }
        ErrorCode::INVALID_COMMAND
        | ErrorCode::UNKNOWN_RECIPIENT
        | ErrorCode::TOURNAMENT_ENTRANTS_REQUIRED => {
            "Supply exactly one subject or path, choose distinct nicknames from squad_roster, and use the tool's documented rounds range."
        }
        _ => return None,
    })
}

pub fn alias_options() -> Value {
    json!([
        {"label":"Pin the configured roster IDs", "selected":true,
         "steps":[{"command":"squad catalog"},{"action":"Set the model variables named in the error to explicit catalog IDs and restart the MCP server"}],
         "call":{"name":"squad_roster","arguments":{}}},
        {"label":"Configure a pinned free roster",
         "steps":[{"command":"squad catalog"},{"action":"Choose at least three free catalog model IDs and a free judge, set the server model variables, and restart"}],
         "call":{"name":"squad_roster","arguments":{}}},
        {"label":"Stop here", "action":"Return to caller without model calls"}
    ])
}

// ModeArgs derives struct serialization with scalar/string/vector fields, so
// to_value produces an object; clones retain that shape until the removals.
pub fn options(tool: &str, args: &ModeArgs, code: Option<ErrorCode>) -> Value {
    // Recovery is a small control message, independent of accepted material size.
    // Bound the complete argument object, including vectors and JSON escaping.
    let mut safe_args = args.clone();
    if serde_json::to_vec(&safe_args).map_or(true, |bytes| bytes.len() > 2048) {
        safe_args.subject = Some(
            "Replace this placeholder with review material, or use a permitted file path.".into(),
        );
        safe_args.focus = None;
        safe_args.path = None;
        safe_args.members = None;
    }
    let args = &safe_args;
    let mut retry = serde_json::to_value(args).unwrap_or_default();
    retry.as_object_mut().expect("arguments").remove("max_usd");
    let spending = "Costs up to a newly chosen ceiling; needs max_usd for paid models. Without max_usd, uses verified free models only.";
    let exit =
        json!({"label":"Stop here", "action":"Return to the caller without making another call"});
    if args.subject.is_some() && args.path.is_some() {
        let mut text = retry.clone();
        text.as_object_mut().expect("arguments").remove("path");
        let mut file = retry;
        file.as_object_mut().expect("arguments").remove("subject");
        return json!([
            {"label":"Review only the supplied subject", "selected":true,"description":spending,"call":{"name":tool,"arguments":text}},
            {"label":"Review only the supplied file", "description":spending, "call":{"name":tool,"arguments":file}},
            exit
        ]);
    }
    if code == Some(ErrorCode::CONTEXT_TOO_LARGE)
        && matches!(tool, "squad_negative_nancy" | "squad_grill")
        && args.rounds.unwrap_or(3) > 1
    {
        retry["rounds"] = json!(1);
        return json!([
            {"label":"Retry with one round", "selected":true,"description":spending,"call":{"name":tool,"arguments":retry}},
            {"label":"Inspect larger-context roster models", "call":{"name":"squad_roster","arguments":{}}},
            exit
        ]);
    }
    // Never invent approval to spend money. The caller must choose the ceiling.
    if let Some(m) = retry.as_object_mut() {
        m.remove("max_usd");
        m.remove("members");
        if args
            .rounds
            .is_some_and(|r| !(1..=if tool == "squad_grill" { 10 } else { 5 }).contains(&r))
        {
            m.insert("rounds".into(), json!(1));
        }
        if !matches!(tool, "squad_negative_nancy" | "squad_grill") {
            m.remove("rounds");
        }
        if args.subject.is_none() && args.path.is_none() {
            m.insert(
                "subject".into(),
                json!("Paste the plan text to review here"),
            );
        }
    }
    json!([
        {"label":"Retry with free members", "selected":true,"description":spending,"call":{"name":tool,"arguments":retry}},
        {"label":"Inspect roster and prices", "call":{"name":"squad_roster","arguments":{}}},
        exit
    ])
}

fn mode_submission(result: RequestResult) -> Result<(), BackendError> {
    match result {
        RequestResult::Rejected { error, .. } => Err(BackendError::rejected(&error)),
        other => check_submission(other),
    }
}

async fn progress(ctx: &RequestContext<RoleServer>, n: &mut u64, message: String) {
    *n += 1;
    if let Some(token) = ctx.meta.get_progress_token() {
        tokio::select! {
            biased;
            ()=ctx.ct.cancelled()=>{},
            _=ctx.peer.notify_progress(ProgressNotificationParam::new(token, *n as f64).with_message(message))=>{},
        }
    }
}

fn eligibility_error(min: usize, eligible: usize) -> BackendError {
    BackendError::new(ErrorCode::INVALID_COMMAND, format!(
        "This selection needs at least {min} distinct configured members, with no duplicates or unconfigured names.\nDistinct configured members selected: {eligible}.\n1. Recommended: choose distinct members from this room and request a fresh preview.\n2. Inspect the room's configured members before choosing.\n3. Stop; this submission started no work."
    )).with_response(json!({"fix":"Choose distinct configured members and request a fresh preview; no work started.","options":[
        {"key":"1","label":"Recommended: choose distinct room members and request a fresh preview","selected":true,"action":"edit"},
        {"key":"2","label":"Inspect configured members","selected":false,"call":{"name":"squad_roster","arguments":{}}},
        {"key":"3","label":"Stop; this submission started no work","selected":false,"action":"cancel"}
    ]}))
}

fn report_save_error(
    code: ErrorCode,
    contest: ContestId,
    scope: &ExportScope,
    usage: &squad_core::state::ContestUsage,
) -> BackendError {
    let scope = serde_json::to_value(scope).expect("export scope serializes");
    let scope = scope.as_str().expect("export scope is a unit enum");
    let command =
        format!("squad export {scope} {contest} --output squad-mcp-reports/{contest}-recovered.md");
    BackendError::new(code,
        "The review ran, but its report was not saved.\n1. Recommended: recover or export the retained run using this server's same session settings.\n2. Repair the destination folder, then retry only the save with squad export; no model calls are needed.\n3. Finish; keep the retained run and its recorded charges."
    ).with_response(json!({"runId":contest,"cost":usage,
        "fix":"Recover or export the retained run before any new generation. Keep the same data-directory/session settings. Recorded charges remain recorded; missing final receipts remain unknown.",
        "options":[
            {"key":"1","label":"Recommended: recover or export the retained run","selected":true,"action":"recover","command":command},
            {"key":"2","label":"Repair the folder and retry only the save","selected":false,"action":"retry_save_only","command":command},
            {"key":"3","label":"Finish; keep retained work and recorded charges","selected":false,"action":"finish"}
        ]}))
}

pub(super) struct ReviewRun {
    tool: &'static str,
    args: ModeArgs,
    cwd: std::path::PathBuf,
    uses_free: bool,
}

fn review_disconnected(backend: &Backend, ctx: &RequestContext<RoleServer>) -> bool {
    ctx.ct.is_cancelled()
        || backend.stopping.is_cancelled()
        || (!ctx
            .meta
            .client_capabilities()
            .is_some_and(|c| c.supports_tasks())
            && (ctx.peer.is_transport_closed()
                || ctx
                    .extensions
                    .get::<axum::http::request::Parts>()
                    .and_then(|parts| parts.extensions.get::<crate::mcp::http::RequestLifetime>())
                    .is_some_and(|lifetime| lifetime.0.is_cancelled())))
}

impl Backend {
    pub async fn mode(
        &self,
        tool: &'static str,
        mut args: ModeArgs,
        ctx: RequestContext<RoleServer>,
    ) -> Result<Value, BackendError> {
        let cwd = std::env::current_dir()
            .and_then(|p| p.canonicalize())
            .map_err(|_| {
                BackendError::new(ErrorCode::UNAVAILABLE, "Working directory is unavailable.")
            })?;
        report_path_text(&cwd)?;
        let config = self.config.as_ref().map_err(|_| {
            BackendError::new(ErrorCode::CONFIG_INVALID, "Configuration unavailable.")
        })?;
        scrub_focus(&mut args, &config.openrouter_api_key);
        let text = material_with_policy(&args, &cwd, &self.allow_paths, Some(&config.data_dir))?;
        // Match provider diagnostics: remove the configured credential and bearer header.
        let text = config
            .openrouter_api_key
            .redact(&text)
            .replace("Bearer [REDACTED]", "[REDACTED]");
        let ceiling = caller_ceiling(args.max_usd)?.or(Some(0));
        let max_rounds = if tool == "squad_grill" { 10 } else { 5 };
        if args.rounds.is_some_and(|r| !(1..=max_rounds).contains(&r))
            || (args.rounds.is_some() && !matches!(tool, "squad_negative_nancy" | "squad_grill"))
        {
            return Err(BackendError::new(
                ErrorCode::INVALID_COMMAND,
                "Nancy accepts 1 to 5 rounds; Grill accepts 1 to 10 (default 3); other modes determine their own steps.",
            ));
        }
        // Startup model pings are provider calls too. Mode discovery/admission must not spend before preview.
        let slot = self.room_without_ping().await?;
        let RoomSlot::Open(room) = &*slot else {
            unreachable!("opened room")
        };
        let room_handle = room.clone();
        drop(slot);
        let room = room_handle.as_ref();
        let state = read_snapshot(room).await?;
        let mut members: Vec<MemberNick> = match &args.members {
            Some(names) => names
                .iter()
                .map(|n| {
                    n.parse().map_err(|_| {
                        BackendError::new(ErrorCode::UNKNOWN_RECIPIENT, "Invalid member nickname.")
                    })
                })
                .collect::<Result<_, _>>()?,
            None => RoomHandle::parse_context(&state).roster.clone(),
        };
        let is_free = |nick: &MemberNick| {
            state
                .room
                .models
                .iter()
                .any(|m| m.nick == Actor::Member(nick.clone()) && m.free())
        };
        if args.max_usd.is_none() {
            if args.members.is_some() && members.iter().any(|n| !is_free(n)) {
                return Err(BackendError::new(
                    ErrorCode::DAILY_MAX_REACHED,
                    format!(
                        "max_usd is absent (0 USD authorized); {} selected members have paid, unknown or unavailable pricing.",
                        members.iter().filter(|n| !is_free(n)).count()
                    ),
                ));
            }
            members.retain(is_free);
        }
        let min = if tool == "squad_grill" { 2 } else { 3 };
        let roster = RoomHandle::parse_context(&state).roster;
        let eligible: BTreeSet<_> = members
            .iter()
            .filter(|nick| roster.contains(nick))
            .collect();
        if eligible.len() < min || eligible.len() != members.len() {
            return Err(eligibility_error(min, eligible.len()));
        }
        // Judge-using modes must authorize the judge as well. Peers may fall back to the judge.
        if args.max_usd.is_none()
            && matches!(
                tool,
                "squad_tournament" | "squad_blow_it_up" | "squad_forge"
            )
            && !state
                .room
                .models
                .iter()
                .any(|m| m.nick == Actor::Judge && m.free())
        {
            return Err(BackendError::new(
                ErrorCode::DAILY_MAX_REACHED,
                "max_usd is absent (0 USD authorized), but this mode's judge/fallback judge is paid or has unknown pricing.",
            ));
        }
        let all_verified_free = members.iter().all(is_free)
            && (!matches!(
                tool,
                "squad_tournament" | "squad_blow_it_up" | "squad_forge"
            ) || state
                .room
                .models
                .iter()
                .any(|m| m.nick == Actor::Judge && m.free()));
        let uses_free = members.iter().any(is_free)
            || (matches!(
                tool,
                "squad_tournament" | "squad_blow_it_up" | "squad_forge"
            ) && state
                .room
                .models
                .iter()
                .any(|m| m.nick == Actor::Judge && m.free()));
        if uses_free
            && let Some(reset) = room
                .free_quota_reset(None)
                .await
                .map_err(|e| BackendError::new(e.code, "Could not read free quota reset."))?
        {
            let mut answer = quota_response(reset);
            answer["fix"] = json!(
                "Wait until reset_at, then retry this review. No calls started; MCP does not authorize paid continuation."
            );
            return Ok(answer);
        }
        let ctx_parse = RoomHandle::parse_context(&state);
        // Literal material is prefixed so Nancy never interprets subject text as a path.
        let target = format!("Review material:\n{text}");
        let id = EventId::new();
        let raw = if tool == "squad_grill" {
            target.clone()
        } else {
            let mode = tool.strip_prefix("squad_").unwrap_or(tool);
            let selection = members
                .iter()
                .map(|n| format!("@{n}"))
                .collect::<Vec<_>>()
                .join(" ");
            let rounds = if tool == "squad_negative_nancy" {
                format!("--rounds {} ", args.rounds.unwrap_or(3))
            } else {
                String::new()
            };
            let peers = if tool == "squad_tournament" {
                " @peers"
            } else {
                ""
            };
            format!("{selection} ${mode} {rounds}Review material supplied separately{peers}")
        };
        let input = UserMessageInput {
            message_id: MessageId::from_event(id),
            text: Text::new(&raw).map_err(|_| {
                BackendError::new(
                    ErrorCode::MESSAGE_TOO_LARGE,
                    "Material exceeds the room input limit.",
                )
            })?,
            quote: None,
            reply_to: None,
            tournament_entry_tokens: None,
        };
        let request = if tool == "squad_grill" {
            Request::GrillPlanPreview {
                input,
                plan: target,
                participants: members,
                rounds: args.rounds.unwrap_or(3),
                focus: args.focus.clone().unwrap_or_default(),
            }
        } else {
            let parsed = parse(&raw, &SubmissionMeta::default(), &ctx_parse)
                .map_err(|e| BackendError::new(e.code, e.message))?;
            Request::ContestPreview {
                input,
                parsed,
                material: target,
                focus: args.focus.clone(),
            }
        };
        if review_disconnected(self, &ctx) {
            return Err(BackendError::new(
                ErrorCode::NOT_READY,
                "Cancelled before admission; 0 calls started.",
            ));
        }
        args.subject = None;
        args.path = None;
        let review = ReviewRun {
            tool,
            args,
            cwd,
            uses_free,
        };
        if !all_verified_free || review.args.max_usd.is_some() {
            return self
                .preview_contest(room, id, request, ceiling, Some(review))
                .await;
        }
        // Verified-free direct reviews retain their blocking call. Core binds
        // that call to a zero ceiling before any native work can start.
        let quote = room
            .quote_contest(request, Some(0))
            .await
            .map_err(|error| BackendError::new(error.code, error.message))?;
        if review_disconnected(self, &ctx) {
            return Err(BackendError::new(
                ErrorCode::NOT_READY,
                "Cancelled before admission; 0 calls started.",
            ));
        }
        mode_submission(room.confirm_contest_quote(quote.receipt_id).await)?;
        self.finish_confirmed_review(room_handle, id, 0, review, ctx)
            .await
    }

    pub(super) async fn finish_confirmed_review(
        &self,
        room_handle: Arc<RoomHandle>,
        id: EventId,
        maximum_micros: u64,
        review: ReviewRun,
        ctx: RequestContext<RoleServer>,
    ) -> Result<Value, BackendError> {
        let ReviewRun {
            tool,
            args,
            cwd,
            uses_free,
        } = review;
        let room = room_handle.as_ref();
        let snapshot = read_snapshot(room).await?;
        let contest = snapshot
            .events
            .iter()
            .filter(|event| event.base.correlation_id == id)
            .find_map(|event| match &event.content {
                EnvelopePayload::ContestPreflight(plan) => Some(plan.contest_id),
                EnvelopePayload::TournamentPreflight(plan) => Some(plan.base.contest_id),
                _ => None,
            })
            .ok_or_else(|| {
                BackendError::new(
                    ErrorCode::NOT_READY,
                    "The confirmed review could not be located.",
                )
            })?;
        let mut cleanup = Cleanup {
            room: room_handle.clone(),
            contest,
            armed: true,
            workers: self.mode_workers.clone(),
        };
        let disconnected = || review_disconnected(self, &ctx);
        let bound = maximum_micros as f64 / 1_000_000.0;
        #[cfg(feature = "review-state")]
        if std::env::var_os("SQUAD_REVIEW_MCP_ADMISSION_ERROR").is_some() {
            return Err(BackendError::new(
                ErrorCode::UNAVAILABLE,
                "Could not read tournament history.",
            ));
        }
        let mut count = 0;
        let mut cursor = 0;
        let mut last_round = String::new();
        let final_state = loop {
            if disconnected() {
                mode_submission(
                    room.submit(Request::ContestStop {
                        request_id: EventId::new(),
                        contest_id: contest,
                    })
                    .await,
                )?;
                return Err(BackendError::new(
                    ErrorCode::NOT_READY,
                    "Cancelled; unstarted reservations released. Already started provider calls may remain billable.",
                ));
            }
            let snapshot = read_snapshot(room).await?;
            for event in snapshot
                .events
                .iter()
                .filter(|e| e.commit.seq.get() > cursor)
            {
                let value = serde_json::to_value(&event.content).unwrap_or_default();
                // Durable events are replayed by cursor: rapid fixture rounds are not missed.
                let text = value.to_string();
                if text.contains(&contest.to_string()) {
                    match &event.content {
                        EnvelopePayload::WorkState(w)
                            if w.contest_id == Some(contest)
                                && w.status == WorkStatus::Completed =>
                        {
                            progress(
                                &ctx,
                                &mut count,
                                format!(
                                    "Member answered: {}",
                                    match &w.target {
                                        Target::Member(n) => n.to_string(),
                                        Target::Judge => "judge".to_owned(),
                                    }
                                ),
                            )
                            .await
                        }
                        EnvelopePayload::SystemNotice(n) if n.contest_id == Some(contest) => {
                            progress(&ctx, &mut count, n.text.to_string()).await
                        }
                        _ => {
                            if let Some(s) = contest_state(&event.content, contest) {
                                let step =
                                    progress_stage(tool, &s, u32::from(args.rounds.unwrap_or(3)));
                                if step != last_round {
                                    if !last_round.is_empty() {
                                        progress(
                                            &ctx,
                                            &mut count,
                                            format!("Stage finished: {last_round}"),
                                        )
                                        .await;
                                    }
                                    if !matches!(
                                        s["state"].as_str(),
                                        Some("COMPLETE" | "FAILED" | "STOPPED")
                                    ) {
                                        progress(&ctx,&mut count,format!("Stage started: {step}. Cancel with notifications/cancelled or tasks/cancel.")).await;
                                    }
                                    last_round = step;
                                }
                            }
                        }
                    }
                }
            }
            cursor = snapshot
                .events
                .last()
                .map(|e| e.commit.seq.get())
                .unwrap_or(cursor);
            let terminal = snapshot
                .events
                .iter()
                .rev()
                .find_map(|e| contest_state(&e.content, contest))
                .is_some_and(|s| {
                    matches!(s["state"].as_str(), Some("COMPLETE" | "STOPPED" | "FAILED"))
                });
            if terminal {
                break snapshot;
            }
            if uses_free
                && let Some(reset) = room
                    .free_quota_reset(Some(run_id(&contest.to_string())?))
                    .await
                    .map_err(|e| BackendError::new(e.code, "Could not read free quota reset."))?
            {
                // Stop only this review's unstarted work before returning a terminal tool error.
                mode_submission(
                    room.submit(Request::ContestStop {
                        request_id: EventId::new(),
                        contest_id: contest,
                    })
                    .await,
                )?;
                cleanup.armed = false;
                let mut answer = quota_response(reset);
                answer["runId"] = json!(contest);
                answer["fix"] = json!(
                    "Completed work is saved; unstarted work was cancelled. Wait until reset_at, then submit a fresh review with fresh spending authorization. MCP does not approve paid continuation."
                );
                return Ok(answer);
            }
            tokio::select! { biased; ()=ctx.ct.cancelled()=>{}, ()=tokio::time::sleep(std::time::Duration::from_millis(50))=>{} }
        };
        cleanup.armed = false;
        progress(&ctx, &mut count, "Review finished; saving report.".into()).await;
        let scope = match tool {
            "squad_negative_nancy" => ExportScope::NegativeNancy,
            "squad_blow_it_up" => ExportScope::BlowItUp,
            "squad_tournament" => ExportScope::Tournament,
            "squad_forge" => ExportScope::Forge,
            _ => ExportScope::Grill,
        };
        let activity = room
            .contest_activity(contest)
            .await
            .map_err(|e| BackendError::new(e.code, "Could not read recorded review usage."))?;
        let markdown = room
            .mcp_export_bounded(scope.clone(), Some(contest), MAX_HISTORY_BYTES)
            .await
            .map_err(|e| report_save_error(e.code, contest, &scope, &activity.usage))?;
        let mut output = mode_result(&final_state.events, contest, tool)?;
        // The core's expanded local report may name its private cache. The MCP
        // report is a public chaining input, so remove that locator before disk I/O.
        let markdown = output["report"]["finished"]["savedResultPath"]
            .as_str()
            .filter(|path| !path.is_empty())
            .map_or_else(
                || markdown.clone(),
                |path| markdown.replace(path, "session report (private locator omitted)"),
            );
        let markdown = if output["status"] != "COMPLETE" {
            format!(
                "# {}\n\n{}",
                output["summary"].as_str().unwrap_or("Contest partial"),
                markdown.replace("WHAT SURVIVED", "PROVISIONAL FINDINGS")
            )
        } else {
            markdown
        };
        output["cost"] = json!(activity.usage);
        output["max_usd"] = json!(args.max_usd.unwrap_or(0.));
        output["worst_case_usd"] = json!(bound);
        output["options"] = json!([
            {"label":if tool=="squad_grill" {"Cross-examine this result again"} else {"Review this result again"},"selected":true,"description":"Costs up to a newly chosen ceiling; needs max_usd for paid models. Without max_usd, uses verified free models only.","call":{"name":if tool=="squad_grill" {"squad_grill"} else {"squad_negative_nancy"},"arguments":{"path":"REPORT_PATH"}}},
            {"label":"Inspect roster","call":{"name":"squad_roster","arguments":{}}},
            {"label":"Finish","action":"Return result to caller"}
        ]);
        let dir = cwd.join("squad-mcp-reports");
        std::fs::create_dir_all(&dir).map_err(|_| {
            report_save_error(ErrorCode::UNAVAILABLE, contest, &scope, &activity.usage)
        })?;
        let dir = dir.canonicalize().map_err(|_| {
            report_save_error(ErrorCode::UNAVAILABLE, contest, &scope, &activity.usage)
        })?;
        if !dir.starts_with(&cwd) {
            return Err(report_save_error(
                ErrorCode::INVALID_REFERENCE,
                contest,
                &scope,
                &activity.usage,
            ));
        }
        let path = dir.join(format!("{contest}.md"));
        let path_text = report_path_text(path.strip_prefix(&cwd).unwrap_or(&path))
            .map_err(|error| report_save_error(error.code, contest, &scope, &activity.usage))?;
        let key = &self
            .config
            .as_ref()
            .map_err(|_| {
                BackendError::new(ErrorCode::CONFIG_INVALID, "Configuration unavailable.")
            })?
            .openrouter_api_key;
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|_| {
                report_save_error(ErrorCode::UNAVAILABLE, contest, &scope, &activity.usage)
            })?;
        file.write_all(key.redact(&markdown).as_bytes())
            .map_err(|_| {
                report_save_error(ErrorCode::UNAVAILABLE, contest, &scope, &activity.usage)
            })?;
        output["report_path"] = json!(path_text);
        public_evidence(&mut output, &mut BTreeMap::new());
        output["options"][0]["call"]["arguments"]["path"] = json!(path_text);
        if let Some(members) = &args.members {
            output["options"][0]["call"]["arguments"]["members"] = json!(members);
        }
        if matches!(tool, "squad_negative_nancy" | "squad_grill")
            && let Some(rounds) = args.rounds
        {
            output["options"][0]["call"]["arguments"]["rounds"] = json!(rounds);
        }
        if let Some(focus) = &args.focus {
            output["options"][0]["call"]["arguments"]["focus"] = json!(focus);
        }

        let clean = key.redact(&output.to_string());
        serde_json::from_str(&clean).map_err(|_| {
            BackendError::new(ErrorCode::INTERNAL_ERROR, "Cannot encode redacted result.")
        })
    }
}

/// Preserve evidence links with report-local labels, without exposing core event
/// IDs, tie-break seeds or private cache locators. The saved file is the locator.
fn public_evidence(value: &mut Value, labels: &mut BTreeMap<String, String>) {
    fn label(value: &mut Value, labels: &mut BTreeMap<String, String>) {
        if let Some(id) = value.as_str() {
            let next = format!("source-{}", labels.len() + 1);
            *value = json!(labels.entry(id.to_owned()).or_insert(next));
        }
    }
    match value {
        Value::Object(object) => {
            for key in ["savedResultPath", "questionEventId", "tieKey"] {
                object.remove(key);
            }
            for (key, child) in object {
                match key.as_str() {
                    "vectorId" => label(child, labels),
                    "sourceVectorIds" => {
                        if let Some(ids) = child.as_array_mut() {
                            for id in ids {
                                label(id, labels);
                            }
                        }
                    }
                    _ => public_evidence(child, labels),
                }
            }
        }
        Value::Array(array) => array.iter_mut().for_each(|v| public_evidence(v, labels)),
        _ => {}
    }
}

fn contest_state(payload: &EnvelopePayload, id: ContestId) -> Option<Value> {
    let value = match payload {
        EnvelopePayload::NegativeNancyState(s) => json!(s),
        EnvelopePayload::BlowItUpState(s) => json!(s),
        EnvelopePayload::TournamentState(s) => json!(s),
        EnvelopePayload::ForgeState(s) => json!(s),
        EnvelopePayload::GrillState(s) => json!(s),
        EnvelopePayload::ContestState(s) => {
            let v = json!(s);
            v.as_object()?
                .values()
                .find(|v| v.is_object())
                .cloned()
                .unwrap_or(v)
        }
        _ => return None,
    };
    (value["contestId"] == id.to_string()).then_some(value)
}

// Root and finding objects are built locally; the only nested mutable option
// paths are in the fixed nonempty options literal above. Saved report fields are
// read through Value indexing, which returns null for absent/wrong shapes.
fn mode_result(
    events: &[CommittedEnvelope],
    id: ContestId,
    tool: &str,
) -> Result<Value, BackendError> {
    let mut out = json!({"status":"partial","findings":[],"placements":[],"revised_plan":null,"champion_answer":null,"warnings":[]});
    let runs = project_runs(events);
    let accepted_rounds = runs
        .get(&id)
        .map(|r| {
            r.rankings
                .iter()
                .map(|r| (r.round, r.replay))
                .collect::<BTreeSet<_>>()
        })
        .unwrap_or_default();
    let mut provenance: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for event in events {
        if let EnvelopePayload::ContestArtifact(a) = &event.content
            && a.contest_id == id
        {
            let body = a.body.as_ref().unwrap_or(&a.data);
            for p in body["provenance"].as_array().into_iter().flatten() {
                if let (Some(vector), Some(member)) =
                    (p["vectorId"].as_str(), p["attacker"].as_str())
                {
                    provenance
                        .entry(vector.into())
                        .or_default()
                        .insert(member.into());
                }
            }
        }
    }
    for event in events {
        match &event.content {
            EnvelopePayload::ContestArtifact(a) if a.contest_id == id => {
                let body = a.body.as_ref().unwrap_or(&a.data);
                match a.artifact_kind.as_str() {
                    "negative_nancy.report" => {
                        out["report"] = body.clone();
                        out["revised_plan"] = body["revision"]["plan"].clone();
                        out["warnings"] = json!(
                            body["forfeits"]
                                .as_array()
                                .into_iter()
                                .flatten()
                                .chain(body["labelledReplies"].as_array().into_iter().flatten())
                                .cloned()
                                .collect::<Vec<_>>()
                        );
                        out["findings"]=json!(body["reasons"].as_array().into_iter().flatten().enumerate().map(|(i,r)|json!({"rank":i+1,"raised_by":r["occurrences"],"status":r["status"],"reason":r})).collect::<Vec<_>>());
                    }
                    "blow_it_up.report" => {
                        out["report"] = body.clone();
                        out["findings"]=json!(body["findings"].as_array().into_iter().flatten().enumerate().map(|(i,f)|json!({"rank":i+1,"status":"survived","finding":f,"raised_by":f["finding"]["sourceVectorIds"].as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(|id|provenance.get(id)).flatten().collect::<BTreeSet<_>>()})).collect::<Vec<_>>());
                        out["warnings"] = json!(
                            body["skipped"]
                                .as_array()
                                .into_iter()
                                .flatten()
                                .map(|s| format!(
                                    "{} forfeited {}",
                                    s["member"].as_str().unwrap_or("A member"),
                                    s["step"].as_str().unwrap_or("a step")
                                ))
                                .collect::<Vec<_>>()
                        );
                    }
                    "forge.report" => {
                        out["report"] = body.clone();
                        out["champion_answer"] = body["body"].clone();
                        let skipped = body.get("skipped").and_then(Value::as_array).ok_or_else(||
                            BackendError::new(ErrorCode::INVALID_REFERENCE, "Could not export report. Saved Forge report has invalid skipped entries."))?;
                        out["warnings"] = json!(skipped);
                    }
                    _ => {}
                }
            }
            EnvelopePayload::TournamentChampion(c) if c.contest_id == id => {
                out["champion"] = json!(c.champion);
                out["placements"] = json!(c.placements);
            }
            EnvelopePayload::TournamentEntry(e)
                if e.contest_id == id && accepted_rounds.contains(&(e.round, e.replay)) =>
            {
                if let DebateTurnOutcome::Completed { content, .. } = &e.outcome {
                    out["entries"]
                        .as_array_mut()
                        .map(|a| a.push(json!({"member":e.entrant,"answer":content})))
                        .unwrap_or_else(|| {
                            out["entries"] = json!([{"member":e.entrant,"answer":content}]);
                        });
                }
            }
            EnvelopePayload::GrillPlan(p) if p.contest_id == id => {
                out["revised_plan"] = json!(p.text)
            }
            EnvelopePayload::GrillComplete(c) if c.contest_id == id => {
                out["cross_examination"] = json!(c.appendix)
            }
            EnvelopePayload::WorkState(w)
                if w.contest_id == Some(id)
                    && matches!(w.status, WorkStatus::Failed | WorkStatus::Cancelled) =>
            {
                out["warnings"]
                    .as_array_mut()
                    .ok_or_else(|| {
                        BackendError::new(
                            ErrorCode::INVALID_REFERENCE,
                            "Could not export report. Saved contest warnings must be an array.",
                        )
                    })?
                    .push(json!(format!(
                        "{} did not finish: {}",
                        match &w.target {
                            Target::Member(n) => n.as_str(),
                            Target::Judge => "judge",
                        },
                        w.error
                            .as_ref()
                            .map(|e| e.text.as_str())
                            .unwrap_or("cancelled")
                    )));
            }
            _ => {}
        }
    }
    if tool == "squad_tournament" {
        out["champion_answer"] = out["entries"]
            .as_array()
            .and_then(|entries| {
                entries
                    .iter()
                    .rev()
                    .find(|e| e["member"] == out["champion"])
            })
            .map(|e| e["answer"].clone())
            .unwrap_or(Value::Null);
    }
    if let Some(s) = events
        .iter()
        .rev()
        .find_map(|e| contest_state(&e.content, id))
    {
        out["status"] = s["state"].clone();
        out["terminal_reason"] = s["terminalReason"].clone();
    }
    if out["status"] == "COMPLETE"
        && (out["warnings"].as_array().is_some_and(|w| !w.is_empty())
            || out["report"]["unruled"] == true)
    {
        out["status"] = json!("PARTIAL");
    }
    if out["status"] != "COMPLETE" {
        let label = if out["status"] == "FAILED" {
            "failed"
        } else {
            "partial"
        };
        if let Some(findings) = out["findings"].as_array_mut() {
            for finding in findings {
                finding["status"] = json!(label);
            }
        }
        out["summary"] = json!(format!(
            "Contest {label}: {}",
            out["terminal_reason"]
                .as_str()
                .unwrap_or("No terminal reason was recorded.")
        ));
    } else {
        out["summary"] = json!(
            out["report"]["summary"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(match tool {
                    "squad_blow_it_up" => "Attack and challenge complete. Review the ranked surviving findings and saved report.",
                    "squad_tournament" => "Peer tournament complete. Review the champion plan, placements and saved report.",
                    "squad_grill" => "Cross-examination complete. Review the revised plan, questions and saved report.",
                    "squad_forge" => "Drafting, critique and fusion complete. Review the champion plan and saved report.",
                    _ => "Contest complete. Review the findings and saved report before using the plan."
                })
        );
    }
    Ok(out)
}

/// Also runs on read/export failure or an abruptly dropped future.
struct Cleanup {
    room: Arc<RoomHandle>,
    contest: ContestId,
    armed: bool,
    workers: tokio_util::task::TaskTracker,
}
impl Drop for Cleanup {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        let room = self.room.clone();
        let contest = self.contest;
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            // Without a runtime the durable work is left for startup recovery.
            return;
        };
        runtime.spawn(self.workers.track_future(async move {
            let request = Request::ContestStop {
                request_id: EventId::new(),
                contest_id: contest,
            };
            let _ = room.submit(request).await;
        }));
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    #[test]
    fn report_paths_reject_non_unicode_before_json_serialization() {
        use std::os::unix::ffi::OsStringExt;
        let path =
            std::path::PathBuf::from(std::ffi::OsString::from_vec(b"report-\xff.md".to_vec()));
        let error = super::report_path_text(&path).unwrap_err();
        assert_eq!(error.code, squad_protocol::ErrorCode::INVALID_REFERENCE);
        assert!(error.message.contains("report path is not valid UTF-8"));
        assert_eq!(
            super::report_path_text(std::path::Path::new("résumé.md")).unwrap(),
            "résumé.md"
        );
    }

    #[test]
    fn help_review_file_limit_tracks_the_file_policy() {
        let cause = format!("Expected a regular UTF-8 file of at most {MAX_FILE} bytes.");
        let repair = squad_tui::help::mcp::repair(&cause).expect("file limit needs specific help");
        assert!(repair.contains(&MAX_FILE.to_string()));
    }
    use super::*;
    #[test]
    fn focus_is_scrubbed_before_building_review_requests() {
        let root = tempfile::tempdir().unwrap();
        let key = format!("sk-or-v1-{}", "b".repeat(64));
        let config = SquadConfig::load_with_env(
            &config::LoadOptions {
                env_file: None,
                data_dir: None,
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().join("data"),
            },
            &BTreeMap::from([("OPENROUTER_API_KEY".into(), key.clone())]),
        )
        .unwrap();
        let mut input = args(json!({"subject":"plan", "focus":format!("Audit Bearer {key}")}));
        scrub_focus(&mut input, &config.openrouter_api_key);
        assert_eq!(input.focus.as_deref(), Some("Audit [REDACTED]"));
    }

    fn args(value: Value) -> ModeArgs {
        serde_json::from_value(value).unwrap()
    }
    #[test]
    fn corrupted_forge_report_replay_returns_a_useful_error() {
        let contest = ContestId::new();
        for skipped in [Value::Null, json!("wrong type"), json!({}), json!(1)] {
            let request = EventId::new();
            let event = CommittedEnvelope {
                base: EnvelopeBase {
                    version: 1,
                    id: EventId::new(),
                    room_id: MainRoom::Main,
                    correlation_id: request,
                    causation_id: Some(request),
                    sender: Actor::System,
                    recipients: vec![Recipient::Me],
                    created_at: std::time::SystemTime::now().into(),
                },
                commit: CommitFields {
                    seq: Cursor::new(1).unwrap(),
                    accepted_at: std::time::SystemTime::now().into(),
                    commit_index: 0,
                    commit_size: 1,
                },
                content: EnvelopePayload::ContestArtifact(ContestArtifact {
                    kind: Some(ContestKind::Forge),
                    round: None,
                    actor: None,
                    audience: None,
                    body: None,
                    contest_id: contest,
                    step_id: StepId::new(),
                    artifact_kind: "forge.report".parse().unwrap(),
                    work_id: None,
                    source_refs: vec![],
                    data: json!({"skipped":skipped}),
                }),
            };
            let error = mode_result(&[event], contest, "squad_forge").unwrap_err();
            assert_eq!(error.code, ErrorCode::INVALID_REFERENCE);
            assert!(error.message.contains("Saved Forge report"));
        }
        assert!(
            progress_stage(
                "squad_negative_nancy",
                &json!({"round":u64::MAX,"state":"ATTACKING"}),
                u32::MAX
            )
            .contains("after revision")
        );
    }

    #[test]
    fn progress_numbers_stay_within_requested_attack_rounds() {
        for (round, phase, expected) in [
            (1, "ATTACKING", "Attack 1 of 2"),
            (2, "ATTACKING", "Attack 2 of 2"),
            (3, "REVISING", "Revision"),
            (4, "ATTACKING", "Attack 1 of 2 (after revision)"),
            (5, "ATTACKING", "Attack 2 of 2 (after revision)"),
        ] {
            assert_eq!(
                progress_stage(
                    "squad_negative_nancy",
                    &json!({"round":round,"state":phase}),
                    2
                ),
                expected
            );
        }
        assert_eq!(
            progress_stage("squad_blow_it_up", &json!({"round":0,"state":"RULING"}), 2),
            "Ruling"
        );
    }

    #[test]
    fn recovery_calls_separate_conflicting_material_and_reduce_context_rounds() {
        let choices = options(
            "squad_negative_nancy",
            &args(json!({"subject":"Plan","path":"plan.md","max_usd":2})),
            Some(ErrorCode::INVALID_COMMAND),
        );
        let first: ModeArgs =
            serde_json::from_value(choices[0]["call"]["arguments"].clone()).unwrap();
        let second: ModeArgs =
            serde_json::from_value(choices[1]["call"]["arguments"].clone()).unwrap();
        assert!(first.subject.is_some() && first.path.is_none());
        assert!(second.subject.is_none() && second.path.is_some());
        assert!(first.max_usd.is_none() && second.max_usd.is_none());
        let choices = options(
            "squad_negative_nancy",
            &args(json!({"subject":"Plan","max_usd":2})),
            Some(ErrorCode::CONTEXT_TOO_LARGE),
        );
        assert_eq!(choices[0]["call"]["arguments"]["rounds"], 1);
        assert!(choices[0]["call"]["arguments"].get("max_usd").is_none());
        let choices = options(
            "squad_negative_nancy",
            &args(json!({"subject":"Plan","rounds":6})),
            Some(ErrorCode::INVALID_COMMAND),
        );
        assert_eq!(choices[0]["call"]["arguments"]["rounds"], 1);
    }

    #[cfg(unix)]
    #[test]
    fn material_open_refuses_directory_symlink_swapped_after_validation() {
        use std::{fs, io::Read, os::unix::fs::symlink};
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let directory = root.path().join("documents");
        fs::create_dir(&directory).unwrap();
        fs::write(directory.join("plan.md"), "Approved plan").unwrap();
        fs::write(outside.path().join("plan.md"), "Private outside material").unwrap();
        // Freeze exactly the canonical path policy validation would approve.
        let checked = directory.join("plan.md").canonicalize().unwrap();
        let mut text = String::new();
        open_material_file(&checked)
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        assert_eq!(text, "Approved plan");
        fs::rename(&directory, root.path().join("original")).unwrap();
        symlink(outside.path(), &directory).unwrap();
        assert!(open_material_file(&checked).is_err());
        // The leaf remains an ordinary file: leaf-only O_NOFOLLOW would read it.
        assert_eq!(
            fs::read_to_string(&checked).unwrap(),
            "Private outside material"
        );
    }

    #[test]
    fn file_policy_refuses_sensitive_names_binary_oversize_and_nonregular_files() {
        let root = tempfile::tempdir().unwrap();
        for name in [
            ".ssh/id_ed25519",
            ".aws/credentials",
            ".gnupg/keyring",
            ".config/app/config",
            ".git/config",
            ".hidden/plan.md",
            "id_rsa",
            "service.pem",
            "service.key",
            "service.p12",
            "service.pfx",
            "credentials",
            ".netrc",
            ".npmrc",
            ".pypirc",
            ".env",
            ".env.production",
            "production.env",
        ] {
            let file = root.path().join(name);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, "synthetic private material").unwrap();
            assert!(
                material(&args(json!({"path":name})), root.path(), &[]).is_err(),
                "{name}"
            );
        }
        for (name, bytes) in [
            ("nul.txt", vec![b'a', 0, b'b']),
            ("invalid.txt", vec![255]),
            ("oversize.txt", vec![b'a'; MAX_FILE as usize + 1]),
            ("empty.txt", vec![]),
        ] {
            std::fs::write(root.path().join(name), bytes).unwrap();
            assert!(
                material(&args(json!({"path":name})), root.path(), &[]).is_err(),
                "{name}"
            );
        }
        std::fs::create_dir(root.path().join("directory")).unwrap();
        assert!(material(&args(json!({"path":"directory"})), root.path(), &[]).is_err());
        std::fs::write(root.path().join("plan.md"), "Plan").unwrap();
        assert!(
            material(
                &args(json!({"path":"directory/../plan.md"})),
                root.path(),
                &[]
            )
            .is_err()
        );
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(
                root.path().join(".ssh/id_ed25519"),
                root.path().join("innocent.md"),
            )
            .unwrap();
            assert!(material(&args(json!({"path":"innocent.md"})), root.path(), &[]).is_err());
        }
    }

    #[test]
    fn implicit_filesystem_home_and_data_roots_require_explicit_project_root() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("plan.md"), "Plan").unwrap();
        let input = args(json!({"path":root.path().join("plan.md")}));
        let error = material(&input, Path::new("/"), &[]).unwrap_err();
        assert!(error.message.contains("--allow-path DIR"));
        assert_eq!(
            material(&input, Path::new("/"), &[root.path().into()]).unwrap(),
            "Plan"
        );
        let home = PathBuf::from(std::env::var_os("HOME").unwrap())
            .canonicalize()
            .unwrap();
        let home_project = tempfile::tempdir_in(&home).unwrap();
        std::fs::write(home_project.path().join("plan.md"), "Synthetic plan").unwrap();
        let home_input = args(json!({"path":home_project.path().join("plan.md")}));
        assert!(material(&home_input, &home, &[]).is_err());
        assert_eq!(
            material(&home_input, &home, &[home_project.path().into()]).unwrap(),
            "Synthetic plan"
        );
        // Data files stay forbidden even with an explicit allow root.
        for allow in [vec![], vec![root.path().to_path_buf()]] {
            assert!(material_with_policy(&input, root.path(), &allow, Some(root.path())).is_err());
        }
        let project = tempfile::tempdir().unwrap();
        let data = project.path().join("squad-data");
        std::fs::create_dir(&data).unwrap();
        std::fs::write(data.join("history.txt"), "private history").unwrap();
        assert!(
            material_with_policy(
                &args(json!({"path":"squad-data/history.txt"})),
                project.path(),
                &[],
                Some(&data)
            )
            .is_err()
        );
    }

    #[cfg(unix)]
    #[test]
    fn named_pipe_is_refused_without_waiting_for_a_writer() {
        let root = tempfile::tempdir_in(std::env::temp_dir().canonicalize().unwrap()).unwrap();
        assert!(
            std::process::Command::new("mkfifo")
                .arg(root.path().join("pipe"))
                .status()
                .unwrap()
                .success()
        );
        let cwd = root.path().to_path_buf();
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = send.send(material(&args(json!({"path":"pipe"})), &cwd, &[]));
        });
        assert!(
            receive
                .recv_timeout(std::time::Duration::from_secs(2))
                .expect("non-regular files must not block material validation")
                .is_err()
        );
    }

    #[test]
    fn paths_confine_symlinks_traversal_allow_roots_and_reject_environment() {
        // Production passes a canonical cwd; Darwin's temp directory can be
        // reached through /var even though canonical paths begin /private/var.
        let root = tempfile::tempdir_in(std::env::temp_dir().canonicalize().unwrap()).unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("plan.md"), "Plan").unwrap();
        std::fs::write(root.path().join(".env"), "not review material").unwrap();
        std::fs::write(outside.path().join("other.md"), "Outside plan").unwrap();
        let allowed = args(json!({"path":"plan.md"}));
        assert_eq!(material(&allowed, root.path(), &[]).unwrap(), "Plan");
        assert!(material(&args(json!({"path":".env"})), root.path(), &[]).is_err());
        assert!(
            material(
                &args(json!({"path":outside.path().join("other.md")})),
                root.path(),
                &[]
            )
            .is_err()
        );
        assert_eq!(
            material(
                &args(json!({"path":outside.path().join("other.md")})),
                root.path(),
                &[outside.path().into()]
            )
            .unwrap(),
            "Outside plan"
        );
        assert!(material(&args(json!({"path":"../missing.md"})), root.path(), &[]).is_err());
        assert!(
            material(
                &args(json!({"subject":"Plan","path":"plan.md"})),
                root.path(),
                &[]
            )
            .is_err()
        );
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(
                outside.path().join("other.md"),
                root.path().join("link.md"),
            )
            .unwrap();
            assert!(material(&args(json!({"path":"link.md"})), root.path(), &[]).is_err());
            let alias = root.path().join("allowed-alias");
            std::os::unix::fs::symlink(outside.path(), &alias).unwrap();
            let aliased = args(json!({"path":alias.join("other.md")}));
            assert!(material(&aliased, root.path(), &[]).is_err());
            assert_eq!(
                material(&aliased, root.path(), std::slice::from_ref(&alias)).unwrap(),
                "Outside plan"
            );
            let credential_alias = root.path().join(".config");
            std::os::unix::fs::symlink(outside.path(), &credential_alias).unwrap();
            assert!(
                material(
                    &args(json!({"path":credential_alias.join("other.md")})),
                    root.path(),
                    &[credential_alias]
                )
                .is_err()
            );
        }
    }
}
