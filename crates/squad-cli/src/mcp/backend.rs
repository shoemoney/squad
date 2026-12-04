//! MCP operations over the same room, receipts, and budget ledger as the CLI.
pub mod modes;
pub const ALIAS_PIN_REQUIRED: &str = "MCP aliases require explicit catalog model IDs";
use super::types::{AskArgs, ConfirmArgs, RunArgs, StartArgs};
use crate::{adapter::State, room_api::RoomApi};
use rmcp::{RoleServer, service::RequestContext};
use serde_json::{Value, json};
use squad_core::{
    room::{ContestRunQuote, RoomHandle},
    state::ContestActivity,
};
use squad_protocol::{parser::SubmissionMeta, *};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
use tokio::sync::{Mutex, MutexGuard};
use uuid::Uuid;

fn scrub_text(text: &str, key: Option<&config::OpenRouterApiKey>) -> String {
    use std::sync::LazyLock;
    // MCP shares the CLI's terminal sanitizer. Existing CLI redactors replace
    // configured literals only, so shape masking belongs at this boundary.
    static SECRETS: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
        r"(?i)(?:sk-(?:or-v1-|ant-api\d+-|proj-)?[a-z0-9_-]{16,}|gh[pousr]_[a-z0-9]{20,}|ghs_[a-z0-9]{20,}|github_pat_[a-z0-9_]{20,}|AIza[a-z0-9_-]{20,}|Bearer[ \t]+[a-z0-9._~+/=-]+|eyJ[a-z0-9_-]+\.[a-z0-9_-]+\.[a-z0-9_-]+)"
    ).expect("constant secret pattern")
    });
    static HOME: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r#"/(?:Users|home)/[^/\r\n"'<>]+/"#).expect("constant home pattern")
    });
    let text = squad_tui::markdown::sanitize(text);
    let text = key.map(|k| k.redact(&text)).unwrap_or(text);
    let text = SECRETS.replace_all(&text, "[REDACTED]");
    HOME.replace_all(&text, "~/").into_owned()
}
fn scrub_output(value: &mut Value, key: Option<&config::OpenRouterApiKey>) {
    match value {
        Value::String(s) => *s = scrub_text(s, key),
        Value::Array(a) => a.iter_mut().for_each(|v| scrub_output(v, key)),
        Value::Object(o) => {
            let original = std::mem::take(o);
            for (name, mut value) in original {
                scrub_output(&mut value, key);
                o.insert(scrub_text(&name, key), value);
            }
        }
        _ => {}
    }
}

pub struct Backend {
    responses: super::responses::Responses,
    pub(super) mode_workers: tokio_util::task::TaskTracker,
    stopping: tokio_util::sync::CancellationToken,
    config: Result<SquadConfig, String>,
    allow_paths: Vec<std::path::PathBuf>,
    startup_pings: std::sync::atomic::AtomicBool,
    allow_self_confirm: bool,
    room: Mutex<RoomSlot>,
    contest_quotes: Mutex<BTreeMap<EventId, PendingContestQuote>>,
    approved_tournaments: Mutex<BTreeMap<EventId, Value>>,
}

struct PendingContestQuote {
    quote: ContestRunQuote,
    digest: String,
    review: Option<modes::ReviewRun>,
}

enum RoomSlot {
    Unopened,
    Open(Arc<RoomHandle>),
    Closed,
}

#[derive(Debug)]
pub struct BackendError {
    pub response: Option<Box<Value>>,
    pub recovery: Option<RecoveryDecision>,
    pub code: ErrorCode,
    pub message: String,
}

impl BackendError {
    fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        let message = message.into();
        Self {
            response: None,
            recovery: squad_core::router::error(code, message.clone()).recovery,
            code,
            message,
        }
    }

    fn with_response(mut self, mut value: Value) -> Self {
        value["code"] = json!(self.code);
        value["message"] = json!(self.message);
        // Retain the established recovery envelope without a submit/re-run action.
        value["recovery"] = json!(RecoveryDecision {
            details: Value::Null,
            options: vec![
                RecoveryOption {
                    key: "1".into(),
                    label: "Read the recommended repair above".into(),
                    selected: true,
                    action: RecoveryAction::Edit,
                    entry_tokens: None,
                    draft: None
                },
                RecoveryOption {
                    key: "Esc".into(),
                    label: "Stop; keep existing work".into(),
                    selected: false,
                    action: RecoveryAction::Cancel,
                    entry_tokens: None,
                    draft: None
                },
            ],
        });
        self.response = Some(Box::new(value));
        self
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
            response: None,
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
            responses: Default::default(),
            mode_workers: tokio_util::task::TaskTracker::new(),
            stopping: tokio_util::sync::CancellationToken::new(),
            config,
            allow_paths: Vec::new(),
            startup_pings: std::sync::atomic::AtomicBool::new(true),
            allow_self_confirm,
            room: Mutex::new(RoomSlot::Unopened),
            contest_quotes: Mutex::new(BTreeMap::new()),
            approved_tournaments: Mutex::new(BTreeMap::new()),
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
        self.redact_result_for("", result)
    }

    pub fn redact_result_for(
        &self,
        owner: &str,
        result: rmcp::model::CallToolResult,
    ) -> rmcp::model::CallToolResult {
        let key = self
            .config
            .as_ref()
            .ok()
            .map(|config| &config.openrouter_api_key);
        let mut value = serde_json::to_value(&result).expect("tool result serializes");
        scrub_output(&mut value, key);
        // The SDK text mirror contains serialized JSON: decode before cleaning,
        // then rebuild it from the same scrubbed structured value.
        if let Some(structured) = value.get("structuredContent").cloned()
            && let Some(content) = value.get_mut("content").and_then(Value::as_array_mut)
        {
            for block in content {
                if block["type"] == "text" {
                    block["text"] = json!(structured.to_string());
                }
            }
        }
        let result = serde_json::from_value(value).unwrap_or_else(|_| {
            // A credential matching a protocol discriminator can make the
            // scrubbed result invalid. Never fall back to the secret-bearing copy.
            rmcp::model::CallToolResult::error(vec![rmcp::model::ContentBlock::text(
                "Cannot encode redacted result. Run squad doctor and retry reading the retained result.",
            )])
        });
        self.responses.bound_owned(owner, result)
    }

    pub fn read_response(&self, args: super::types::ReadResultArgs) -> rmcp::model::CallToolResult {
        self.read_response_for("", args)
    }
    pub fn read_response_for(
        &self,
        owner: &str,
        args: super::types::ReadResultArgs,
    ) -> rmcp::model::CallToolResult {
        self.redact_result_for(
            owner,
            self.responses
                .read_owned(owner, &args.result_id, args.offset),
        )
    }

    pub(super) fn scrub_wire_value(&self, value: &mut Value) {
        scrub_output(
            value,
            self.config.as_ref().ok().map(|c| &c.openrouter_api_key),
        );
    }
    pub(super) fn scrub_wire_text(&self, text: &str) -> String {
        scrub_text(
            text,
            self.config.as_ref().ok().map(|c| &c.openrouter_api_key),
        )
    }

    fn check_confirmation(&self, confirm: bool) -> Result<(), BackendError> {
        if confirm && !self.allow_self_confirm {
            return Err(BackendError::new(
                ErrorCode::INVALID_COMMAND,
                "MCP approval is disabled. Ask the operator to enable --allow-self-confirm, or cancel the preview.",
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

    async fn quota_reset(&self, id: EventId) -> Result<Option<DateTime>, BackendError> {
        let slot = self.room.lock().await;
        match &*slot {
            RoomSlot::Open(room) => room
                .free_quota_reset(Some(id))
                .await
                .map_err(|e| BackendError::new(e.code, "Could not read free quota reset.")),
            _ => Ok(None),
        }
    }

    pub async fn annotate_quotas(&self, value: &mut Value) -> Result<(), BackendError> {
        if let Some(runs) = value.get_mut("runs").and_then(Value::as_array_mut) {
            for run in runs {
                self.annotate_run_quota(run).await?;
            }
        } else {
            self.annotate_run_quota(value).await?;
        }
        Ok(())
    }
    async fn annotate_run_quota(&self, value: &mut Value) -> Result<(), BackendError> {
        if value["status"] != "running" || value["work"]["queued"].as_u64().unwrap_or(0) == 0 {
            return Ok(());
        }
        let id = value
            .get("contestId")
            .filter(|v| !v.is_null())
            .unwrap_or(&value["runId"]);
        if let Some(id) = id.as_str().and_then(|s| s.parse().ok()) {
            annotate_quota(value, self.quota_reset(id).await?);
        }
        Ok(())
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
        self.list_runs_page(super::types::ListArgs::default()).await
    }

    pub async fn list_runs_page(
        &self,
        args: super::types::ListArgs,
    ) -> Result<Value, BackendError> {
        if args.history_seq.is_some_and(|seq| seq < 0) {
            return Err(BackendError::new(
                ErrorCode::INVALID_COMMAND,
                "History cursor must be nonnegative.",
            ));
        }
        let slot = self.room().await?;
        if let Some(seq) = args.history_seq {
            let (events, next) = slot
                .handle()
                .mcp_history_page(seq, MAX_HISTORY_BYTES)
                .await
                .map_err(|e| BackendError::new(e.code, e.message))?;
            return Ok(
                json!({"events":events,"done":next.is_none(),"next_call":next.map(|seq| json!({"name":"squad_contests_list","arguments":{"history_seq":seq}}))}),
            );
        }
        if !history_fits(slot.handle()).await? {
            return Ok(history_delivery());
        }
        let state = read_snapshot(slot.handle()).await?;
        let mut runs: Vec<_> = project_runs(&state.events).into_values().collect();
        runs.sort_unstable_by_key(|run| std::cmp::Reverse(run.started_at));
        let mut summaries = Vec::with_capacity(runs.len());
        for run in &runs {
            summaries.push(summarize(slot.handle(), run).await?);
        }
        summaries.extend(
            slot.handle()
                .mcp_questions_bounded(None, MAX_HISTORY_BYTES)
                .await
                .map_err(|e| BackendError::new(e.code, "Could not read questions."))?,
        );
        Ok(json!({"runs": summaries}))
    }

    pub async fn ask(&self, args: AskArgs) -> Result<Value, BackendError> {
        let ceiling_micros = args
            .max_usd
            .map(squad_core::admission::ceiling_from_usd)
            .transpose()
            .map_err(|_| BackendError::new(
                ErrorCode::INVALID_COMMAND,
                "max_usd must be finite, nonnegative and within the supported range. No work started.",
            ))?;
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
        let slot = self.room_without_ping().await?;
        let room = slot.handle();
        let state = read_snapshot(room).await?;
        let mut context = RoomHandle::parse_context(&state);
        if let Some(previous) = question(room, id, self.allow_self_confirm).await? {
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
            Request::from_parsed_with_context(id, parsed, &meta, &context, false)
                .map_err(|e| BackendError::new(e.code, "Invalid ordinary question."))?
        else {
            return Err(BackendError::new(
                ErrorCode::INVALID_COMMAND,
                "Invalid ordinary question.",
            ));
        };
        check_submission(
            room.submit_bounded_question(
                Request::QuestionStart {
                    input,
                    parsed,
                    preconfirmed: false,
                },
                squad_core::room::QuestionAdmissionOptions {
                    ceiling_micros,
                    force_review: true,
                },
            )
            .await,
        )?;
        question(room, id, self.allow_self_confirm)
            .await?
            .ok_or_else(BackendError::not_found)
    }

    pub async fn start_tournament(&self, args: StartArgs) -> Result<Value, BackendError> {
        if args
            .entry_tokens
            .is_some_and(|limit| !(256..=8192).contains(&limit))
        {
            return Err(BackendError::new(
                ErrorCode::INVALID_COMMAND,
                "entry_tokens must be between 256 and 8192. No work started.",
            ));
        }
        let ceiling = caller_ceiling(args.max_usd)?;
        let raw = tournament_command(&args)?;
        let id = match args.request_id.as_deref() {
            Some(key) => request_id(key)?,
            None => EventId::new(),
        };
        let slot = self.room_without_ping().await?;
        let room = slot.handle();
        let state = read_snapshot(room).await?;
        if let Some(run) = project_runs(&state.events)
            .values()
            .find(|run| run.id == id)
        {
            return summarize(room, run).await;
        }
        let context = RoomHandle::parse_context(&state);
        let request = start_request(id, &raw, &context, args.entry_tokens)?;
        self.preview_contest(room, id, request, ceiling, None).await
    }

    async fn preview_contest(
        &self,
        room: &RoomHandle,
        id: EventId,
        request: Request,
        ceiling: Option<u64>,
        review: Option<modes::ReviewRun>,
    ) -> Result<Value, BackendError> {
        let digest = squad_store::commit::digest(&(&request, ceiling))
            .map_err(|_| BackendError::conflict())?;
        let mut quotes = self.contest_quotes.lock().await;
        let now = chrono::Utc::now();
        quotes.retain(|_, quote| quote.quote.expires_at > now);
        if let Some(saved) = quotes.get(&id) {
            if saved.digest != digest {
                return Err(BackendError::conflict());
            }
            return Ok(self.contest_preview_value(&saved.quote));
        }
        let quote = room
            .quote_contest(request, ceiling)
            .await
            .map_err(|error| BackendError::new(error.code, error.message))?;
        if quotes.len() >= 256
            && let Some(oldest) = quotes.values().min_by_key(|entry| entry.quote.expires_at)
        {
            let id = oldest.quote.run_id;
            quotes.remove(&id);
        }
        let value = self.contest_preview_value(&quote);
        quotes.insert(
            quote.run_id,
            PendingContestQuote {
                quote,
                digest,
                review,
            },
        );
        Ok(value)
    }

    fn contest_preview_value(&self, quote: &ContestRunQuote) -> Value {
        let cancel = json!({"name":"squad_contest_cancel","arguments":{"run_id":quote.run_id}});
        let approve = json!({
            "name":"squad_contest_confirm",
            "arguments":{"run_id":quote.run_id,"confirm":true,"quote_receipt":quote.receipt_id}
        });
        let mut result = json!({
            "runId":quote.run_id,"receiptId":quote.receipt_id,"maximumMicros":quote.maximum_micros,
            "upperBoundMicros":quote.maximum_micros,"expiresAt":quote.expires_at,
            "kind":quote.kind,"participants":quote.participants,
        });
        result["quote"] = result.clone();
        result["status"] = json!("pending_confirmation");
        result["charge"] = json!({"calls":0,"costUsd":0.0});
        result["next_call"] = if self.allow_self_confirm {
            approve.clone()
        } else {
            cancel.clone()
        };
        let mut options = vec![json!({"label":"Cancel without starting generation","call":cancel})];
        if self.allow_self_confirm {
            options.insert(
                0,
                json!({"label":"Recommended: approve this exact quote","call":approve}),
            );
        }
        result["options"] = json!(options);
        result
    }

    pub async fn confirm(
        &self,
        args: ConfirmArgs,
        ctx: RequestContext<RoleServer>,
    ) -> Result<Value, BackendError> {
        self.check_confirmation(args.confirm)?;
        let id = run_id(&args.run_id)?;
        let slot = self.room_without_ping().await?;
        let RoomSlot::Open(room) = &*slot else {
            unreachable!("opened room")
        };
        let room = room.clone();
        if let Some(summary) = question(&room, id, self.allow_self_confirm).await? {
            if args.confirm {
                if summary["status"] == "expired" {
                    return Err(BackendError::expired());
                }
                let saved_receipt = summary.pointer("/review/receiptId").and_then(Value::as_str);
                if saved_receipt.is_none() || saved_receipt != args.quote_receipt.as_deref() {
                    return Err(BackendError::new(
                        ErrorCode::INVALID_COMMAND,
                        "The approval needs the quote receipt from this question's preview. Read the preview and use its approval call, or cancel.",
                    ));
                }
            }
            return confirm_question(&room, id, args.confirm).await;
        }

        let mut quotes = self.contest_quotes.lock().await;
        if let Some(pending) = quotes.get(&id) {
            if !args.confirm {
                quotes.remove(&id);
                return Ok(json!({"runId":id,"status":"cancelled"}));
            }
            if args.quote_receipt.as_deref() != Some(pending.quote.receipt_id.to_string().as_str())
            {
                return Err(BackendError::new(
                    ErrorCode::INVALID_COMMAND,
                    "Use the quote receipt returned for this contest run, or cancel.",
                ));
            }
            let pending = quotes.remove(&id).expect("preview held under lock");
            drop(quotes);
            if ctx.ct.is_cancelled() {
                return Err(BackendError::new(
                    ErrorCode::NOT_READY,
                    "Approval was cancelled before work started.",
                ));
            }
            let result = room.confirm_contest_quote(pending.quote.receipt_id).await;
            check_submission(result)?;
            drop(slot);
            let approved = self.contest_preview_value(&pending.quote)["quote"].clone();
            let mut summary = if let Some(review) = pending.review {
                let mut result = self
                    .finish_confirmed_review(room, id, pending.quote.maximum_micros, review, ctx)
                    .await?;
                result["charge"] = result["cost"].clone();
                result["runId"] = json!(id);
                result
            } else {
                let mut approved_tournaments = self.approved_tournaments.lock().await;
                if approved_tournaments.len() >= 256 {
                    approved_tournaments.pop_first();
                }
                approved_tournaments.insert(id, approved.clone());
                drop(approved_tournaments);
                let mut result = summary_for(&room, id).await?;
                result["charge"] = result["usage"].clone();
                result
            };
            summary["quote"] = approved.clone();
            summary["approvedQuote"] = approved;
            return Ok(summary);
        }
        drop(quotes);
        if args.confirm {
            return Err(BackendError::new(
                ErrorCode::INVALID_STATE_TRANSITION,
                "This contest quote expired or was already used. Request a new quote or cancel.",
            ));
        }
        let state = expire_and_read_state(&room).await?;
        let runs = project_runs(&state.events);
        let run = find_run(&runs, id)?;
        submit_confirmation(&room, run).await?;
        summary_for(&room, id).await
    }

    pub async fn cancel(&self, args: RunArgs) -> Result<Value, BackendError> {
        let id = run_id(&args.run_id)?;
        if self.contest_quotes.lock().await.remove(&id).is_some() {
            return Ok(json!({"runId":id,"status":"cancelled"}));
        }
        let slot = self.room().await?;
        let room = slot.handle();
        if let Some(previous) = question(room, id, self.allow_self_confirm).await? {
            if previous["status"] == "pending_confirmation" {
                let request_id = question_decision_id(id, false)?;
                check_submission(
                    room.submit(Request::QuestionConfirm {
                        request_id,
                        run_id: id,
                        confirm: false,
                    })
                    .await,
                )?;
            } else if previous["status"] == "running" {
                let request_id = stable_request_id("squad:mcp:question:cancel", &id.to_string())?;
                check_submission(
                    room.submit(Request::QuestionCancel {
                        request_id,
                        run_id: id,
                    })
                    .await,
                )?;
            }
            return question(room, id, self.allow_self_confirm)
                .await?
                .ok_or_else(BackendError::not_found);
        }
        let state = expire_and_read_state(room).await?;
        let runs = project_runs(&state.events);
        let run = find_run(&runs, id)?;
        let cancellation = match run.status() {
            "pending_confirmation" => submit_confirmation(room, run).await,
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
        if let Some(pending) = self.contest_quotes.lock().await.get(&id) {
            if pending.quote.expires_at <= chrono::Utc::now() {
                return Ok(json!({"runId":id,"status":"expired"}));
            }
            return Ok(self.contest_preview_value(&pending.quote));
        }
        let slot = self.room().await?;
        if let Some(summary) = question(slot.handle(), id, self.allow_self_confirm).await? {
            return Ok(summary);
        }
        let mut summary = summary_for(slot.handle(), id).await?;
        if let Some(quote) = self.approved_tournaments.lock().await.get(&id) {
            summary["charge"] = summary["usage"].clone();
            summary["approvedQuote"] = quote.clone();
        }
        Ok(summary)
    }

    pub async fn result(&self, args: RunArgs) -> Result<Value, BackendError> {
        let id = run_id(&args.run_id)?;
        if self.contest_quotes.lock().await.contains_key(&id) {
            return Err(BackendError::new(
                ErrorCode::NOT_READY,
                "Approve the contest quote before requesting results.",
            ));
        }
        let slot = self.room().await?;
        let room = slot.handle();
        if !history_fits(room).await? {
            return Ok(history_delivery());
        }
        if let Some(summary) = question(room, id, self.allow_self_confirm).await? {
            if summary["status"] == "running" || summary["status"] == "pending_confirmation" {
                return Err(BackendError::new(
                    ErrorCode::NOT_READY,
                    "The question is still in progress.",
                ));
            }
            return Ok(summary);
        }
        if !history_fits(room).await? {
            return Ok(history_delivery());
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
        let markdown = room
            .mcp_export_bounded(ExportScope::Tournament, Some(contest_id), MAX_HISTORY_BYTES)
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
    match args.jury.as_deref().unwrap_or("judge") {
        "judge" => {}
        "peers" => raw.push_str(" @peers"),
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
        None => "@all".to_owned(),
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
            if mentions.len() < if tournament { 3 } else { 1 } {
                return Err(BackendError::new(
                    if tournament {
                        ErrorCode::TOURNAMENT_ENTRANTS_REQUIRED
                    } else {
                        ErrorCode::INVALID_COMMAND
                    },
                    format!(
                        "Selected {} participants; at least {} {} required. Edit the participant list and retry, or cancel.",
                        mentions.len(),
                        if tournament { 3 } else { 1 },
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
    raw.push_str(if tournament { " $tournament " } else { " " });
    for ch in prompt.chars() {
        // Treat the brief as text even if it contains Squad control syntax.
        if matches!(ch, '@' | '$' | '\\' | '`') {
            raw.push('\\');
        }
        raw.push(ch);
    }
    Ok(raw)
}

fn start_request(
    id: EventId,
    raw: &str,
    context: &parser::ParseContext,
    entry_tokens: Option<u32>,
) -> Result<Request, BackendError> {
    let meta = SubmissionMeta::default();
    let parsed =
        parse(raw, &meta, context).map_err(|error| BackendError::new(error.code, error.message))?;
    let ParsedInput::Tournament { prompt, .. } = &parsed else {
        return Err(BackendError::new(
            ErrorCode::INVALID_COMMAND,
            "Invalid tournament brief.",
        ));
    };
    let material = prompt.clone();
    let Request::UserMessage {
        mut input, parsed, ..
    } = Request::from_parsed_with_context(id, parsed, &meta, context, false)
        .map_err(|error| BackendError::new(error.code, "Invalid tournament request."))?
    else {
        return Err(BackendError::new(
            ErrorCode::INVALID_COMMAND,
            "Invalid tournament request.",
        ));
    };
    input.tournament_entry_tokens = entry_tokens;
    Ok(Request::ContestPreview {
        input,
        parsed,
        material,
        focus: None,
    })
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

const MAX_HISTORY_BYTES: usize = 4 * 1024 * 1024;
async fn history_fits(room: &RoomHandle) -> Result<bool, BackendError> {
    room.mcp_history_fits(MAX_HISTORY_BYTES)
        .await
        .map_err(|e| BackendError::new(e.code, "Could not measure history."))
}
fn history_delivery() -> Value {
    json!({"code":"HISTORY_PAGED","truncated":true,"runs":[],
        "message":"History exceeds the in-memory projection budget. Read bounded pages of committed events with next_call. A page may itself use squad_result_read chunk delivery. No generation started.",
        "next_call":{"name":"squad_contests_list","arguments":{"history_seq":0}}})
}
async fn read_snapshot(room: &RoomHandle) -> Result<State, BackendError> {
    if !history_fits(room).await? {
        return Err(BackendError::new(
            ErrorCode::UNAVAILABLE,
            "History exceeds the projection budget. Read squad_contests_list history_seq=0 and follow next_call to recover every committed event without generation.",
        ));
    }
    let state = room
        .try_state()
        .await
        .map_err(|e| BackendError::new(e.code, "Could not read room state."))?;
    let mut events = Vec::new();
    let mut seq = 0;
    loop {
        let (page, next) = room
            .mcp_history_page(seq, MAX_HISTORY_BYTES)
            .await
            .map_err(|e| BackendError::new(e.code, e.message))?;
        events.extend(page);
        let bytes: usize = events
            .iter()
            .map(|e| serde_json::to_vec(e).expect("event serializes").len())
            .sum();
        if bytes > MAX_HISTORY_BYTES {
            return Err(BackendError::new(
                ErrorCode::UNAVAILABLE,
                "History grew beyond the projection budget. Read squad_contests_list history_seq=0 and follow next_call.",
            ));
        }
        match next {
            Some(next) => seq = next,
            None => break,
        }
    }
    Ok(State {
        room: state,
        events,
        read_failed: false,
    })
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

fn caller_ceiling(max_usd: Option<f64>) -> Result<Option<u64>, BackendError> {
    max_usd.map(squad_core::admission::ceiling_from_usd).transpose()
        .map_err(|_| BackendError::new(ErrorCode::INVALID_COMMAND, "max_usd must be finite, nonnegative and within the supported range. No work started."))
}

async fn submit_confirmation(room: &RoomHandle, run: &Run<'_>) -> Result<(), BackendError> {
    let preflight = run.preflight.ok_or_else(|| {
        BackendError::new(
            ErrorCode::NOT_READY,
            "Tournament cost estimate is unavailable.",
        )
    })?;
    let request_id = stable_request_id("squad:mcp:tournament:confirm", &run.id.to_string())?;
    let contest_id = preflight.contest_id;
    let plan_id = preflight.plan_id;
    let request = Request::ContestCancel {
        request_id,
        contest_id,
        plan_id,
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
        if let Some(p) = self.preflight
            && p.settings["jury"] == "peers"
        {
            summary["jury"] = "peers".into();
            summary["votingCalls"] = p.settings["votingCalls"].clone();
            summary["modelCalls"] = p.estimate.model_calls.into();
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

async fn confirm_question(
    room: &RoomHandle,
    id: EventId,
    confirm: bool,
) -> Result<Value, BackendError> {
    let request_id = question_decision_id(id, confirm)?;
    check_submission(
        room.submit(Request::QuestionConfirm {
            request_id,
            run_id: id,
            confirm,
        })
        .await,
    )?;
    let summary = question(room, id, false)
        .await?
        .ok_or_else(BackendError::not_found)?;
    if summary["status"] == "expired" {
        return Err(BackendError::expired());
    }
    Ok(summary)
}

fn question_decision_id(id: EventId, confirm: bool) -> Result<EventId, BackendError> {
    let operation = if confirm {
        "squad:mcp:question:confirm"
    } else {
        "squad:mcp:question:decline"
    };
    stable_request_id(operation, &id.to_string())
}

async fn question(
    room: &RoomHandle,
    id: EventId,
    can_approve: bool,
) -> Result<Option<Value>, BackendError> {
    let mut rows = room
        .mcp_questions_bounded(Some(id), MAX_HISTORY_BYTES)
        .await
        .map_err(|e| BackendError::new(e.code, "Could not read question."))?;
    if let Some(summary) = rows.last_mut() {
        summary["charge"] = summary["usage"].clone();
        if let Some(quote) = summary.pointer("/review/quote").cloned() {
            summary["quote"] = quote.clone();
            if summary["status"] == "pending_confirmation" {
                let cancel = json!({"name": "squad_contest_cancel", "arguments": {"run_id": id}});
                summary["next_call"] = cancel.clone();
                if can_approve && let Some(receipt) = summary.pointer("/review/receiptId").cloned()
                {
                    summary["next_call"] = json!({
                        "name": "squad_contest_confirm",
                        "arguments": {"run_id": id, "confirm": true, "quote_receipt": receipt},
                    });
                }
                summary["options"] = if summary["next_call"] == cancel {
                    json!([{"label":"Recommended: cancel without starting generation","call":cancel}])
                } else {
                    json!([
                        {"label":"Recommended: approve the returned quote to start generation","call":summary["next_call"]},
                        {"label":"Cancel without starting generation","call":cancel},
                    ])
                };
            } else if summary
                .pointer("/review/workIds")
                .and_then(Value::as_array)
                .is_some_and(|ids| !ids.is_empty())
            {
                summary["approvedQuote"] = quote;
            }
        }
    }
    Ok(rows.pop())
}

pub(super) fn annotate_quota(value: &mut Value, reset: Option<DateTime>) {
    let Some(reset) = reset else {
        return;
    };
    if let Some(runs) = value.get_mut("runs").and_then(Value::as_array_mut) {
        for run in runs {
            annotate_quota(run, Some(reset));
        }
    }
    if value["status"] == "running" && value["work"]["queued"].as_u64().unwrap_or(0) > 0 {
        if value["work"]["running"].as_u64().unwrap_or(0) == 0 {
            value["status"] = json!("blocked_by_free_quota");
        }
        let mut quota = quota_response(reset);
        quota["next_call"] =
            json!({"name":"squad_contest_status", "arguments":{"run_id":value["runId"]}});
        value["freeQuota"] = quota;
    }
}

pub(super) fn quota_response(reset: DateTime) -> Value {
    json!({"code":"FREE_QUOTA_EXHAUSTED", "message":"Daily free-request allowance exhausted.",
        "reset_at":reset, "paid_continuation":false,
        "fix":"Wait until reset_at, then poll the retained run. MCP cannot approve paid continuation; only a separately reviewed operator quote can authorize it.",
        "options":[{"action":"wait_until", "at":reset}, {"action":"cancel", "tool":"squad_contest_cancel"}]})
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
    fn chunk_boundaries_preserve_retained_bytes_and_offsets() {
        let backend = Backend::new(Err("fixture".into()), false);
        let make = |pad| {
            rmcp::model::CallToolResult::structured(
                json!({"a":format!("{}xBearer example!{}","p".repeat(pad),"p".repeat(150000))}),
            )
        };
        let initial = serde_json::to_string(&make(0)).unwrap();
        let at = initial.find("Bearer example").unwrap();
        let original = make((4096 - at % 4096) % 4096);
        let mut clean = original.structured_content.clone().unwrap();
        scrub_output(&mut clean, None);
        let expected = serde_json::to_vec(&rmcp::model::CallToolResult::structured(clean)).unwrap();
        let marker = backend.redact_result(original).structured_content.unwrap();
        let mut offset = 0;
        let mut joined = Vec::new();
        loop {
            let chunk = backend
                .read_response(super::super::types::ReadResultArgs {
                    result_id: marker["result_id"].as_str().unwrap().into(),
                    offset,
                })
                .structured_content
                .unwrap();
            let data = chunk["data"].as_str().unwrap();
            assert_eq!(
                chunk["next_offset"].as_u64().unwrap(),
                offset + data.len() as u64
            );
            joined.extend_from_slice(data.as_bytes());
            offset = chunk["next_offset"].as_u64().unwrap();
            if chunk["done"] == true {
                break;
            }
        }
        assert_eq!(joined, expected);
    }

    #[tokio::test]
    async fn caller_limits_refuse_before_opening_the_room() {
        let backend = Backend::new(Err("must not open".into()), false);
        for entry_tokens in [1, 8193] {
            let args =
                serde_json::from_value(json!({"prompt":"fixture","entry_tokens":entry_tokens}))
                    .unwrap();
            assert_eq!(
                backend.start_tournament(args).await.unwrap_err().code,
                ErrorCode::INVALID_COMMAND
            );
        }
        assert_eq!(
            backend
                .list_runs_page(super::super::types::ListArgs {
                    history_seq: Some(-1)
                })
                .await
                .unwrap_err()
                .code,
            ErrorCode::INVALID_COMMAND
        );
    }

    #[test]
    fn shape_masking_also_applies_without_config_and_to_both_mirrors() {
        let backend = Backend::new(Err("fixture".into()), false);
        let other_key = format!("sk-or-v1-{}", "b".repeat(64));
        let bearer = format!("Bearer {}", "q".repeat(48));
        let home = "/Users/synthetic/private/plan.md";
        let original =
            rmcp::model::CallToolResult::structured(json!({&other_key: [other_key, bearer, home]}));
        let output = backend.redact_result(original);
        let structured = output.structured_content.as_ref().unwrap();
        let text: Value =
            serde_json::from_str(output.content[0].as_text().unwrap().text.as_str()).unwrap();
        assert_eq!(&text, structured);
        let bytes = serde_json::to_string(&output).unwrap();
        for secret in [other_key.as_str(), bearer.as_str(), home] {
            assert!(!bytes.contains(secret), "output retained {secret}");
        }
        assert!(bytes.contains("[REDACTED]"));
        assert!(bytes.contains("~/private/plan.md"));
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
    fn both_mcp_mirrors_and_chunk_snapshots_scrub_decoded_terminal_material() {
        fn inspect(value: &Value, key: &str) {
            match value {
                Value::String(s) => assert!(!squad_tui::markdown::sanitize(s).contains(key)),
                Value::Array(a) => a.iter().for_each(|v| inspect(v, key)),
                Value::Object(o) => {
                    for (k, v) in o {
                        assert!(!squad_tui::markdown::sanitize(k).contains(key));
                        inspect(v, key);
                    }
                }
                _ => {}
            }
        }
        fn mirrors(result: rmcp::model::CallToolResult, key: &str) {
            let wire = serde_json::to_value(result).unwrap();
            inspect(&wire["structuredContent"], key);
            let decoded: Value =
                serde_json::from_str(wire["content"][0]["text"].as_str().unwrap()).unwrap();
            inspect(&decoded, key);
        }
        let synthetic = format!("sk-or-v1-{}", "d".repeat(64));
        let key = synthetic.as_str();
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

        for separator in ["\0", "\x1b[31m"] {
            let split = format!("s{separator}{}", &key[1..]);
            for padding in [0, 150000] {
                let answer = rmcp::model::CallToolResult::structured(
                    json!({(split.clone()): split, "padding":"x".repeat(padding)}),
                );
                let output = backend.redact_result(answer);
                if output.structured_content.as_ref().unwrap()["truncated"] == true {
                    let id = output.structured_content.unwrap()["result_id"]
                        .as_str()
                        .unwrap()
                        .to_owned();
                    let mut offset = 0;
                    let mut joined = String::new();
                    loop {
                        let chunk = backend
                            .read_response(super::super::types::ReadResultArgs {
                                result_id: id.clone(),
                                offset,
                            })
                            .structured_content
                            .unwrap();
                        joined.push_str(chunk["data"].as_str().unwrap());
                        if chunk["done"] == true {
                            break;
                        }
                        offset = chunk["next_offset"].as_u64().unwrap();
                    }
                    mirrors(serde_json::from_str(&joined).unwrap(), key);
                } else {
                    mirrors(output, key);
                }
            }
        }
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
    fn tournament_jury_is_separate_from_question_text() {
        let mut args = StartArgs {
            entry_tokens: None,
            prompt: "Compare @peers and $tournament literally".into(),
            participants: None,
            jury: Some("peers".into()),
            request_id: None,
            confirm: false,
            max_usd: None,
        };
        assert_eq!(
            tournament_command(&args).unwrap(),
            "@all $tournament Compare \\@peers and \\$tournament literally @peers"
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

#[cfg(test)]
mod quota_tests {
    use super::*;
    #[test]
    fn quota_wait_is_actionable_without_authorizing_paid_work() {
        let reset = chrono::DateTime::from_timestamp(2000000000, 0).unwrap();
        let mut value = json!({"runs":[
            {"runId":"retained", "status":"running", "work":{"queued":2,"running":0}},
            {"runId":"done", "status":"complete", "work":{"queued":0,"running":0}}
        ]});
        annotate_quota(&mut value, Some(reset));
        let blocked = &value["runs"][0];
        assert_eq!(blocked["status"], "blocked_by_free_quota");
        assert_eq!(blocked["freeQuota"]["code"], "FREE_QUOTA_EXHAUSTED");
        assert_eq!(blocked["freeQuota"]["reset_at"], json!(reset));
        assert_eq!(blocked["freeQuota"]["paid_continuation"], false);
        assert_eq!(
            blocked["freeQuota"]["next_call"]["name"],
            "squad_contest_status"
        );
        assert_eq!(value["runs"][1]["status"], "complete");
        assert!(value["runs"][1].get("freeQuota").is_none());
    }
}
