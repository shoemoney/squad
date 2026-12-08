//! MCP operations over the same room, receipts, and budget ledger as the CLI.
pub mod modes;
pub const ALIAS_PIN_REQUIRED: &str = "MCP aliases require explicit catalog model IDs";
use super::types::{AskArgs, ConfirmArgs, RunArgs, StartArgs};
use crate::{adapter::State, room_api::RoomApi};
use serde_json::{Value, json};
use squad_core::{room::RoomHandle, state::ContestActivity};
use squad_protocol::{parser::SubmissionMeta, *};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
use tokio::sync::{Mutex, MutexGuard};
use uuid::Uuid;

pub struct Backend {
    pub(super) mode_workers: tokio_util::task::TaskTracker,
    stopping: tokio_util::sync::CancellationToken,
    config: Result<SquadConfig, String>,
    allow_paths: Vec<std::path::PathBuf>,
    startup_pings: std::sync::atomic::AtomicBool,
    allow_self_confirm: bool,
    room: Mutex<RoomSlot>,
}

enum RoomSlot {
    Unopened,
    Open(Arc<RoomHandle>),
    Closed,
}

#[derive(Debug)]
pub struct BackendError {
    pub recovery: Option<RecoveryDecision>,
    pub code: ErrorCode,
    pub message: String,
}

impl BackendError {
    fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        let message = message.into();
        Self {
            recovery: squad_core::router::error(code, message.clone()).recovery,
            code,
            message,
        }
    }

    fn conflict() -> Self {
        Self::new(
            ErrorCode::IDEMPOTENCY_CONFLICT,
            "This request_id already belongs to a different submission.",
        )
    }

    fn not_found() -> Self {
        Self::new(ErrorCode::CONTEST_NOT_FOUND, "Run not found.")
    }

    fn expired() -> Self {
        Self::new(
            ErrorCode::CONTEST_PLAN_EXPIRED,
            "The cost estimate has expired.",
        )
    }

    fn rejected(error: &ErrorPayload) -> Self {
        Self {
            code: error.code,
            message: error.text.to_string(),
            recovery: error
                .recovery
                .clone()
                .or_else(|| squad_core::router::error(error.code, error.text.to_string()).recovery),
        }
    }
}

impl Backend {
    pub fn new(config: Result<SquadConfig, String>, allow_self_confirm: bool) -> Self {
        Self {
            mode_workers: tokio_util::task::TaskTracker::new(),
            stopping: tokio_util::sync::CancellationToken::new(),
            config,
            allow_paths: Vec::new(),
            startup_pings: std::sync::atomic::AtomicBool::new(true),
            allow_self_confirm,
            room: Mutex::new(RoomSlot::Unopened),
        }
    }

    /// Protocol discovery/roster calls must not incur implicit provider charges.
    /// Embedded backend callers retain the configured health-check policy.
    pub fn disable_startup_pings(&self) {
        self.startup_pings
            .store(false, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn with_allow_paths(mut self, paths: Vec<std::path::PathBuf>) -> Self {
        self.allow_paths = paths;
        self
    }

    async fn room_without_ping(&self) -> Result<MutexGuard<'_, RoomSlot>, BackendError> {
        self.open_room(false).await
    }

    pub fn redact_result(
        &self,
        result: rmcp::model::CallToolResult,
    ) -> rmcp::model::CallToolResult {
        fn scrub(value: &mut Value, key: &config::OpenRouterApiKey) {
            match value {
                Value::String(s) => *s = key.redact(s),
                Value::Array(a) => a.iter_mut().for_each(|v| scrub(v, key)),
                Value::Object(o) => {
                    // Provider material can put credentials in property names,
                    // including nested structuredContent, as well as values.
                    let original = std::mem::take(o);
                    for (name, mut value) in original {
                        scrub(&mut value, key);
                        o.insert(key.redact(&name), value);
                    }
                }
                _ => {}
            }
        }
        let Ok(config) = &self.config else {
            return result;
        };
        let mut value = serde_json::to_value(&result).expect("tool result serializes");
        scrub(&mut value, &config.openrouter_api_key);
        serde_json::from_value(value).unwrap_or_else(|_| {
            // A credential matching a protocol discriminator can make the
            // scrubbed result invalid. Never fall back to the secret-bearing copy.
            rmcp::model::CallToolResult::error(vec![rmcp::model::ContentBlock::text(
                "Cannot encode redacted result. Run squad doctor and retry reading the retained result.",
            )])
        })
    }

    fn check_confirmation(&self, confirm: bool) -> Result<(), BackendError> {
        if confirm && !self.allow_self_confirm {
            return Err(BackendError::new(
                ErrorCode::INVALID_COMMAND,
                "MCP self-confirmation is disabled. Restart with --allow-self-confirm only after operator authorization. A human can also confirm tournament previews in the TUI.",
            ));
        }
        Ok(())
    }

    async fn room(&self) -> Result<MutexGuard<'_, RoomSlot>, BackendError> {
        self.open_room(
            self.startup_pings
                .load(std::sync::atomic::Ordering::Relaxed),
        )
        .await
    }

    async fn open_room(&self, ping: bool) -> Result<MutexGuard<'_, RoomSlot>, BackendError> {
        let mut slot = self.room.lock().await;
        match &*slot {
            RoomSlot::Closed => {
                return Err(BackendError::new(
                    ErrorCode::NOT_READY,
                    "The MCP room has shut down.",
                ));
            }
            RoomSlot::Open(_) => return Ok(slot),
            RoomSlot::Unopened => {}
        }
        let config = self.config.as_ref().map_err(|message| {
            BackendError::new(
                ErrorCode::CONFIG_INVALID,
                crate::explain::human(ErrorCode::CONFIG_INVALID, message, "squad doctor"),
            )
        })?;
        if !ping {
            let aliases = config
                .agents
                .iter()
                .filter(|a| a.model.starts_with('~'))
                .map(|a| format!("SQUAD_MODEL_{}", a.nick.as_str().to_uppercase()))
                .chain(
                    config
                        .judge
                        .model
                        .starts_with('~')
                        .then_some("SQUAD_JUDGE_MODEL".to_owned()),
                )
                .collect::<Vec<_>>();
            if !aliases.is_empty() {
                return Err(BackendError::new(
                    ErrorCode::CONFIG_INVALID,
                    format!(
                        "{ALIAS_PIN_REQUIRED}: {} unpriced selector(s) in {}. Alias identity requires generation probes whose price cannot be bounded before resolution. Run squad catalog and pin these variables to explicit model IDs, then restart. 0 provider calls started.",
                        aliases.len(),
                        aliases.join(", ")
                    ),
                ));
            }
        }
        let mut mode_config = config.clone();
        mode_config.ping.enabled &= ping;
        let room = RoomHandle::open_headless(mode_config)
            .await
            .map_err(|error| {
                let message = config.openrouter_api_key.redact(&error.message);
                if serde_json::from_str::<squad_core::ping::PingReport>(&message).is_ok() {
                    return BackendError::new(error.code, message);
                }
                BackendError::new(
                    error.code,
                    squad_tui::markdown::sanitize(&crate::explain::human(
                        error.code,
                        &message,
                        "squad mcp",
                    )),
                )
            })?;
        *slot = RoomSlot::Open(Arc::new(room));
        Ok(slot)
    }

    /// Read retained billing warnings without opening a room or dispatching probes.
    pub async fn billing_notices(&self) -> Vec<Value> {
        let room = {
            let slot = self.room.lock().await;
            match &*slot {
                RoomSlot::Open(room) => Arc::clone(room),
                RoomSlot::Unopened | RoomSlot::Closed => return Vec::new(),
            }
        };
        RoomApi::state(room.as_ref())
            .await
            .events
            .into_iter()
            .filter_map(|event| {
                let EnvelopePayload::SystemNotice(notice) = event.content else {
                    return None;
                };
                if !squad_protocol::billing::is_notice(notice.code.as_str()) {
                    return None;
                }
                let mut value = serde_json::to_value(notice).expect("system notice serializes");
                value["eventId"] = json!(event.base.id);
                value["acceptedAt"] = json!(event.commit.accepted_at);
                Some(value)
            })
            .collect()
    }

    pub async fn startup_checks(&self) -> Option<squad_core::ping::PingReport> {
        let slot = self.room.lock().await;
        match &*slot {
            RoomSlot::Open(room) => Some(room.as_ref().startup_checks().clone()),
            _ => None,
        }
    }
    pub async fn roster(&self) -> Result<Value, BackendError> {
        let slot = self.room().await?;
        let state =
            slot.handle().try_state().await.map_err(|error| {
                BackendError::new(error.code, "Could not read the room roster.")
            })?;
        Ok(json!({
            "room": state.room,
            "participants": state.participants,
            "freeModelsNotice": state.models.iter().any(Model::free).then_some(squad_core::ping::FREE_NOTICE),
            "models": state.models,
            "dailySpend": state.daily_spend,
            "trophies": state.trophies,
        }))
    }

    pub async fn list_runs(&self) -> Result<Value, BackendError> {
        let slot = self.room().await?;
        let state = read_snapshot(slot.handle()).await?;
        let mut runs: Vec<_> = project_runs(&state.events).into_values().collect();
        runs.sort_unstable_by_key(|run| std::cmp::Reverse(run.started_at));
        let mut summaries = Vec::with_capacity(runs.len());
        for run in &runs {
            summaries.push(summarize(slot.handle(), run).await?);
        }
        summaries.extend(
            slot.handle()
                .questions()
                .await
                .map_err(|e| BackendError::new(e.code, "Could not read questions."))?,
        );
        Ok(json!({"runs": summaries}))
    }

    pub async fn ask(&self, args: AskArgs) -> Result<Value, BackendError> {
        self.check_confirmation(args.confirm)?;
        let raw = room_command(&args.prompt, args.participants.as_deref(), false)?;
        let id = match args.request_id.as_deref() {
            Some(key) => {
                let key = Uuid::parse_str(key).map_err(|_| {
                    BackendError::new(ErrorCode::INVALID_COMMAND, "request_id must be a UUID.")
                })?;
                stable_request_id("squad:mcp:question:start", &key.to_string())?
            }
            None => EventId::new(),
        };
        let slot = self.room().await?;
        let room = slot.handle();
        let state = read_snapshot(room).await?;
        let mut context = RoomHandle::parse_context(&state);
        if let Some(previous) = question(room, id).await? {
            context.roster = serde_json::from_value(previous["participants"].clone())
                .map_err(|_| BackendError::conflict())?;
        }
        let meta = SubmissionMeta::default();
        let parsed = parse(&raw, &meta, &context)
            .map_err(|e| BackendError::new(e.code, "Invalid ordinary question or participant."))?;
        if !matches!(parsed, ParsedInput::Message { .. }) {
            return Err(BackendError::new(
                ErrorCode::INVALID_COMMAND,
                "An ordinary question is required.",
            ));
        }
        let Request::UserMessage { input, parsed, .. } =
            Request::from_parsed_with_context(id, parsed, &meta, &context, args.confirm)
                .map_err(|e| BackendError::new(e.code, "Invalid ordinary question."))?
        else {
            return Err(BackendError::new(
                ErrorCode::INVALID_COMMAND,
                "Invalid ordinary question.",
            ));
        };
        check_submission(
            room.submit(Request::QuestionStart {
                input,
                parsed,
                preconfirmed: args.confirm,
            })
            .await,
        )?;
        question(room, id)
            .await?
            .ok_or_else(BackendError::not_found)
    }

    pub async fn start_tournament(&self, args: StartArgs) -> Result<Value, BackendError> {
        self.check_confirmation(args.confirm)?;
        let raw = tournament_command(&args)?;
        let id = match args.request_id.as_deref() {
            Some(key) => request_id(key)?,
            None => EventId::new(),
        };
        if let Some(max_usd) = &args.max_usd {
            if args.confirm {
                let mut error = BackendError::new(
                    ErrorCode::INVALID_COMMAND,
                    "Retry without confirm to get the exact quote and receipt.",
                );
                error.recovery = Some(RecoveryDecision {
                    options: vec![
                        RecoveryOption {
                            entry_tokens: None,
                            key: "r".into(),
                            label: "Retry without confirm (recommended)".into(),
                            selected: true,
                            action: RecoveryAction::Edit,
                            draft: None,
                        },
                        RecoveryOption {
                            entry_tokens: None,
                            key: "Esc".into(),
                            label: "Cancel".into(),
                            selected: false,
                            action: RecoveryAction::Cancel,
                            draft: None,
                        },
                    ],
                    details: json!({"retryWithout":["confirm"]}),
                });
                return Err(error);
            }
            let ceiling = tournament_ceiling_micros(max_usd)?;
            let slot = self.room_without_ping().await?;
            let room = slot.handle();
            let context = RoomHandle::parse_context(&read_snapshot(room).await?);
            let Request::UserMessage { input, parsed, .. } =
                start_request(id, &raw, &context, false, args.entry_tokens)?
            else {
                unreachable!("start_request returns a user message")
            };
            let ParsedInput::Tournament { prompt, .. } = &parsed else {
                unreachable!("start_request validates tournament mode")
            };
            let quote = room
                .quote_contest(
                    Request::ContestPreview {
                        input,
                        material: prompt.clone(),
                        parsed,
                        focus: None,
                    },
                    Some(ceiling),
                )
                .await
                .map_err(|error| BackendError::new(error.code, error.message))?;
            let mut output = json!(quote);
            output["status"] = json!("pending_confirmation");
            return Ok(output);
        }
        let slot = self.room().await?;
        let room = slot.handle();
        let state = expire_and_read_state(room).await?;
        let runs = project_runs(&state.events);

        if let Some(run) = runs.values().find(|run| run.id == id) {
            // Use the original entrants so the receipt remains comparable after
            // roster changes, and submit the caller's requested confirmation.
            let preflight = run.preflight.ok_or_else(BackendError::conflict)?;
            let context = parser::ParseContext {
                roster: preflight.participants.clone(),
                ..Default::default()
            };
            let request = start_request(id, &raw, &context, args.confirm, args.entry_tokens)
                .map_err(|_| BackendError::conflict())?;
            check_submission(room.submit(request).await)?;
            return summary_for(room, id).await;
        }

        let context = RoomHandle::parse_context(&state);
        let request = start_request(id, &raw, &context, args.confirm, args.entry_tokens)?;
        check_submission(room.submit(request).await)?;
        summary_for(room, id).await
    }

    pub async fn confirm(&self, args: ConfirmArgs) -> Result<Value, BackendError> {
        self.check_confirmation(args.confirm)?;
        let id = run_id(&args.run_id)?;
        let slot = if args.receipt_id.is_some() {
            self.room_without_ping().await?
        } else {
            self.room().await?
        };
        let room = slot.handle();
        if let Some(receipt) = args.receipt_id {
            let receipt = run_id(&receipt)?;
            if !args.confirm {
                return if room.decline_contest_quote(receipt, id) {
                    Ok(json!({"runId": id, "status": "cancelled"}))
                } else {
                    Err(BackendError::expired())
                };
            }
            check_submission(room.confirm_contest_run_quote(receipt, Some(id)).await)?;
            return summary_for(room, id).await;
        }
        if question(room, id).await?.is_some() {
            let request_id = stable_request_id("squad:mcp:question:confirm", &id.to_string())?;
            let confirmation = check_submission(
                room.submit(Request::QuestionConfirm {
                    request_id,
                    run_id: id,
                    confirm: args.confirm,
                })
                .await,
            );
            let summary = question(room, id).await;
            if matches!(&summary, Ok(Some(state)) if state["status"] == "expired") {
                return Err(BackendError::expired());
            }
            confirmation?;
            return summary?.ok_or_else(BackendError::not_found);
        }
        let state = expire_and_read_state(room).await?;
        let runs = project_runs(&state.events);
        let run = find_run(&runs, id)?;
        let confirmation = match submit_confirmation(room, run, args.confirm).await {
            Err(error) if error.code != ErrorCode::INVALID_STATE_TRANSITION => return Err(error),
            confirmation => confirmation,
        };
        let summary = summary_for(room, id).await?;
        if summary["status"] == "expired" {
            return Err(BackendError::expired());
        }
        confirmation?;
        Ok(summary)
    }

    pub async fn cancel(&self, args: RunArgs) -> Result<Value, BackendError> {
        let id = run_id(&args.run_id)?;
        let slot = self.room().await?;
        let room = slot.handle();
        if let Some(previous) = question(room, id).await? {
            if previous["status"] == "pending_confirmation" {
                let request_id = stable_request_id("squad:mcp:question:confirm", &id.to_string())?;
                check_submission(
                    room.submit(Request::QuestionConfirm {
                        request_id,
                        run_id: id,
                        confirm: false,
                    })
                    .await,
                )?;
            } else if matches!(previous["status"].as_str(), Some("running" | "paused")) {
                let request_id = stable_request_id("squad:mcp:question:cancel", &id.to_string())?;
                check_submission(
                    room.submit(Request::QuestionCancel {
                        request_id,
                        run_id: id,
                    })
                    .await,
                )?;
            }
            return question(room, id)
                .await?
                .ok_or_else(BackendError::not_found);
        }
        let state = expire_and_read_state(room).await?;
        let runs = project_runs(&state.events);
        let run = find_run(&runs, id)?;
        let cancellation = match run.status() {
            "pending_confirmation" => submit_confirmation(room, run, false).await,
            "running" => {
                let request = Request::ContestStop {
                    request_id: EventId::new(),
                    contest_id: run.state.contest_id,
                };
                check_submission(room.submit(request).await)
            }
            _ => return summarize(room, run).await,
        };
        match cancellation {
            Ok(()) => summary_for(room, id).await,
            Err(error)
                if matches!(
                    error.code,
                    ErrorCode::NOTHING_TO_STOP | ErrorCode::INVALID_STATE_TRANSITION
                ) =>
            {
                let state = read_snapshot(room).await?;
                let runs = project_runs(&state.events);
                let current = find_run(&runs, id)?;
                if current.state.state.is_terminal() {
                    return summarize(room, current).await;
                }
                Err(error)
            }
            Err(error) => Err(error),
        }
    }

    pub async fn status(&self, args: RunArgs) -> Result<Value, BackendError> {
        let id = run_id(&args.run_id)?;
        let slot = self.room().await?;
        if let Some(summary) = question(slot.handle(), id).await? {
            return Ok(summary);
        }
        summary_for(slot.handle(), id).await
    }

    pub async fn result(&self, args: RunArgs) -> Result<Value, BackendError> {
        let id = run_id(&args.run_id)?;
        let slot = self.room().await?;
        let room = slot.handle();
        if let Some(summary) = question(room, id).await? {
            if matches!(
                summary["status"].as_str(),
                Some("running" | "paused" | "pending_confirmation")
            ) {
                return Err(BackendError::new(
                    ErrorCode::NOT_READY,
                    "The question is still in progress.",
                ));
            }
            return Ok(summary);
        }
        let state = read_snapshot(room).await?;
        let runs = project_runs(&state.events);
        let run = find_run(&runs, id)?;
        if matches!(run.status(), "running" | "pending_confirmation") {
            return Err(BackendError::new(
                ErrorCode::NOT_READY,
                "The tournament is still in progress.",
            ));
        }
        let contest_id = run.state.contest_id;
        let winner_plan = run.champion.and_then(|champion| {
            // Only select an answer from a round whose ranking was accepted.
            // If the winner forfeited the last round, use their last ranked answer.
            state.events.iter().rev().find_map(|event| {
                let EnvelopePayload::TournamentEntry(entry) = &event.content else {
                    return None;
                };
                if entry.contest_id == contest_id
                    && entry.entrant == champion.champion
                    && run.rankings.iter().any(|ranking| {
                        ranking.round == entry.round && ranking.replay == entry.replay
                    })
                    && let DebateTurnOutcome::Completed { content, .. } = &entry.outcome
                {
                    return Some(content);
                }
                None
            })
        });
        let markdown = RoomApi::export(room, ExportScope::Tournament, Some(contest_id))
            .await
            .map_err(|error| BackendError::new(error.code, "Could not export the tournament."))?;
        let mut result = summarize(room, run).await?;
        result["champion"] = json!(run.champion.map(|c| &c.champion));
        if run.champion.is_some()
            && let Some(peer) = run.rankings.last().and_then(|r| r.peer.as_ref())
        {
            result["juryRule"] = json!(peer.rule);
        }
        result["winnerPlan"] = json!(winner_plan);
        result["rankings"] = json!(run.rankings);
        result["placements"] = json!(run.champion.map(|c| &c.placements));
        result["markdown"] = json!(markdown);
        result["fullLogPath"] = json!(room.full_log_path().display().to_string());
        Ok(result)
    }

    pub async fn shutdown(&self) -> Result<(), BackendError> {
        // Direct calls own scoped contests. Drain their cleanup before closing
        // the room; otherwise a stdio EOF can leave durable contests active.
        self.stopping.cancel();
        self.mode_workers.close();
        let drained =
            tokio::time::timeout(std::time::Duration::from_secs(5), self.mode_workers.wait()).await;
        // A stalled notification or cleanup must not keep provider workers alive.
        // Close the room even when the graceful drain exceeded its deadline.
        let mut slot = self.room.lock().await;
        if let RoomSlot::Open(room) = std::mem::replace(&mut *slot, RoomSlot::Closed) {
            RoomApi::shutdown(room.as_ref())
                .await
                .map_err(|error| BackendError::new(error.code, "Could not shut down the room."))?;
        }
        drained.map_err(|_| BackendError::new(ErrorCode::UNAVAILABLE, "MCP shutdown timed out"))
    }
}

impl RoomSlot {
    fn handle(&self) -> &RoomHandle {
        match self {
            Self::Open(room) => room,
            _ => unreachable!("room access requires an open room"),
        }
    }
}

fn request_id(raw: &str) -> Result<EventId, BackendError> {
    let key = Uuid::parse_str(raw)
        .map_err(|_| BackendError::new(ErrorCode::INVALID_COMMAND, "request_id must be a UUID."))?;
    stable_request_id("squad:mcp:tournament:start", &key.to_string())
}

fn stable_request_id(namespace: &str, key: &str) -> Result<EventId, BackendError> {
    // Protocol receipts accept UUIDv7 only. Derive a distinct stable
    // identity for each operation on a client key or run.
    let digest = squad_store::commit::digest(&(namespace, key))
        .map_err(|_| BackendError::new(ErrorCode::INTERNAL_ERROR, "Could not create run ID."))?;
    format!(
        "{}-{}-7{}-8{}-{}",
        &digest[..8],
        &digest[8..12],
        &digest[13..16],
        &digest[17..20],
        &digest[20..32],
    )
    .parse()
    .map_err(|_| BackendError::new(ErrorCode::INTERNAL_ERROR, "Could not create run ID."))
}

fn run_id(raw: &str) -> Result<EventId, BackendError> {
    raw.parse().map_err(|_| {
        BackendError::new(ErrorCode::INVALID_COMMAND, "run_id must be a Squad run ID.")
    })
}

fn tournament_command(args: &StartArgs) -> Result<String, BackendError> {
    let mut raw = room_command(&args.prompt, args.participants.as_deref(), true)?;
    match args.jury.as_deref() {
        None => {}
        Some("judge") => raw.push_str(" @judge"),
        Some("peers") => raw.push_str(" @peers"),
        _ => {
            return Err(BackendError::new(
                ErrorCode::INVALID_COMMAND,
                "jury must be judge or peers",
            ));
        }
    }
    Ok(raw)
}
fn room_command(
    prompt: &str,
    participants: Option<&[String]>,
    tournament: bool,
) -> Result<String, BackendError> {
    if prompt.trim().is_empty() {
        return Err(BackendError::new(
            ErrorCode::INVALID_COMMAND,
            "A brief is required.",
        ));
    }
    let mut raw = match participants {
        None if tournament => String::new(),
        None => "@all".to_owned(),
        Some([all]) if tournament && all == "@all" => "@all".to_owned(),
        Some(names) => {
            let mut seen = BTreeSet::new();
            let mut mentions = Vec::new();
            for name in names {
                let nick: MemberNick = name.parse().map_err(|_| {
                    BackendError::new(
                        ErrorCode::UNKNOWN_RECIPIENT,
                        "Invalid participant nickname.",
                    )
                })?;
                if !seen.insert(nick.clone()) {
                    return Err(BackendError::new(
                        ErrorCode::INVALID_COMMAND,
                        "Participant nicknames must be distinct.",
                    ));
                }
                mentions.push(format!("@{nick}"));
            }
            if mentions.len() < if tournament { 2 } else { 1 } {
                return Err(BackendError::new(
                    if tournament {
                        ErrorCode::TOURNAMENT_ENTRANTS_REQUIRED
                    } else {
                        ErrorCode::INVALID_COMMAND
                    },
                    format!(
                        "Selected {} participants; at least {} {} required. Edit the participant list and retry, or cancel.",
                        mentions.len(),
                        if tournament { 2 } else { 1 },
                        if tournament {
                            "tournament entrants are"
                        } else {
                            "question recipient is"
                        }
                    ),
                ));
            }
            mentions.join(" ")
        }
    };
    if !raw.is_empty() {
        raw.push(' ');
    }
    if tournament {
        raw.push_str("$tournament ");
    }
    for ch in prompt.chars() {
        // Treat the brief as text even if it contains Squad control syntax.
        if matches!(ch, '@' | '$' | '\\' | '`') {
            raw.push('\\');
        }
        raw.push(ch);
    }
    Ok(raw)
}

fn tournament_ceiling_micros(usd: &str) -> Result<u64, BackendError> {
    fn parse_micros(text: &str) -> Option<u64> {
        if text.starts_with('-') {
            return None;
        }
        let (mantissa, exponent) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
        let exponent = exponent.parse::<i64>().ok()?;
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        if whole.is_empty()
            || !whole
                .bytes()
                .chain(fraction.bytes())
                .all(|byte| byte.is_ascii_digit())
        {
            return None;
        }
        let digits = format!("{whole}{fraction}");
        let unpadded = digits.trim_start_matches('0');
        if unpadded.is_empty() {
            return Some(0);
        }
        let places = exponent
            .saturating_add(6)
            .saturating_sub(fraction.len() as i64);
        let len = (unpadded.len() as i64).saturating_add(places);
        match len {
            ..=0 => Some(0),
            1..=19 => {
                let len = len as usize;
                let mut micros = unpadded[..len.min(unpadded.len())].parse::<u64>().ok()?;
                for _ in unpadded.len()..len {
                    micros = micros.checked_mul(10)?;
                }
                (micros <= i64::MAX as u64).then_some(micros)
            }
            _ => None,
        }
    }
    parse_micros(usd).ok_or_else(|| {
        BackendError::new(
            ErrorCode::INVALID_COMMAND,
            "max_usd must be nonnegative and within the supported range.",
        )
    })
}

fn start_request(
    id: EventId,
    raw: &str,
    context: &parser::ParseContext,
    confirm: bool,
    entry_tokens: Option<u32>,
) -> Result<Request, BackendError> {
    let meta = SubmissionMeta::default();
    let parsed =
        parse(raw, &meta, context).map_err(|error| BackendError::new(error.code, error.message))?;
    if !matches!(parsed, ParsedInput::Tournament { .. }) {
        return Err(BackendError::new(
            ErrorCode::INVALID_COMMAND,
            "Invalid tournament brief.",
        ));
    }
    let mut request = Request::from_parsed_with_context(id, parsed, &meta, context, confirm)
        .map_err(|error| BackendError::new(error.code, "Invalid tournament request."))?;
    if let Request::UserMessage { input, .. } = &mut request {
        input.tournament_entry_tokens = entry_tokens;
    }
    Ok(request)
}

async fn expire_and_read_state(room: &RoomHandle) -> Result<State, BackendError> {
    let state = read_snapshot(room).await?;
    let Some(ContestState::Tournament(active)) = &state.room.active_contest else {
        return Ok(state);
    };
    if active.state != TournamentStatus::Preflight {
        return Ok(state);
    }
    let plan = state.events.iter().rev().find_map(|event| {
        if let EnvelopePayload::TournamentPreflight(preflight) = &event.content
            && preflight.base.contest_id == active.contest_id
        {
            return Some(&preflight.base);
        }
        None
    });
    let Some(plan) = plan.filter(|plan| plan.expires_at <= chrono::Utc::now()) else {
        return Ok(state);
    };
    let request = Request::ContestExpire {
        request_id: EventId::new(),
        contest_id: plan.contest_id,
        plan_id: plan.plan_id,
    };
    if let Err(error) = check_submission(room.submit(request).await)
        && error.code != ErrorCode::INVALID_STATE_TRANSITION
    {
        return Err(error);
    }
    read_snapshot(room).await
}

async fn read_snapshot(room: &RoomHandle) -> Result<State, BackendError> {
    let state = RoomApi::state(room).await;
    if state.read_failed {
        return Err(BackendError::new(
            ErrorCode::UNAVAILABLE,
            "Could not read tournament history.",
        ));
    }
    Ok(state)
}

fn check_submission(result: RequestResult) -> Result<(), BackendError> {
    match result {
        RequestResult::Accepted { .. } | RequestResult::PendingConfirmation { .. } => Ok(()),
        RequestResult::Rejected { error, .. } => Err(BackendError::rejected(&error)),
        RequestResult::Internal(_) => Err(BackendError::new(
            ErrorCode::INTERNAL_ERROR,
            "Unexpected tournament receipt.",
        )),
    }
}

async fn submit_confirmation(
    room: &RoomHandle,
    run: &Run<'_>,
    confirm: bool,
) -> Result<(), BackendError> {
    let preflight = run.preflight.ok_or_else(|| {
        BackendError::new(
            ErrorCode::NOT_READY,
            "Tournament cost estimate is unavailable.",
        )
    })?;
    let request_id = stable_request_id("squad:mcp:tournament:confirm", &run.id.to_string())?;
    let contest_id = preflight.contest_id;
    let plan_id = preflight.plan_id;
    let request = if confirm {
        Request::ContestConfirm {
            request_id,
            contest_id,
            plan_id,
        }
    } else {
        Request::ContestCancel {
            request_id,
            contest_id,
            plan_id,
        }
    };
    check_submission(room.submit(request).await)
}

async fn summary_for(room: &RoomHandle, id: EventId) -> Result<Value, BackendError> {
    let state = read_snapshot(room).await?;
    let runs = project_runs(&state.events);
    summarize(room, find_run(&runs, id)?).await
}

async fn summarize(room: &RoomHandle, run: &Run<'_>) -> Result<Value, BackendError> {
    let activity = room
        .contest_activity(run.state.contest_id)
        .await
        .map_err(|error| BackendError::new(error.code, "Could not read tournament activity."))?;
    Ok(run.summary(&activity))
}

fn find_run<'a>(
    runs: &'a BTreeMap<ContestId, Run<'a>>,
    id: EventId,
) -> Result<&'a Run<'a>, BackendError> {
    runs.values()
        .find(|run| run.id == id)
        .ok_or_else(BackendError::not_found)
}

struct Run<'a> {
    id: EventId,
    started_at: Cursor,
    state: &'a TournamentState,
    preflight: Option<&'a ContestPreflight>,
    preflight_result: Option<&'a ContestPreflightResult>,
    errors: BTreeSet<String>,
    rankings: Vec<&'a TournamentRanking>,
    champion: Option<&'a TournamentChampion>,
}

impl<'a> Run<'a> {
    fn new(event: &CommittedEnvelope, state: &'a TournamentState) -> Self {
        Self {
            id: event.base.correlation_id,
            started_at: event.commit.seq,
            state,
            preflight: None,
            preflight_result: None,
            errors: BTreeSet::new(),
            rankings: Vec::new(),
            champion: None,
        }
    }

    fn status(&self) -> &'static str {
        match self.state.state {
            TournamentStatus::Preflight => "pending_confirmation",
            TournamentStatus::Complete => "complete",
            TournamentStatus::Failed => "failed",
            TournamentStatus::Stopped
                if self
                    .preflight_result
                    .is_some_and(|r| r.status == PreflightStatus::Expired) =>
            {
                "expired"
            }
            TournamentStatus::Stopped => "cancelled",
            _ => "running",
        }
    }

    fn update_state(&mut self, state: &'a TournamentState) {
        if state.terminal_reason.as_deref() == Some("DAILY_MAX_REACHED") {
            self.errors
                .insert(format!("{:?}", ErrorCode::DAILY_MAX_REACHED));
        }
        self.state = state;
    }

    fn summary(&self, activity: &ContestActivity) -> Value {
        let mut summary = json!({
            "runId": self.id,
            "contestId": self.state.contest_id,
            "status": self.status(),
            "phase": self.state.state,
            "round": self.state.round,
            "replay": self.state.replay,
            "participants": self.preflight.map(|p| &p.participants),
            "estimatedUsd": self.preflight.map(|p| p.estimate.estimated_usd),
            "reservedUsd": self.preflight.map(|p| p.estimate.reserved_usd),
            "worstCaseUsd": self.preflight.map(|p| p.settings.get("worstCaseUsd").cloned().unwrap_or_else(|| json!(p.estimate.reserved_usd))),
            "reservationPolicy": self.preflight.and_then(|p| p.warning.as_ref()),
            "expiresAt": self.preflight.map(|p| p.expires_at),
            "work": activity.work,
            "usage": activity.usage,
            "errors": self.errors,
        });
        if let Some(p) = self.preflight {
            summary["jury"] = p
                .settings
                .get("jury")
                .cloned()
                .unwrap_or_else(|| json!("judge"));
            if summary["jury"] == "peers" {
                summary["votingCalls"] = p.settings["votingCalls"].clone();
                summary["honoraryJudgeCallsOnlyIfNeeded"] =
                    p.settings["honoraryJudgeCalls"].clone();
                summary["honoraryJudgeReservedCallsOnlyIfNeeded"] =
                    p.settings["honoraryJudgeReservedCalls"].clone();
            }
            summary["modelCalls"] = p.estimate.model_calls.into();
            if let Some(field) = p.settings.get("defaultField") {
                summary["defaultField"] = json!({
                    "selected": field["selected"], "available": field["available"],
                    "change": "Pass participants: [\"@all\"] for everyone, or a list of member nicknames."
                });
            }
        }
        summary
    }
}

fn project_runs(events: &[CommittedEnvelope]) -> BTreeMap<ContestId, Run<'_>> {
    let mut runs = BTreeMap::new();
    for event in events {
        let contest_id = match &event.content {
            EnvelopePayload::TournamentState(state)
            | EnvelopePayload::ContestState(ContestState::Tournament(state)) => {
                let run = runs
                    .entry(state.contest_id)
                    .or_insert_with(|| Run::new(event, state));
                run.update_state(state);
                continue;
            }
            EnvelopePayload::TournamentPreflight(preflight) => Some(preflight.base.contest_id),
            EnvelopePayload::ContestPreflightResult(result) => Some(result.contest_id),
            EnvelopePayload::WorkState(work) => work.contest_id,
            EnvelopePayload::Error(error) => error.contest_id,
            EnvelopePayload::TournamentRanking(ranking) => Some(ranking.contest_id),
            EnvelopePayload::TournamentChampion(champion) => Some(champion.contest_id),
            _ => None,
        };
        let Some(run) = contest_id.and_then(|id| runs.get_mut(&id)) else {
            continue;
        };
        match &event.content {
            EnvelopePayload::TournamentPreflight(preflight) => {
                run.id = event.base.correlation_id;
                run.preflight = Some(&preflight.base);
            }
            EnvelopePayload::ContestPreflightResult(result) => {
                run.preflight_result = Some(result);
                if let Some(error) = &result.error {
                    run.errors.insert(format!("{:?}", error.code));
                }
            }
            EnvelopePayload::WorkState(work) => {
                if let Some(error) = &work.error {
                    run.errors.insert(format!("{:?}", error.code));
                }
            }
            EnvelopePayload::Error(error) => {
                run.errors.insert(format!("{:?}", error.code));
            }
            EnvelopePayload::TournamentRanking(ranking) => run.rankings.push(ranking),
            EnvelopePayload::TournamentChampion(champion) => run.champion = Some(champion),
            _ => {}
        }
    }
    runs
}

async fn question(room: &RoomHandle, id: EventId) -> Result<Option<Value>, BackendError> {
    room.question(id)
        .await
        .map_err(|e| BackendError::new(e.code, "Could not read question."))
}

#[cfg(test)]
mod command_tests {
    use super::*;

    #[tokio::test]
    async fn reading_billing_notices_does_not_open_an_unused_room() {
        let root = tempfile::tempdir().unwrap();
        let env = BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "unused-fixture-key".into()),
            (
                "OPENROUTER_BASE_URL".into(),
                "http://127.0.0.1:1/api/v1/".into(),
            ),
        ]);
        let config = SquadConfig::load_with_env(
            &config::LoadOptions {
                env_file: None,
                data_dir: Some(root.path().join("data")),
                working_dir: root.path().to_owned(),
                config_dir: None,
                default_data_dir: root.path().join("data"),
            },
            &env,
        )
        .unwrap();
        let database = config.data_dir.join("squad.db");
        let backend = Backend::new(Ok(config), false);
        assert!(backend.billing_notices().await.is_empty());
        assert!(matches!(*backend.room.lock().await, RoomSlot::Unopened));
        assert!(
            !database.exists(),
            "reading warnings must not initialize storage"
        );
    }

    #[tokio::test]
    async fn stalled_mode_cleanup_still_closes_the_room_on_shutdown() {
        let backend = Backend::new(Err("fixture configuration".into()), false);
        let worker = backend.mode_workers.spawn(std::future::pending::<()>());
        let error = backend.shutdown().await.unwrap_err();
        worker.abort();
        assert_eq!(error.code, ErrorCode::UNAVAILABLE);
        assert!(error.message.contains("timed out"));
        assert!(
            matches!(*backend.room.lock().await, RoomSlot::Closed),
            "a cleanup timeout must not leave the room open and its runtime billing"
        );
    }

    #[test]
    fn credentials_in_structured_result_property_names_are_redacted() {
        let key = "fixture-result-secret";
        let root = tempfile::tempdir().unwrap();
        let env = BTreeMap::from([("OPENROUTER_API_KEY".into(), key.into())]);
        let config = SquadConfig::load_with_env(
            &config::LoadOptions {
                env_file: None,
                data_dir: None,
                working_dir: root.path().to_owned(),
                config_dir: None,
                default_data_dir: root.path().join("data"),
            },
            &env,
        )
        .unwrap();
        let backend = Backend::new(Ok(config), false);
        let mut result =
            rmcp::model::CallToolResult::success(vec![rmcp::model::ContentBlock::text(
                "retained answer",
            )]);
        result.structured_content =
            Some(json!({"findings": [{ (key): {"value": key}, "safe": "retained"}]}));
        let output = backend.redact_result(result);
        let encoded = serde_json::to_string(&output).unwrap();
        assert!(!encoded.contains(key), "{encoded}");
        assert_eq!(
            output.structured_content.unwrap()["findings"][0]["[REDACTED]"]["value"],
            "[REDACTED]"
        );
    }

    #[test]
    fn invalid_redacted_protocol_result_fails_closed() {
        let root = tempfile::tempdir().unwrap();
        let env = BTreeMap::from([("OPENROUTER_API_KEY".into(), "text".into())]);
        let config = SquadConfig::load_with_env(
            &config::LoadOptions {
                env_file: None,
                data_dir: None,
                working_dir: root.path().to_owned(),
                config_dir: None,
                default_data_dir: root.path().join("data"),
            },
            &env,
        )
        .unwrap();
        let result = rmcp::model::CallToolResult::success(vec![rmcp::model::ContentBlock::text(
            "private result must never be returned as fallback",
        )]);
        let output = Backend::new(Ok(config), false).redact_result(result);
        assert_eq!(output.is_error, Some(true));
        let encoded = serde_json::to_string(&output).unwrap();
        assert!(!encoded.contains("private result must never be returned as fallback"));
        assert!(encoded.contains("Cannot encode redacted result"));
    }

    #[test]
    fn decimal_tournament_ceiling_preserves_exact_micros_and_floors_fractions() {
        for (input, expected) in [
            ("0.000249", 249),
            ("0.00024999999999999999999", 249),
            ("2.49e-4", 249),
            ("1e-1000", 0),
            ("9223372036854.775807", i64::MAX as u64),
        ] {
            assert_eq!(tournament_ceiling_micros(input).unwrap(), expected);
        }
        for input in ["-0.1", "9223372036854.775808", "1e1000"] {
            assert!(tournament_ceiling_micros(input).is_err());
        }
    }

    #[test]
    fn tournament_jury_is_separate_from_question_text() {
        let mut args = StartArgs {
            max_usd: None,
            entry_tokens: None,
            prompt: "Compare @peers and $tournament literally".into(),
            participants: None,
            jury: Some("peers".into()),
            request_id: None,
            confirm: false,
        };
        assert_eq!(
            tournament_command(&args).unwrap(),
            "$tournament Compare \\@peers and \\$tournament literally @peers"
        );
        args.jury = None;
        assert!(!tournament_command(&args).unwrap().ends_with(" @peers"));
        args.jury = Some("invalid".into());
        assert!(tournament_command(&args).is_err());
        assert_eq!(
            room_command(&args.prompt, None, false).unwrap(),
            "@all Compare \\@peers and \\$tournament literally"
        );
    }
}
