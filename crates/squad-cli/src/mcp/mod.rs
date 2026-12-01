//! Built-in MCP adapter. The core room owns execution, persistence and billing.
pub mod backend;
pub mod http;
pub mod types;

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
    tool_router: ToolRouter<Self>,
}

fn result(value: Result<Value, BackendError>) -> CallToolResult {
    match value {
        Ok(value) => CallToolResult::structured(value),
        Err(error) => {
            if let Ok(report) = serde_json::from_str::<squad_core::ping::PingReport>(&error.message)
            {
                return CallToolResult::structured_error(
                    json!({"code":error.code,"message":"Model ping check failed. Run squad doctor or squad setup in a terminal.","models":report.models,"freeModelsNotice":report.notice,"recovery":error.recovery}),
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
                "code": error.code, "message": squad_tui::markdown::sanitize(&crate::explain::scrub(&error.message)), "fix": fix, "recovery": error.recovery,
            }))
        }
    }
}

#[tool_router]
impl SquadMcp {
    pub fn new(backend: Arc<Backend>) -> Self {
        Self {
            backend,
            tool_router: Self::tool_router(),
        }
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
        result(value)
    }
    #[tool(
        description = "Read Squad's configured roster, resolved models and current daily budget. Uses the same configured room as Squad.",
        annotations(read_only_hint = true, idempotent_hint = true)
    )]
    async fn squad_roster(&self) -> CallToolResult {
        self.result(self.backend.roster().await).await
    }

    #[tool(
        description = "Ask one question to chosen members, or omit participants for the full roster. Returns each member's reply without judging or elimination. Returns a durable runId; use squad_contest_confirm, status, result and cancel with that ID. The normal cost confirmation threshold, --allow-self-confirm policy and hard daily budget apply. Reuse request_id for retries. Calls reserve their complete bounded costs before starting; a run can stop at the daily cap.",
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
        description = "Start a multi-model elimination tournament. jury is judge (default) or peers (every original entrant votes each round). For a brief, such as selecting the best comprehensive product/build plan. Omit participants for @all. Returns a runId immediately; poll status and retrieve result separately. Paid work starts automatically when estimated cost is at or below SQUAD_DEBATE_CONFIRM_USD (default $2); larger estimates require human approval unless --allow-self-confirm allows the client to confirm=true. SQUAD_DAILY_MAX_USD (default $150 per day) always applies; there is no per-run hard cap. Returns expected estimatedUsd, initial reservedUsd and separately labelled worstCaseUsd even for automatic starts. Reservations grow before bounded calls and work can stop at the daily cap. Supply a stable request_id UUID when retrying to avoid duplicate runs.",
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
        description = "Approve or decline the cost preview of a pending question or tournament. Use its runId and confirm=true to begin paid model calls (requires --allow-self-confirm), or false to decline. Paid runs at or below SQUAD_DEBATE_CONFIRM_USD (default $2) start automatically. SQUAD_DAILY_MAX_USD (default $150 per day) always applies.",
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
    async fn squad_contests_list(&self) -> CallToolResult {
        self.result(self.backend.list_runs().await).await
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for SquadMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("squad", env!("CARGO_PKG_VERSION")))
            .with_instructions("Squad asks ordinary questions with squad_ask and runs tournaments through its normal room engine. Start returns a runId; status/result are separate calls. Paid work at or below SQUAD_DEBATE_CONFIRM_USD (default $2) starts automatically. Larger cost previews require confirmation; SQUAD_DAILY_MAX_USD (default $150 per day) always applies. Reuse request_id when retrying starts. Results are proposals, not evidence that a plan was built or tested. Never send credentials in a brief.")
    }
}

pub async fn run(
    config: Result<SquadConfig, String>,
    args: crate::args::Mcp,
) -> Result<(), String> {
    let backend = Arc::new(Backend::new(config, args.allow_self_confirm));
    let server = SquadMcp::new(backend.clone());
    let serving = if let Some(listen) = args.http {
        let public_url = match args.public_url {
            Some(url) => url,
            None => reqwest::Url::parse(&format!("http://{listen}/mcp"))
                .map_err(|_| "Invalid MCP listener URL".to_owned())?,
        };
        let auth = if let Some(path) = args.token_file {
            http::AuthOptions::BearerFile(path)
        } else {
            http::AuthOptions::OAuth(http::OAuthOptions {
                issuer: args
                    .oauth_issuer
                    .ok_or("HTTP requires bearer or OAuth authentication")?,
                audience: args.oauth_audience.ok_or("OAuth requires an audience")?,
                owner_subject: args
                    .oauth_subject
                    .ok_or("OAuth requires the allowed owner subject")?,
            })
        };
        http::serve(
            server,
            http::HttpOptions {
                listen,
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
