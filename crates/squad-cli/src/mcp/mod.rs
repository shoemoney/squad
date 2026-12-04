//! Built-in MCP adapter. The core room owns execution, persistence and billing.
pub mod backend;
pub mod http;
mod responses;
mod tasks;
pub mod types;
mod wire;
use rmcp::{
    model::*,
    service::{RequestContext, RoleServer},
    task_manager::TaskExit,
};

use backend::{Backend, BackendError};
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, Implementation, ServerCapabilities, ServerConfig},
    service::ServerInitializeError,
    tool, tool_handler, tool_router,
};
use serde_json::{Value, json};
use squad_protocol::SquadConfig;
use std::sync::Arc;
use types::{AskArgs, ConfirmArgs, RunArgs, StartArgs};

#[derive(Clone)]
pub struct SquadMcp {
    session_owner: String,
    backend: Arc<Backend>,
    tasks: Arc<tasks::Tasks>,
    tool_router: ToolRouter<Self>,
}

async fn await_worker<T>(
    cancellation: tokio_util::sync::CancellationToken,
    worker: tokio::task::JoinHandle<T>,
) -> Result<T, tokio::task::JoinError> {
    let _cancel_on_drop = cancellation.drop_guard();
    worker.await
}

fn result(value: Result<Value, BackendError>) -> CallToolResult {
    match value {
        Ok(value) => CallToolResult::structured(value),
        Err(mut error) => {
            if let Some(value) = error.response.take() {
                return CallToolResult::structured_error(*value);
            }
            if error.code == squad_protocol::ErrorCode::MODEL_CATALOG_UNAVAILABLE {
                return CallToolResult::structured_error(json!({
                    "code":error.code,
                    "message":"Could not reach OpenRouter to load the model list.\nNo review work started. This request started no generation calls and incurred no generation charges; already accepted work may still run.\n1. Recommended: run squad doctor --online to check the connection and model list.\n2. Run squad setup to review configuration.\n3. Disconnect; keep existing work.",
                    "fix":"Run squad doctor --online; use squad setup to review configuration, or disconnect.",
                    "options":[
                        {"key":"1","label":"Recommended: check the connection and model list","selected":true,"action":"diagnose","command":"squad doctor --online"},
                        {"key":"2","label":"Review configuration","selected":false,"action":"setup","command":"squad setup"},
                        {"key":"3","label":"Disconnect","selected":false,"action":"disconnect"}
                    ]
                }));
            }
            let recovery = error
                .recovery
                .clone()
                .or_else(|| squad_core::router::error(error.code, error.message.clone()).recovery)
                .unwrap_or_else(squad_tui::help::recovery::fallback_decision);
            if error.message.starts_with(backend::ALIAS_PIN_REQUIRED) {
                return CallToolResult::structured_error(
                    json!({"code":error.code,"message":error.message,"fix":"Run squad catalog, pin explicit model IDs and restart the server.","options":backend::modes::alias_options()}),
                );
            }
            if let Ok(report) = serde_json::from_str::<squad_core::ping::PingReport>(&error.message)
            {
                return CallToolResult::structured_error(
                    json!({"code":error.code,"message":"Model ping check failed. Run squad doctor or squad setup in a terminal.","fix":squad_tui::help::mcp::repair("Model ping check failed. Run squad doctor or squad setup in a terminal."),"models":report.models,"freeModelsNotice":report.notice,"recovery":recovery}),
                );
            }
            let message = squad_tui::markdown::sanitize(&crate::explain::human(
                error.code,
                &error.message,
                "squad mcp",
            ));
            let fix = message
                .lines()
                .find_map(|line| line.strip_prefix("Fix: "))
                .map(str::to_owned)
                .unwrap_or_else(|| crate::explain::fix(error.code));
            CallToolResult::structured_error(json!({
                "code": error.code, "message": squad_tui::markdown::sanitize(&crate::explain::scrub(&error.message)), "fix": fix, "recovery": recovery,
            }))
        }
    }
}

#[tool_router]
impl SquadMcp {
    pub fn new(backend: Arc<Backend>) -> Self {
        backend.disable_startup_pings();
        let mut tool_router = Self::tool_router();
        for route in tool_router.map.values_mut() {
            if matches!(
                route.attr.name.as_ref(),
                "squad_roster" | "squad_contests_list"
            ) {
                Arc::make_mut(&mut route.attr.input_schema)
                    .insert("additionalProperties".into(), json!(false));
            }
            if let Some(properties) = Arc::make_mut(&mut route.attr.input_schema)
                .get_mut("properties")
                .and_then(Value::as_object_mut)
            {
                for property in properties.values_mut().filter_map(Value::as_object_mut) {
                    if property
                        .get("format")
                        .and_then(Value::as_str)
                        .is_some_and(|f| matches!(f, "uint8" | "uint32"))
                    {
                        property.remove("format");
                    }
                }
            }
            let direct = matches!(
                route.attr.name.as_ref(),
                "squad_negative_nancy"
                    | "squad_blow_it_up"
                    | "squad_tournament"
                    | "squad_grill"
                    | "squad_forge"
            );
            if direct {
                let schema = Arc::make_mut(&mut route.attr.input_schema);
                schema.insert("oneOf".into(), json!([
                    {"required":["subject"],"properties":{"subject":{"type":"string","minLength":1,"maxLength":1048576},"path":{"type":"null"}}},
                    {"required":["path"],"properties":{"path":{"type":"string","minLength":1},"subject":{"type":"null"}}}
                ]));
                if !matches!(
                    route.attr.name.as_ref(),
                    "squad_negative_nancy" | "squad_grill"
                ) {
                    schema["properties"]["rounds"] = json!({"type":"null","description":"Omit: this mode determines its own steps."});
                }
            }
            let mut output_schema = types::output_schema(direct);
            output_schema.insert("properties".into(), json!({
                "billingNotices": {
                    "type":"array", "description":"Persisted estimate and over-limit correction warnings from this session, including recovery choices; present on success and tool errors.",
                    "items":{"type":"object","required":["code","text"],"properties":{
                        "code":{"type":"string"},"text":{"type":"string"},
                        "eventId":{"type":"string"},"acceptedAt":{"type":"string"}
                    }}
                }
            }));
            route.attr.output_schema = Some(Arc::new(output_schema));
        }
        Self {
            session_owner: uuid::Uuid::new_v4().to_string(),
            backend,
            tasks: Arc::default(),
            tool_router,
        }
    }

    /// HTTP calls this once per transport session; clones within that session share tasks.
    pub fn new_session(&self) -> Self {
        Self {
            session_owner: uuid::Uuid::new_v4().to_string(),
            tasks: Arc::default(),
            ..self.clone()
        }
    }

    async fn finish_result(&self, response: CallToolResult) -> CallToolResult {
        let mut value = response.structured_content.unwrap_or_else(|| json!({}));
        value["billingNotices"] = json!(self.backend.billing_notices().await);
        let response = if response.is_error == Some(true) {
            CallToolResult::structured_error(value)
        } else {
            CallToolResult::structured(value)
        };
        self.backend
            .redact_result_for(&self.session_owner, response)
    }

    async fn result(&self, value: Result<Value, BackendError>) -> CallToolResult {
        let value = match value {
            Ok(mut value) => {
                if let Some(checks) = self.backend.startup_checks().await {
                    value["droppedMembers"] = json!(
                        checks
                            .models
                            .iter()
                            .filter(|m| !m.ok && !m.detail.starts_with("rate limited"))
                            .collect::<Vec<_>>()
                    );
                    value["modelChecks"] = json!(checks);
                }
                if let Err(error) = self.backend.annotate_quotas(&mut value).await {
                    return self
                        .backend
                        .redact_result_for(&self.session_owner, result(Err(error)));
                }
                Ok(value)
            }
            error => error,
        };
        self.finish_result(result(value)).await
    }
    async fn run_mode(
        &self,
        name: &'static str,
        args: types::ModeArgs,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        let backend = self.backend.clone();
        // A protocol cancellation may drop the request future. Keep cleanup alive until core has stopped the contest.
        let recovery_args = args.clone();
        let workers = backend.mode_workers.clone();
        let cancellation = ctx.ct.clone();
        let worker = workers.spawn(async move { backend.mode(name, args, ctx).await });
        let response = match await_worker(cancellation, worker).await {
            Ok(Ok(value)) if value["code"] == "FREE_QUOTA_EXHAUSTED" => {
                CallToolResult::structured_error(value)
            }
            Ok(Ok(mut value)) => {
                if value["status"] != "pending_confirmation" {
                    direct_recovery_notice(&mut value);
                }
                CallToolResult::structured(value)
            }
            Ok(Err(error))
                if error.response.is_some()
                    || error.code == squad_protocol::ErrorCode::MODEL_CATALOG_UNAVAILABLE =>
            {
                result(Err(error))
            }
            Ok(Err(error)) => {
                let fix = if error.message.starts_with(backend::ALIAS_PIN_REQUIRED) {
                    None
                } else {
                    squad_tui::help::mcp::repair(&error.message)
                        .or_else(|| backend::modes::fix(error.code))
                };
                let options = if error.message.starts_with(backend::ALIAS_PIN_REQUIRED) {
                    backend::modes::alias_options()
                } else {
                    backend::modes::options(name, &recovery_args, Some(error.code))
                };
                let response = result(Err(error));
                let mut value = response.structured_content.unwrap_or_default();
                value["options"] = options.clone();
                if let Some(fix) = fix {
                    value["fix"] = json!(fix);
                }
                CallToolResult::structured_error(value)
            }
            Err(_) => CallToolResult::structured_error(
                json!({"code":"INTERNAL_ERROR","message":"Contest worker stopped unexpectedly","fix":squad_tui::help::mcp::repair("Contest worker stopped unexpectedly"),"options":backend::modes::options(name,&recovery_args,None)}),
            ),
        };
        self.finish_result(response).await
    }

    #[tool(
        description = "List reasons a plan will fail, revise it in full, then attack again. Default 3 attack rounds per half, 1 to 5. Uses the terminal contest engine. Returns structured findings/plan, cost, warnings and report_path. Omit max_usd to run with verified free members and any required free judge. Supplying max_usd requests an exact quote without generation. Approve it separately using its returned receipt. The daily cap applies. Progress is emitted with progressToken; cancellation releases unstarted reservations. Pass a previous report_path as path to chain reviews. Full direct results cannot be recovered through MCP after task expiry or restart; save the answer and report_path now. Repeating this tool starts new work.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = true
        )
    )]
    async fn squad_negative_nancy(
        &self,
        Parameters(args): Parameters<types::ModeArgs>,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        self.run_mode("squad_negative_nancy", args, ctx).await
    }

    #[tool(
        description = "Attack a plan, challenge the attacks and return ranked surviving findings. Uses the terminal contest engine. Returns structured findings/plan, cost, warnings and report_path. Omit max_usd to run with verified free members and any required free judge. Supplying max_usd requests an exact quote without generation. Approve it separately using its returned receipt. The daily cap applies. Progress is emitted with progressToken; cancellation releases unstarted reservations. Pass a previous report_path as path to chain reviews. Full direct results cannot be recovered through MCP after task expiry or restart; save the answer and report_path now. Repeating this tool starts new work.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = true
        )
    )]
    async fn squad_blow_it_up(
        &self,
        Parameters(args): Parameters<types::ModeArgs>,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        self.run_mode("squad_blow_it_up", args, ctx).await
    }

    #[tool(
        description = "Run a peer-voted elimination tournament on a brief or plan. Entrants vote each round; rounds follow entrant count; the configured judge can break ties. Uses the terminal contest engine. Returns structured findings/plan, cost, warnings and report_path. Omit max_usd to run with verified free members and any required free judge. Supplying max_usd requests an exact quote without generation. Approve it separately using its returned receipt. The daily cap applies. Progress is emitted with progressToken; cancellation releases unstarted reservations. Pass a previous report_path as path to chain reviews. Full direct results cannot be recovered through MCP after task expiry or restart; save the answer and report_path now. Repeating this tool starts new work.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = true
        )
    )]
    async fn squad_tournament(
        &self,
        Parameters(args): Parameters<types::ModeArgs>,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        self.run_mode("squad_tournament", args, ctx).await
    }

    #[tool(
        description = "Cross-examine the supplied plan. The first selected member leads and revises it; the rest ask questions. Default 3 rounds, 1 to 10. Uses the terminal contest engine. Returns structured findings/plan, cost, warnings and report_path. Omit max_usd to run with verified free members and any required free judge. Supplying max_usd requests an exact quote without generation. Approve it separately using its returned receipt. The daily cap applies. Progress is emitted with progressToken; cancellation releases unstarted reservations. Pass a previous report_path as path to chain reviews. Full direct results cannot be recovered through MCP after task expiry or restart; save the answer and report_path now. Repeating this tool starts new work.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = true
        )
    )]
    async fn squad_grill(
        &self,
        Parameters(args): Parameters<types::GrillArgs>,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        self.run_mode("squad_grill", args.0, ctx).await
    }

    #[tool(
        description = "Use a supplied plan as a design brief: independent drafts, peer critique, fusion and selection of a champion plan. Uses the terminal contest engine. Returns structured findings/plan, cost, warnings and report_path. Omit max_usd to run with verified free members and any required free judge. Supplying max_usd requests an exact quote without generation. Approve it separately using its returned receipt. The daily cap applies. Progress is emitted with progressToken; cancellation releases unstarted reservations. Pass a previous report_path as path to chain reviews. Full direct results cannot be recovered through MCP after task expiry or restart; save the answer and report_path now. Repeating this tool starts new work.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = true
        )
    )]
    async fn squad_forge(
        &self,
        Parameters(args): Parameters<types::ModeArgs>,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        self.run_mode("squad_forge", args, ctx).await
    }

    #[tool(
        description = "Read Squad's configured roster, resolved models and current daily budget. Uses the same configured room as Squad.",
        annotations(read_only_hint = true, idempotent_hint = true)
    )]
    async fn squad_roster(
        &self,
        Parameters(_args): Parameters<types::EmptyArgs>,
    ) -> CallToolResult {
        self.result(self.backend.roster().await).await
    }

    #[tool(
        description = "Ask one question to chosen members, or omit participants for the full roster. Returns each member's reply without judging or elimination. Returns a durable runId; use squad_contest_confirm, status, result and cancel with that ID. Returns its exact quote and next available call before generation. With --allow-self-confirm, the returned squad_contest_confirm call accepts the exact saved quote once. max_usd is an optional hard ceiling for the whole question, rounded down to microdollars. The daily cap also applies. Reuse request_id for retries.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn squad_ask(&self, Parameters(args): Parameters<AskArgs>) -> CallToolResult {
        self.result(self.backend.ask(args).await).await
    }

    #[tool(
        description = "Prepare a multi-model elimination tournament preview. jury is judge (default) or peers (every original entrant votes each round). Omit participants for the full roster. Returns a runId and the exact whole-run quote. This tool does not start generation. Use the returned receipt in a separate confirmation. max_usd is an optional hard ceiling. Supply a stable request_id UUID to replay the preview.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn squad_tournament_start(
        &self,
        Parameters(args): Parameters<StartArgs>,
    ) -> CallToolResult {
        self.result(self.backend.start_tournament(args).await).await
    }

    #[tool(
        description = "Approve a pending question, tournament or direct review with its runId, quote_receipt from the returned preview, and confirm=true (requires --allow-self-confirm). Use confirm=false to decline a pending question or tournament preview. The daily cap still applies.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn squad_contest_confirm(
        &self,
        Parameters(args): Parameters<ConfirmArgs>,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        let backend = self.backend.clone();
        let cancellation = ctx.ct.clone();
        let worker = self
            .backend
            .mode_workers
            .spawn(async move { backend.confirm(args, ctx).await });
        let value = match await_worker(cancellation, worker).await {
            Ok(Ok(mut value)) => {
                if value.get("report_path").is_some() {
                    direct_recovery_notice(&mut value);
                }
                Ok(value)
            }
            Ok(Err(error)) => Err(error),
            Err(_) => Err(BackendError {
                response: None,
                recovery: None,
                code: squad_protocol::ErrorCode::INTERNAL_ERROR,
                message: "The confirmation worker stopped unexpectedly.".into(),
            }),
        };
        self.result(value).await
    }

    #[tool(
        description = "Read compact question or tournament progress, phase, work counts, cost and errors by runId. Long-running tournaments continue between requests.",
        annotations(read_only_hint = true, idempotent_hint = true)
    )]
    async fn squad_contest_status(&self, Parameters(args): Parameters<RunArgs>) -> CallToolResult {
        self.result(self.backend.status(args).await).await
    }

    #[tool(
        description = "Read each member's reply for an ordinary question, or a tournament's winning plan, champion, rankings, placements, actual usage and Markdown export. The report preserves failures and incomplete outcomes; it does not claim that proposed plans were executed.",
        annotations(read_only_hint = true, idempotent_hint = true)
    )]
    async fn squad_contest_result(&self, Parameters(args): Parameters<RunArgs>) -> CallToolResult {
        self.result(self.backend.result(args).await).await
    }

    #[tool(
        description = "Cancel the specified pending or active question or tournament and release its unstarted reservations. Completed provider calls remain billable. Unrelated ordinary work and history are preserved.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true
        )
    )]
    async fn squad_contest_cancel(&self, Parameters(args): Parameters<RunArgs>) -> CallToolResult {
        self.result(self.backend.cancel(args).await).await
    }

    #[tool(
        description = "Read at most 4096 UTF-8 bytes of a retained RESPONSE_TRUNCATED snapshot. Concatenate data in offset order and parse as the original JSON CallToolResult. Use next_offset until done. Issued snapshots last at least five minutes unless the server restarts; capacity refuses new snapshots instead of evicting old ones. Save chunks now. Never starts generation or paid work.",
        annotations(read_only_hint = true, idempotent_hint = true)
    )]
    async fn squad_result_read(
        &self,
        Parameters(args): Parameters<types::ReadResultArgs>,
    ) -> CallToolResult {
        self.backend.read_response_for(&self.session_owner, args)
    }

    #[tool(
        description = "List durable question and tournament history from the configured room, including question replies and runs recovered after a server restart. Oversized history returns RESPONSE_TRUNCATED and a squad_result_read continuation.",
        annotations(read_only_hint = true, idempotent_hint = true)
    )]
    async fn squad_contests_list(
        &self,
        Parameters(args): Parameters<types::ListArgs>,
    ) -> CallToolResult {
        self.result(self.backend.list_runs_page(args).await).await
    }
}

impl SquadMcp {
    fn for_context(&self, context: &RequestContext<RoleServer>) -> Self {
        let mut server = self.clone();
        if let Some(parts) = context.extensions.get::<axum::http::request::Parts>()
            && !parts.headers.contains_key("Mcp-Session-Id")
            && let Some(principal) = parts.extensions.get::<http::AuthenticatedOwner>()
        {
            server.session_owner.clone_from(&principal.owner);
            server.tasks = principal.tasks.clone();
        }
        server
    }
    async fn dispatch_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, rmcp::ErrorData> {
        let is_mode = matches!(
            request.name.as_ref(),
            "squad_negative_nancy"
                | "squad_blow_it_up"
                | "squad_tournament"
                | "squad_grill"
                | "squad_forge"
        );
        if is_mode {
            let decoded = serde_json::from_value::<types::ModeArgs>(Value::Object(
                request.arguments.clone().unwrap_or_default(),
            ));
            if let Err(error) = decoded {
                return Ok(CallToolResponse::Complete(self.finish_result(CallToolResult::structured_error(json!({
                    "code":"INVALID_COMMAND", "message":format!("Invalid review arguments (0 calls started): {error}"), "fix":"Use the documented fields and types, with exactly one subject or path.",
                    "options":[
                        {"label":"Retry with literal plan text", "selected":true,"description":"Uses verified free models only; paid work costs up to a newly chosen ceiling and needs max_usd.","call":{"name":request.name,"arguments":{"subject":"Paste the plan to review here"}}},
                        {"label":"Inspect roster and prices","call":{"name":"squad_roster","arguments":{}}},
                        {"label":"Stop here","action":"Return to caller"}
                    ]
                }))).await));
            }
        }
        if is_mode
            && context
                .meta
                .client_capabilities()
                .is_some_and(|c| c.supports_tasks())
        {
            let server = self.clone();
            let task = self.tasks.spawn(move |task_ctx| {
                Box::pin(async move {
                    let mut ctx = context;
                    // The creating RPC ends immediately; its request token then closes. Tasks have their own lifetime.
                    ctx.ct = tokio_util::sync::CancellationToken::new();
                    let cancellation = ctx.ct.clone();
                    let _cancel_on_drop = cancellation.clone().drop_guard();
                    let future = async {
                        let tcc = rmcp::handler::server::tool::ToolCallContext::new(
                            &server, request, ctx,
                        );
                        server.tool_router.call(tcc).await
                    };
                    tokio::pin!(future);
                    let response = tokio::select! {
                        response = &mut future => response,
                        () = task_ctx.cancelled() => {
                            cancellation.cancel();
                            let _ = future.await;
                            return Err(TaskExit::Cancelled);
                        }
                    }
                    .map_err(|_| TaskExit::Cancelled)?;
                    match response {
                        CallToolResponse::Complete(r) if r.is_error == Some(true) => {
                            Err(TaskExit::Error(rmcp::ErrorData::invalid_params(
                                "The tool task failed. Read data.result for the cause and recovery choices.",
                                Some(json!({"result":r})),
                            )))
                        }
                        CallToolResponse::Complete(r) => Ok(r),
                        _ => Err(TaskExit::Cancelled),
                    }
                })
            })?;
            return Ok(CallToolResponse::Task(CreateTaskResult::new(task)));
        }
        let tcc = rmcp::handler::server::tool::ToolCallContext::new(self, request, context);
        match self.tool_router.call(tcc).await {
            Ok(response) => Ok(response),
            Err(mut error) => {
                let mut data = error.data.take().unwrap_or_else(|| json!({}));
                if !data.is_object() {
                    data = json!({"details":data});
                }
                data["billingNotices"] = json!(self.backend.billing_notices().await);
                error.data = Some(data);
                Err(error)
            }
        }
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for SquadMcp {
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, rmcp::ErrorData> {
        self.for_context(&context)
            .dispatch_tool(request, context)
            .await
    }

    async fn get_task(
        &self,
        request: GetTaskParams,
        context: RequestContext<RoleServer>,
    ) -> Result<GetTaskResult, rmcp::ErrorData> {
        Ok(GetTaskResult::new(
            self.for_context(&context)
                .tasks
                .get_task(&request.task_id)?,
        ))
    }
    async fn update_task(
        &self,
        request: UpdateTaskParams,
        context: RequestContext<RoleServer>,
    ) -> Result<(), rmcp::ErrorData> {
        self.for_context(&context)
            .tasks
            .update_task(&request.task_id, request.input_responses)
    }
    async fn cancel_task(
        &self,
        request: CancelTaskParams,
        context: RequestContext<RoleServer>,
    ) -> Result<(), rmcp::ErrorData> {
        self.for_context(&context)
            .tasks
            .cancel_task(&request.task_id)
    }

    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().enable_tasks().build())
            .with_server_info(Implementation::new("squad", env!("CARGO_PKG_VERSION")))
            .with_instructions("Use the five direct review tools to attack plans, cross-examine and revise them, or select a peer-voted champion. Supply subject or a confined file path. Omit max_usd for verified-free direct reviews; supply a ceiling to get an exact preview for paid work. Daily cap always applies. Supply progressToken for progress; tasks-capable clients poll tasks/get. Results include full plans, findings, cost, warnings and report_path for chaining. squad_ask returns a runId and an exact quote. Use the returned quote receipt to approve. squad_tournament_start returns an exact whole-run quote. Results are proposals, not evidence that code was built or tested. Never send credentials in a brief.")
    }
}

pub async fn run(
    config: Result<SquadConfig, String>,
    args: crate::args::Mcp,
) -> Result<(), String> {
    let generated_token_path = config
        .as_ref()
        .ok()
        .map(|c| c.data_dir.join("mcp-http.token"));
    let backend =
        Arc::new(Backend::new(config, args.allow_self_confirm).with_allow_paths(args.allow_path));
    let server = SquadMcp::new(backend.clone());
    let serving = if let Some(listen) = args.http {
        let public_url = match args.public_url {
            Some(url) => url,
            None => reqwest::Url::parse(&format!("http://{listen}/mcp"))
                .map_err(|_| "Invalid MCP listener URL".to_owned())?,
        };
        let auth = if let Some(path) = args.token_file {
            http::AuthOptions::BearerFile(path)
        } else if args.oauth_issuer.is_some() {
            http::AuthOptions::OAuth(http::OAuthOptions {
                issuer: args
                    .oauth_issuer
                    .ok_or("HTTP requires bearer or OAuth authentication")?,
                audience: args.oauth_audience.ok_or("OAuth requires an audience")?,
                owner_subject: args
                    .oauth_subject
                    .ok_or("OAuth requires the allowed owner subject")?,
            })
        } else {
            let path = generated_token_path.ok_or("HTTP token generation requires valid configuration; pass --token-file or run squad setup")?;
            http::ensure_token(&path)?;
            http::AuthOptions::BearerFile(path)
        };
        http::serve(
            server,
            http::HttpOptions {
                listen,
                allow_remote: args.allow_remote,
                public_url,
                auth,
            },
        )
        .await
    } else {
        serve_stdio(server).await
    };
    let stopped = backend.shutdown().await.map_err(|error| error.message);
    serving.and(stopped)
}

async fn serve_stdio(server: SquadMcp) -> Result<(), String> {
    let cancellation = tokio_util::sync::CancellationToken::new();
    let stopped = cancellation.clone();
    let serving = async move {
        let (reader, writer) = rmcp::transport::stdio_pipes();
        let transport = wire::Guard {
            inner: rmcp::transport::async_rw::AsyncRwTransport::new_server(reader, writer),
            backend: server.backend.clone(),
        };
        let service = match server.serve_with_ct(transport, stopped).await {
            Ok(service) => service,
            Err(ServerInitializeError::Cancelled) => return Ok(()),
            Err(_) => return Err("MCP protocol startup failed".to_owned()),
        };
        service
            .waiting()
            .await
            .map_err(|_| "MCP service task failed".to_owned())?;
        Ok(())
    };
    tokio::pin!(serving);
    tokio::select! {
        result = &mut serving => result,
        () = shutdown_signal() => {
            cancellation.cancel();
            tokio::time::timeout(std::time::Duration::from_secs(5), serving).await
                .map_err(|_| "MCP shutdown timed out".to_owned())?
        }
    }
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        if let Ok(mut terminate) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = terminate.recv() => {} }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

fn direct_recovery_notice(answer: &mut Value) {
    answer["result_recovery"] = json!({
        "durable_mcp":false,"task_retention_seconds":300,"report_path":answer["report_path"],
        "instructions":"Save this complete answer and report_path now. Full direct results cannot be fetched through MCP after task expiry or server restart. A server operator with filesystem access can read the saved report under squad-mcp-reports; MCP-only clients need their own saved copy. Repeating a review starts new potentially paid work and needs fresh authorization."
    });
}

#[cfg(test)]
mod ping_error_tests {
    #[test]
    fn failed_models_are_structured_in_mcp_errors() {
        let report = squad_core::ping::PingReport {
            models: vec![squad_core::ping::PingResult {
                nick: "a".into(),
                model: "fixture/a".into(),
                free: true,
                price_known: true,
                ok: false,
                detail: "rate limited; retry".into(),
                response: None,
                latency_ms: 0,
                cached_age_seconds: None,
                readiness: None,
            }],
            notice: Some(squad_core::ping::FREE_NOTICE.into()),
        };
        let value = serde_json::to_value(super::result(Err(super::backend::BackendError {
            response: None,
            recovery: None,
            code: squad_protocol::ErrorCode::MODEL_UNAVAILABLE,
            message: serde_json::to_string(&report).unwrap(),
        })))
        .unwrap();
        assert_eq!(value["structuredContent"]["models"][0]["nick"], "a");
        assert_eq!(value["structuredContent"]["models"][0]["free"], true);
    }
}

#[cfg(test)]
mod context_recovery_tests {
    #[test]
    fn every_audited_mcp_cause_reaches_the_wire_with_its_specific_repair() {
        for &(cause, expected) in squad_tui::help::mcp::REPAIRS {
            let error = super::backend::BackendError {
                response: None,
                code: squad_protocol::ErrorCode::INTERNAL_ERROR,
                message: cause.into(),
                recovery: None,
            };
            let wire = serde_json::to_value(super::result(Err(error))).unwrap();
            let data = &wire["structuredContent"];
            assert_eq!(data["fix"].as_str(), Some(expected), "{cause}");
            let options = data["recovery"]["options"].as_array().unwrap();
            assert_eq!(
                options
                    .iter()
                    .filter(|option| option["selected"] == true)
                    .count(),
                1,
                "{cause}"
            );
            assert!(options.iter().any(|option| option["action"] == "cancel"));
            assert!(options.iter().all(|option| option["action"] != "submit"));
        }
    }

    #[test]
    fn structured_admission_refusal_preserves_numbers_and_options() {
        let error = super::backend::BackendError {
            response: None,
            code: squad_protocol::ErrorCode::CONTEXT_TOO_LARGE,
            message: "mistralai/mistral-nemo: context 131072; needs up to 158000; over by 26928"
                .into(),
            recovery: squad_core::router::error(
                squad_protocol::ErrorCode::CONTEXT_TOO_LARGE,
                "test",
            )
            .recovery,
        };
        let wire = serde_json::to_value(super::result(Err(error))).unwrap();
        let data = &wire["structuredContent"];
        assert!(data["message"].as_str().unwrap().contains("131072"));
        assert!(
            data["message"]
                .as_str()
                .unwrap()
                .contains("mistralai/mistral-nemo")
        );
        assert_eq!(data["recovery"]["options"][0]["selected"], true);
        assert_eq!(data["recovery"]["options"][1]["action"], "cancel");
    }
}

#[cfg(test)]
mod boundary_tests {
    use super::*;
    #[test]
    fn catalog_failure_has_plain_choices_and_preserves_its_machine_code() {
        for status in [403, 503] {
            let secret = format!("sk-or-v1-{}", "f".repeat(64));
            let error = BackendError {
                response: None,
                recovery: None,
                code: squad_protocol::ErrorCode::MODEL_CATALOG_UNAVAILABLE,
                message: format!("MODEL_RESOLUTION_FAILED catalog: HTTP {status} Bearer {secret}"),
            };
            let answer =
                Backend::new(Err("fixture".into()), false).redact_result(result(Err(error)));
            assert_eq!(answer.is_error, Some(true));
            let value = answer.structured_content.unwrap();
            assert_eq!(value["code"], "MODEL_CATALOG_UNAVAILABLE");
            let text = value["message"].as_str().unwrap();
            assert!(
                text.starts_with("Could not reach OpenRouter to load the model list."),
                "{text}"
            );
            assert!(text.contains("No review work started"), "{text}");
            assert!(text.contains("incurred no generation charges"), "{text}");
            for phrase in [
                "1. Recommended:",
                "squad doctor --online",
                "2.",
                "squad setup",
                "3.",
                "Disconnect",
            ] {
                assert!(text.contains(phrase), "{text}");
            }
            assert!(!value.to_string().contains("MODEL_RESOLUTION_FAILED"));
            assert!(!value.to_string().contains(&secret));
            let choices = value["options"].as_array().unwrap();
            assert_eq!(
                choices
                    .iter()
                    .filter(|choice| choice["selected"] == true)
                    .count(),
                1
            );
            assert_eq!(choices.last().unwrap()["action"], "disconnect");
        }
    }

    #[tokio::test]
    async fn legacy_stored_text_is_scrubbed_at_response_boundary() {
        let root = tempfile::tempdir().unwrap();
        let key = format!("sk-or-v1-{}", "a".repeat(64));
        let config = SquadConfig::load_with_env(
            &squad_protocol::config::LoadOptions {
                env_file: None,
                data_dir: None,
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().join("data"),
            },
            &std::collections::BTreeMap::from([("OPENROUTER_API_KEY".into(), key.clone())]),
        )
        .unwrap();
        let server = SquadMcp::new(Arc::new(Backend::new(Ok(config), false)));
        for value in [
            Ok(
                json!({"markdown": format!("Original brief: {key}"), "rankings": [{"reason": key}]}),
            ),
            Err(BackendError {
                response: None,
                code: squad_protocol::ErrorCode::NOT_READY,
                message: key.clone(),
                recovery: None,
            }),
        ] {
            let wire = serde_json::to_string(&server.result(value).await).unwrap();
            assert!(!wire.contains(&key), "stored credential reached MCP");
            assert!(wire.contains("[REDACTED]"));
        }
    }
}

#[cfg(test)]
mod recovery_limit_tests {
    use super::*;
    #[test]
    fn direct_answer_discloses_recovery_limits_and_preservation() {
        let mut answer = json!({"summary":"Done", "report_path":"/tmp/synthetic-report.md"});
        direct_recovery_notice(&mut answer);
        assert_eq!(answer["result_recovery"]["durable_mcp"], false);
        assert_eq!(answer["result_recovery"]["task_retention_seconds"], 300);
        assert!(
            answer["result_recovery"]["instructions"]
                .as_str()
                .unwrap()
                .contains("Save")
        );
        assert_eq!(
            answer["result_recovery"]["report_path"],
            "/tmp/synthetic-report.md"
        );
    }
}

#[cfg(test)]
mod approval_docs_tests {
    #[test]
    fn question_approval_docs_name_the_programmatic_path() {
        let docs = include_str!("../../../../docs/mcp.md");
        let intro = docs.split("## Local clients over stdio").next().unwrap();
        assert!(intro.contains("Question previews require MCP approval"));
        assert!(!intro.contains("A human must confirm pending estimates in the TUI"));
        assert!(intro.contains("--allow-self-confirm"));
    }
}
