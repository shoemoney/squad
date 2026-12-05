//! Built-in MCP adapter. The core room owns execution, persistence and billing.
pub mod backend;
pub mod http;
mod tasks;
pub mod types;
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
    backend: Arc<Backend>,
    tasks: Arc<tasks::Tasks>,
    tool_router: ToolRouter<Self>,
}

fn result(value: Result<Value, BackendError>) -> CallToolResult {
    match value {
        Ok(value) => CallToolResult::structured(value),
        Err(error) => {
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
            backend,
            tasks: Arc::default(),
            tool_router,
        }
    }

    /// HTTP calls this once per transport session; clones within that session share tasks.
    pub fn new_session(&self) -> Self {
        Self {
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
        self.backend.redact_result(response)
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
        let response = match workers
            .spawn(async move { backend.mode(name, args, ctx).await })
            .await
        {
            Ok(Ok(value)) => CallToolResult::structured(value),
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
        description = "List reasons a plan will fail, revise it in full, then attack again. Default 3 attack rounds per half, 1 to 5. Uses the terminal contest engine. Returns structured findings/plan, cost, warnings and report_path. With max_usd omitted only verified free members and any required free judge may run; paid or unknown pricing requires max_usd. The complete worst-case cost must fit max_usd. Above SQUAD_CONFIRM_USD (default $2), direct dispatch requires the server flag --allow-self-confirm. The daily cap always applies. Progress is emitted with progressToken; cancellation releases unstarted reservations. Pass a previous report_path as path to chain reviews.",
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
        description = "Attack a plan, challenge the attacks and return ranked surviving findings. Uses the terminal contest engine. Returns structured findings/plan, cost, warnings and report_path. With max_usd omitted only verified free members and any required free judge may run; paid or unknown pricing requires max_usd. The complete worst-case cost must fit max_usd. Above SQUAD_CONFIRM_USD (default $2), direct dispatch requires the server flag --allow-self-confirm. The daily cap always applies. Progress is emitted with progressToken; cancellation releases unstarted reservations. Pass a previous report_path as path to chain reviews.",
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
        description = "Run a peer-voted elimination tournament on a brief or plan. Omit members for the first four eligible entrants, or list the full desired field. Entrants vote each round; rounds follow entrant count; the configured judge can break ties. Uses the terminal contest engine. Returns structured findings/plan, cost, warnings and report_path. With max_usd omitted only verified free members and any required free judge may run; paid or unknown pricing requires max_usd. The complete worst-case cost must fit max_usd. Above SQUAD_CONFIRM_USD (default $2), direct dispatch requires the server flag --allow-self-confirm. The daily cap always applies. Progress is emitted with progressToken; cancellation releases unstarted reservations. Pass a previous report_path as path to chain reviews.",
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
        description = "Cross-examine the supplied plan. The first selected member leads and revises it; the rest ask questions. Default 3 rounds, 1 to 10. Uses the terminal contest engine. Returns structured findings/plan, cost, warnings and report_path. With max_usd omitted only verified free members and any required free judge may run; paid or unknown pricing requires max_usd. The complete worst-case cost must fit max_usd. Above SQUAD_CONFIRM_USD (default $2), direct dispatch requires the server flag --allow-self-confirm. The daily cap always applies. Progress is emitted with progressToken; cancellation releases unstarted reservations. Pass a previous report_path as path to chain reviews.",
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
        description = "Use a supplied plan as a design brief: independent drafts, peer critique, fusion and selection of a champion plan. Uses the terminal contest engine. Returns structured findings/plan, cost, warnings and report_path. With max_usd omitted only verified free members and any required free judge may run; paid or unknown pricing requires max_usd. The complete worst-case cost must fit max_usd. Above SQUAD_CONFIRM_USD (default $2), direct dispatch requires the server flag --allow-self-confirm. The daily cap always applies. Progress is emitted with progressToken; cancellation releases unstarted reservations. Pass a previous report_path as path to chain reviews.",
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
        description = "Ask one question to chosen members, or omit participants for the full roster. Returns each member's reply without judging or elimination. Returns a durable runId; use squad_contest_confirm, status, result and cancel with that ID. The ordinary SQUAD_CONFIRM_USD threshold (default $2), --allow-self-confirm policy and hard daily budget apply. Reuse request_id for retries. Calls reserve their complete bounded costs before starting; a run can stop at the daily cap.",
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
        description = "Start a multi-model elimination tournament. jury is peers (default, participants judging with an honorary judge only if needed) or judge (single judge). For a brief, such as selecting the best comprehensive product/build plan. Omit participants for the first four available roster members, pass [@all] for everyone, or list member nicknames. Returns a runId immediately; poll status and retrieve result separately. Paid work can start automatically when its worst-case cost is within SQUAD_DEBATE_CONFIRM_USD (default $2). Above the limit, approve the exact quote separately. Supply max_usd to get a read-only quote with the exact maximum and a receiptId to approve separately. SQUAD_DAILY_MAX_USD (default $150 per day) always applies. The threshold path returns expected estimatedUsd, initial reservedUsd and separately labelled worstCaseUsd even for automatic starts. Reservations grow before bounded calls and work can stop at the daily cap. Supply a stable request_id UUID when retrying to avoid duplicate runs.",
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
        description = "Approve or decline the cost preview of a pending question or tournament. Use its runId and confirm=true to begin paid model calls (requires --allow-self-confirm), or false to decline. For a max_usd quote, also pass its receiptId as receipt_id. Ordinary questions use SQUAD_CONFIRM_USD; tournaments use SQUAD_DEBATE_CONFIRM_USD (both default to $2). SQUAD_DAILY_MAX_USD (default $150 per day) always applies.",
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
    ) -> CallToolResult {
        self.result(self.backend.confirm(args).await).await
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
        description = "List durable question and tournament run IDs and compact progress from the configured room, including runs recovered after a server restart.",
        annotations(read_only_hint = true, idempotent_hint = true)
    )]
    async fn squad_contests_list(
        &self,
        Parameters(_args): Parameters<types::EmptyArgs>,
    ) -> CallToolResult {
        self.result(self.backend.list_runs().await).await
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for SquadMcp {
    async fn call_tool(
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

    async fn get_task(
        &self,
        request: GetTaskParams,
        _: RequestContext<RoleServer>,
    ) -> Result<GetTaskResult, rmcp::ErrorData> {
        Ok(GetTaskResult::new(self.tasks.get_task(&request.task_id)?))
    }
    async fn update_task(
        &self,
        request: UpdateTaskParams,
        _: RequestContext<RoleServer>,
    ) -> Result<(), rmcp::ErrorData> {
        self.tasks
            .update_task(&request.task_id, request.input_responses)
    }
    async fn cancel_task(
        &self,
        request: CancelTaskParams,
        _: RequestContext<RoleServer>,
    ) -> Result<(), rmcp::ErrorData> {
        self.tasks.cancel_task(&request.task_id)
    }

    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().enable_tasks().build())
            .with_server_info(Implementation::new("squad", env!("CARGO_PKG_VERSION")))
            .with_instructions("Use the five direct review tools to attack plans, cross-examine and revise them, or select a peer-voted champion. Supply subject or a confined file path. Omit max_usd for verified free models only; paid or unknown-price rosters require an explicit max_usd ceiling covering worst-case retries. Direct dispatch above SQUAD_CONFIRM_USD (default $2) requires the server flag --allow-self-confirm. Daily cap always applies. Supply progressToken for progress; tasks-capable clients poll tasks/get. Results include full plans, findings, cost, warnings and report_path for chaining. squad_ask and squad_tournament_start return runId and use threshold-based cost confirmation. Supply max_usd to squad_tournament_start for a read-only, one-use approval receipt. Results are proposals, not evidence that code was built or tested. Never send credentials in a brief.")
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

/// Preserve the caller's decimal lexeme before JSON-RPC converts numbers to f64.
fn exact_tournament_amount(message: &[u8]) -> Option<Vec<u8>> {
    use serde::Deserialize;
    use serde_json::value::RawValue;
    #[derive(Deserialize)]
    struct Rpc<'a> {
        method: String,
        #[serde(borrow)]
        params: Params<'a>,
    }
    #[derive(Deserialize)]
    struct Params<'a> {
        name: String,
        #[serde(borrow)]
        arguments: Arguments<'a>,
    }
    #[derive(Deserialize)]
    struct Arguments<'a> {
        #[serde(borrow)]
        max_usd: &'a RawValue,
    }

    let rpc = serde_json::from_slice::<Rpc<'_>>(message).ok()?;
    if rpc.method != "tools/call"
        || !matches!(
            rpc.params.name.as_str(),
            "squad_tournament" | "squad_tournament_start"
        )
    {
        return None;
    }
    let lexeme = rpc.params.arguments.max_usd.get();
    if !lexeme.starts_with(|ch: char| ch.is_ascii_digit() || ch == '-') {
        return None;
    }
    let start = (lexeme.as_ptr() as usize).checked_sub(message.as_ptr() as usize)?;
    let end = start.checked_add(lexeme.len())?;
    if message.get(start..end)? != lexeme.as_bytes() {
        return None;
    }
    let mut text = Vec::with_capacity(message.len() + 2);
    text.extend_from_slice(&message[..start]);
    text.push(b'"');
    text.extend_from_slice(lexeme.as_bytes());
    text.push(b'"');
    text.extend_from_slice(&message[end..]);
    Some(text)
}

async fn serve_stdio(server: SquadMcp) -> Result<(), String> {
    let cancellation = tokio_util::sync::CancellationToken::new();
    let stopped = cancellation.clone();
    let serving = async move {
        use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
        let (input, output) = rmcp::transport::stdio_pipes();
        let (reader, mut writer) = tokio::io::duplex(64 * 1024);
        let mut input = BufReader::new(input);
        let input_stopped = stopped.clone();
        let pump = async move {
            let mut line = Vec::new();
            loop {
                line.clear();
                let mut bounded = (&mut input).take(16 * 1024 * 1024 + 1);
                let bytes = tokio::select! {
                    () = input_stopped.cancelled() => break,
                    result = bounded.read_until(b'\n', &mut line) => result.unwrap_or(0),
                };
                if bytes == 0 {
                    break;
                }
                let rewritten = exact_tournament_amount(&line);
                if writer
                    .write_all(rewritten.as_deref().unwrap_or(&line))
                    .await
                    .is_err()
                {
                    break;
                }
            }
        };
        let pump = tokio::spawn(pump);
        struct AbortOnDrop(tokio::task::JoinHandle<()>);
        impl Drop for AbortOnDrop {
            fn drop(&mut self) {
                self.0.abort();
            }
        }
        let _pump = AbortOnDrop(pump);
        let service = match server.serve_with_ct((reader, output), stopped).await {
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

#[cfg(test)]
mod ping_error_tests {
    #[test]
    fn tournament_transport_preserves_the_decimal_lexeme() {
        let source = br#"{"method":"tools/call","params":{"name":"squad_tournament_start","arguments":{"max_usd":0.000248999999999999999,"prompt":"0.000248999999999999999"}}}"#;
        let rewritten = super::exact_tournament_amount(source).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&rewritten).unwrap();
        assert_eq!(
            value["params"]["arguments"]["max_usd"],
            "0.000248999999999999999"
        );
        assert_eq!(
            value["params"]["arguments"]["prompt"],
            "0.000248999999999999999"
        );
        assert!(super::exact_tournament_amount(br#"{"method":"tools/call","params":{"name":"squad_grill","arguments":{"max_usd":1.0000001}}}"#).is_none());
    }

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
