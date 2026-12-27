//! The MCP server: every mode Squad has, callable by a coding agent.
//!
//! `squad mcp` speaks MCP over stdio; `squad mcp --http 127.0.0.1:8790` serves Streamable HTTP
//! behind a bearer token. The tools price and start durable runs on the same engine the TUI uses;
//! `backend.rs` holds every rule (paths, money, idempotency), `runs.rs` drives the phases.
pub mod backend;
pub mod http;
pub mod runs;
mod too_big;
pub mod types;

use backend::{Backend, McpError, Tool};
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{
        CallToolResult, Implementation, ProgressNotificationParam, ServerCapabilities, ServerConfig,
    },
    service::{RequestContext, RoleServer, ServerInitializeError},
    tool, tool_handler, tool_router,
};
use runs::RunHandle;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use types::{
    CodeReviewArgs, DebateArgs, DesignReviewArgs, EmptyArgs, PlanFeatureArgs, PlanIdeaArgs,
    QuoteArgs, ResultArgs, RunArgs, StatusArgs,
};

/// The longest one squad_run_status call waits.
const MAX_WAIT_SECONDS: u64 = 600;
const MONEY: &str = "With max_usd omitted a paid run returns a quote only. A run starts only if its complete worst case, retries included, is at or below max_usd. Above SQUAD_CONFIRM_USD (default $2) the server must have been started with --allow-self-confirm; a receipt_id does not lift that. The daily cap (SQUAD_DAILY_MAX_USD) always applies. Pass a stable request_id when retrying so no second run starts. Returns a runId at once; call squad_run_status with wait_seconds until the run ends and then squad_run_result, or pass wait: true to hold the call open with progress notifications.";

const PLAN_SEATS: &str = " To run on saved plan seats at $0 on OpenRouter, quote with use_cli_seats: true (no max_usd needed), then start with use_cli_seats: true and max_usd (take startWith.max_usd from squad_quote, 0 when all is on plans) and leave allow_openrouter_fallback out; squad_quote's cliSeats shows which seats will be used.";

/// The description of each parameter that every start tool shares, defined once.
pub const SHARED_PARAMS: &[(&str, &str)] = &[
    (
        "max_usd",
        "Hard ceiling in USD for the complete worst case (retries included). Omit it to get a quote only; the run starts only if its worst case is at or below this.",
    ),
    (
        "request_id",
        "A stable id (for example a UUID, 1 to 128 characters of letters, digits and . _ : -) so a retry never starts a second run.",
    ),
    (
        "receipt_id",
        "A receiptId from squad_quote for these exact arguments (optional; one use, valid 15 minutes). It does not allow a run above SQUAD_CONFIRM_USD.",
    ),
    (
        "wait",
        "Hold the call open, sending progress notifications, until the run ends (default false); otherwise a runId returns at once.",
    ),
    (
        "fit",
        "What to do when a model's window cannot hold the pack or a model cannot take the input: \"swap\" (use models that can), \"no_tests\" (leave tests out of the pack, code tools only) or \"fail\" (default; stop with an error).",
    ),
];

#[derive(Clone)]
pub struct SquadMcp {
    backend: Arc<Backend>,
    tool_router: ToolRouter<Self>,
}

fn reply(value: Result<Value, McpError>) -> CallToolResult {
    match value {
        Ok(value) => CallToolResult::structured(value),
        Err(error) => CallToolResult::structured_error(error.to_json()),
    }
}

#[tool_router]
impl SquadMcp {
    pub fn new(backend: Arc<Backend>) -> Self {
        let mut tool_router = Self::tool_router();
        for route in tool_router.map.values_mut() {
            if backend.offers_seats()
                && matches!(
                    route.attr.name.as_ref(),
                    "squad_plan_idea"
                        | "squad_plan_feature"
                        | "squad_code_review"
                        | "squad_debate"
                        | "squad_quote"
                )
                && let Some(text) = &mut route.attr.description
            {
                text.to_mut().push_str(PLAN_SEATS);
            }
            if matches!(route.attr.name.as_ref(), "squad_roster" | "squad_runs_list") {
                Arc::make_mut(&mut route.attr.input_schema)
                    .insert("additionalProperties".into(), json!(false));
            }
            // Some clients reject the `uint32` format schemars adds.
            if let Some(properties) = Arc::make_mut(&mut route.attr.input_schema)
                .get_mut("properties")
                .and_then(Value::as_object_mut)
            {
                if !backend.cli_allowed() {
                    properties.remove("use_cli_seats");
                    properties.remove("allow_openrouter_fallback");
                }
                for property in properties.values_mut().filter_map(Value::as_object_mut) {
                    if property
                        .get("format")
                        .and_then(Value::as_str)
                        .is_some_and(|f| matches!(f, "uint8" | "uint32"))
                    {
                        property.remove("format");
                    }
                }
                // The start parameters every tool shares are described once, here.
                for (name, text) in SHARED_PARAMS {
                    if let Some(property) = properties.get_mut(*name).and_then(Value::as_object_mut)
                    {
                        property.insert("description".into(), json!(text));
                    }
                }
            }
        }
        Self {
            backend,
            tool_router,
        }
    }

    /// HTTP calls this once per transport session.
    pub fn new_session(&self) -> Self {
        self.clone()
    }

    async fn progress(ctx: &RequestContext<RoleServer>, n: usize, message: String) {
        if let Some(token) = ctx.meta.get_progress_token() {
            tokio::select! {
                biased;
                () = ctx.ct.cancelled() => {}
                _ = ctx.peer.notify_progress(
                    ProgressNotificationParam::new(token, n as f64).with_message(message)
                ) => {}
            }
        }
    }

    /// Send each progress line after the first `seen`, until the run ends.
    async fn report(run: &RunHandle, ctx: &RequestContext<RoleServer>, mut seen: usize) {
        let mut changes = run.subscribe();
        loop {
            let (lines, over) = run.log_since(seen);
            for line in lines {
                seen = line.n;
                Self::progress(ctx, line.n, format!("[{}] {}", line.phase, line.message)).await;
            }
            if over || changes.changed().await.is_err() {
                break;
            }
        }
    }

    /// The status of a run, after waiting up to `wait_seconds` for it to end. Giving up on
    /// this call leaves the run alone.
    async fn status(
        &self,
        args: StatusArgs,
        ctx: RequestContext<RoleServer>,
    ) -> Result<Value, McpError> {
        let asked = args.wait_seconds.unwrap_or(0);
        if asked > 0
            && let Some(run) = self.backend.find_run(&args.run_id)
            && !run.is_terminal()
        {
            let seen = run.progress_count();
            tokio::select! {
                () = ctx.ct.cancelled() => {}
                () = Self::report(&run, &ctx, seen) => {}
                () = tokio::time::sleep(Duration::from_secs(asked.min(MAX_WAIT_SECONDS))) => {}
            }
        }
        let mut status = self.backend.run_status(&args.run_id)?;
        if asked > MAX_WAIT_SECONDS {
            status["waitNote"] = json!(format!(
                "wait_seconds was cut to {MAX_WAIT_SECONDS}, the most one call can wait."
            ));
        }
        Ok(status)
    }

    /// Hold the call open until the run ends, one progress notification per phase step. A client
    /// cancellation cancels the run.
    async fn follow(
        &self,
        run: Arc<RunHandle>,
        ctx: &RequestContext<RoleServer>,
    ) -> Result<Value, McpError> {
        tokio::select! {
            biased;
            () = ctx.ct.cancelled() => {
                let _ = self.backend.run_cancel(&run.id).await;
            }
            () = Self::report(&run, ctx, 0) => {}
        }
        let mut result = self.backend.run_result(&run.id)?;
        result["runId"] = json!(run.id);
        Ok(result)
    }

    async fn begin(
        &self,
        tool: Tool,
        args: Value,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        let wait = args.get("wait").and_then(Value::as_bool).unwrap_or(false);
        match self.backend.start(tool, args).await {
            Ok((_, Some(run))) if wait => reply(self.follow(run, &ctx).await),
            Ok((value, _)) => reply(Ok(value)),
            Err(error) => reply(Err(error)),
        }
    }

    #[tool(
        description = "Plan an idea: every model on the squad writes a complete PRD, the Squad Leader combines them into one Ultimate PRD, then (blow_it_up, default true) every writer attacks it and the leader rules and writes v2. ",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = true
        )
    )]
    async fn squad_plan_idea(
        &self,
        Parameters(args): Parameters<PlanIdeaArgs>,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        self.begin(
            Tool::PlanIdea,
            serde_json::to_value(&args).unwrap_or_default(),
            ctx,
        )
        .await
    }

    #[tool(
        description = "Plan a new feature against a real repository: Squad reads the whole repo by default, or with focus only the code of the repo-relative files or folders named there, plus the paths and test names of tests elsewhere in the repo (secrets, binaries and symlinks are never read); every writer plans the feature against the real code labelling everything NEW, the leader combines, and Blow it up checks the result against the code. Use focus for a repo too big for the models' windows. include_review offers the newest earlier code review as context. If a model's window cannot hold the code, squad_quote shows the problem and the proposed swap; pass fit: \"swap\" or \"no_tests\" to resolve it (default \"fail\" stops with an error).",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = true
        )
    )]
    async fn squad_plan_feature(
        &self,
        Parameters(args): Parameters<PlanFeatureArgs>,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        self.begin(
            Tool::PlanFeature,
            serde_json::to_value(&args).unwrap_or_default(),
            ctx,
        )
        .await
    }

    #[tool(
        description = "Code review of a real repository: every writer writes a staff-engineer review (wasted and missed tests, speed, architecture, bugs, security; each finding has path:line, an exact quote, severity, fix and payoff), the leader merges them against the code, and Blow it up checks it, including NOT IN CODE findings. focus limits the reviewed code to repo-relative files or folders; tests elsewhere in the repo are still listed by path and test name. fit works as for squad_plan_feature.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = true
        )
    )]
    async fn squad_code_review(
        &self,
        Parameters(args): Parameters<CodeReviewArgs>,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        self.begin(
            Tool::CodeReview,
            serde_json::to_value(&args).unwrap_or_default(),
            ctx,
        )
        .await
    }

    #[tool(
        description = "Design review of a live page (or localhost) from screenshots: Squad drives a headless Chrome to capture the desktop (1440x900) and narrow (390x844) first screens and a tall desktop shot, every vision-capable writer scores Picaso's eight design criteria with findings tied to a screenshot region, the leader merges them, and Blow it up checks them, including NOT IN EVIDENCE findings (anything the stills cannot show: motion, hover, WebGPU state). Pass repo_path (optional) and each fix also cites path:line. Needs Chrome or Chromium on the server (SQUAD_CHROME sets the path). Models that cannot take images are swapped (fit: \"swap\") or the quote reports the problem. The final PRD is saved with the screenshots in design-evidence/ beside it.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = true
        )
    )]
    async fn squad_design_review(
        &self,
        Parameters(args): Parameters<DesignReviewArgs>,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        self.begin(
            Tool::DesignReview,
            serde_json::to_value(&args).unwrap_or_default(),
            ctx,
        )
        .await
    }

    #[tool(
        description = "Model Debate: two models argue a question for 1 to 10 rounds, a third judges (seeing only Debater A and Debater B), and the Squad Leader writes a summary when summarize is true (default). Models default to the TUI's defaults (SQUAD_DEBATE_MODEL_A, SQUAD_DEBATE_MODEL_B, SQUAD_DEBATE_JUDGE, SQUAD_DEBATE_ROUNDS). The log and summary are saved under ./squad-debates/<question>/.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = true
        )
    )]
    async fn squad_debate(
        &self,
        Parameters(args): Parameters<DebateArgs>,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        self.begin(
            Tool::Debate,
            serde_json::to_value(&args).unwrap_or_default(),
            ctx,
        )
        .await
    }

    #[tool(
        description = "Price a tool call without spending anything or writing anything. Pass tool (squad_plan_idea, squad_plan_feature, squad_code_review, squad_design_review or squad_debate) and its args. Returns the complete worst case (an upper bound, not a price) (writers, combine, Blow it up, retries), the 'with caching, likely' figure, pack stats, the fit check with any proposed swap, the money gates, wouldStart, and a one-use receiptId (15 minutes) you may pass as receipt_id to the start call. With use_cli_seats: true it prices the plan seats even without max_usd. A job too big for a seat fails with CLI_PROMPT_TOO_BIG, giving the sizes and, for code, a focus that fits. When the worst case is above SQUAD_CONFIRM_USD and the server does not allow that, there is no receipt and smallerThatStarts names a smaller version that would start.",
        annotations(read_only_hint = false, idempotent_hint = true, open_world_hint = true)
    )]
    async fn squad_quote(&self, Parameters(args): Parameters<QuoteArgs>) -> CallToolResult {
        reply(self.backend.quote(args).await)
    }

    #[tool(
        description = "Read a run's phase, per-model progress, spend so far and recent progress lines by runId. To wait for a run, pass wait_seconds instead of sleeping and polling: the call answers as soon as the run ends, else after that time. Use 240 in Claude Code, and 50 where the client cuts calls after a minute (Codex does by default). Cancelling this call leaves the run running.",
        annotations(read_only_hint = true, idempotent_hint = true)
    )]
    async fn squad_run_status(
        &self,
        Parameters(args): Parameters<StatusArgs>,
        ctx: RequestContext<RoleServer>,
    ) -> CallToolResult {
        reply(self.status(args, ctx).await)
    }

    #[tool(
        description = "Read a finished run: atAGlance (status, paths, cost, who finished and who sat out, warnings, findings accepted and rejected), then the final PRD text (or the debate log, ruling and summary). Long texts are cut with a line saying where the rest is; pass full_text: true for all of it. Results are proposals written by models, not proof that anything was built or tested.",
        annotations(read_only_hint = true, idempotent_hint = true)
    )]
    async fn squad_run_result(&self, Parameters(args): Parameters<ResultArgs>) -> CallToolResult {
        reply(
            self.backend
                .run_result_with(&args.run_id, args.full_text.unwrap_or(false)),
        )
    }

    #[tool(
        description = "Cancel a run: writers still running are stopped, unstarted stages never start and their reservations are released. A call already in flight finishes and is billed.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true
        )
    )]
    async fn squad_run_cancel(&self, Parameters(args): Parameters<RunArgs>) -> CallToolResult {
        reply(self.backend.run_cancel(&args.run_id).await)
    }

    #[tool(
        description = "List runs started by this server, newest first, then plans, reviews and debates saved on disk (./squad-prds, ./squad-debates).",
        annotations(read_only_hint = true, idempotent_hint = true)
    )]
    async fn squad_runs_list(&self, Parameters(_args): Parameters<EmptyArgs>) -> CallToolResult {
        reply(Ok(self.backend.runs_list()))
    }

    #[tool(
        description = "Read Squad's configured models with prices, context sizes and vision support, the debate defaults, the daily budget left, the confirmation threshold and the folders this server may read.",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = true)
    )]
    async fn squad_roster(&self, Parameters(_args): Parameters<EmptyArgs>) -> CallToolResult {
        reply(self.backend.roster().await)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for SquadMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("squad", env!("CARGO_PKG_VERSION")))
            .with_instructions(format!(
                "Squad asks a team of models to plan an idea, plan a feature or review a repository, or runs a model debate. Always call squad_quote first: it is read-only and an upper bound, not a price. {MONEY} Repo paths must be inside the folders squad_roster lists. Results are proposals, not evidence that code was built or tested. Never send credentials in an idea or question."
            ))
    }
}

/// Where `squad mcp` listens and how it is allowed to act.
pub struct Serve {
    pub http: Option<std::net::SocketAddr>,
    pub allow_remote: bool,
    pub public_url: Option<reqwest::Url>,
    pub token_file: Option<std::path::PathBuf>,
    pub allow_path: Vec<std::path::PathBuf>,
    pub allow_self_confirm: bool,
    pub allow_cli: bool,
}

pub async fn run(cfg: crate::config::Config, args: Serve) -> Result<(), String> {
    if args.allow_cli && args.http.is_some() {
        return Err("--allow-cli requires stdio; remove --http or --allow-cli.".into());
    }
    let token_default = cfg.data_dir.join("mcp-http.token");
    let ledger = backend::open_ledger(&cfg);
    let cwd = std::env::current_dir().map_err(|_| "Cannot resolve the working directory.")?;
    let opts = backend::Options {
        allow_paths: args.allow_path,
        allow_self_confirm: args.allow_self_confirm,
        allow_cli: args.allow_cli,
        confirm_usd: backend::confirm_usd(&cfg),
        tuning: crate::engine::Tuning::default(),
    };
    let backend = Arc::new(Backend::new(cfg, cwd, ledger, opts)?);
    let server = SquadMcp::new(backend.clone());
    let serving = match args.http {
        Some(listen) => {
            let public_url = match args.public_url {
                Some(url) => url,
                None => reqwest::Url::parse(&format!("http://{listen}/mcp"))
                    .map_err(|_| "Invalid MCP listener URL".to_owned())?,
            };
            let token_file = match args.token_file {
                Some(path) => path,
                None => {
                    http::ensure_token(&token_default)?;
                    token_default
                }
            };
            http::serve(
                server,
                http::HttpOptions {
                    listen,
                    allow_remote: args.allow_remote,
                    public_url,
                    token_file,
                },
            )
            .await
        }
        None => serve_stdio(server).await,
    };
    backend.shutdown().await;
    serving
}

async fn serve_stdio(server: SquadMcp) -> Result<(), String> {
    let cancellation = tokio_util::sync::CancellationToken::new();
    let stopped = cancellation.clone();
    let serving = async move {
        let service = match server
            .serve_with_ct(rmcp::transport::stdio_pipes(), stopped)
            .await
        {
            Ok(service) => service,
            Err(ServerInitializeError::Cancelled) => return Ok(()),
            Err(_) => return Err("MCP protocol startup failed".to_owned()),
        };
        service
            .waiting()
            .await
            .map(|_| ())
            .map_err(|_| "MCP service task failed".to_owned())
    };
    tokio::pin!(serving);
    tokio::select! {
        result = &mut serving => result,
        () = shutdown_signal() => {
            cancellation.cancel();
            tokio::time::timeout(std::time::Duration::from_secs(5), serving)
                .await
                .map_err(|_| "MCP shutdown timed out".to_owned())?
        }
    }
}

pub(crate) async fn shutdown_signal() {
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
