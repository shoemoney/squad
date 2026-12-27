//! What the tools do: parse and confine arguments, price a run, apply the money gates, start it
//! and report on it. The protocol layer (`mod.rs`) only translates; every rule lives here.
use super::{
    runs::{self, DebateDrive, Lane, PrdDrive, RunHandle, Session, usd},
    too_big,
    types::*,
};
use crate::{
    codepack::{self, PackOptions},
    config::{self, Config},
    debate::{
        rules,
        runner::{DebateCmd, DebateEv, Setup},
    },
    design,
    engine::{self, Cmd, CodeJob, Ev, FitReport, Kind, PackInfo},
    files,
    modes::Mode,
    money::{self, Ledger, Micros, Quote, SharedLedger},
    openrouter,
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

/// A tool failure: a stable code, a plain message and optional data for the client.
#[derive(Debug)]
pub struct McpError {
    pub code: &'static str,
    pub message: String,
    pub data: Option<Value>,
}
/// A CLI refusal with a stable MCP code and recovery, shared by all run stages.
#[derive(Clone, Copy, Debug)]
pub(super) enum CliError {
    ConsentRequired,
    PriceChanged,
}
impl From<CliError> for McpError {
    fn from(error: CliError) -> Self {
        match error {
            CliError::PriceChanged => Self::new(
                "PRICE_CHANGED",
                "The OpenRouter price grew beyond the approved quote. Next: call squad_quote again, inspect and approve the new price, then start with its new receipt_id (recommended).",
            ),
            CliError::ConsentRequired => Self::new(
                "CLI_CONSENT_REQUIRED",
                "A new paid quote is required before recovery.",
            ),
        }
    }
}
impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let error = McpError::from(*self);
        write!(f, "{}: {}", error.code, error.message)
    }
}

/// The next step for a run held at the confirm threshold, from the real numbers. Lowering
/// max_usd only helps when the worst case already fits under the threshold.
pub fn self_confirm_advice(worst: Micros, threshold: Micros) -> String {
    if worst <= threshold {
        format!(
            "lower max_usd to {} or less (the worst case {} fits under the threshold), or restart the server with --allow-self-confirm.",
            money::fmt_usd(threshold),
            money::fmt_usd(worst)
        )
    } else {
        format!(
            "use a smaller scope (recommended): fewer rounds or no summary for a debate, blow_it_up: false or focus for a plan or review, or fewer members or a cheaper team in the server's settings. Or ask the user to restart the server with --allow-self-confirm. A receipt_id and a higher or lower max_usd change nothing: the worst case {} is above {}.",
            money::fmt_usd(worst),
            money::fmt_usd(threshold)
        )
    }
}

/// What to do after an error of this code. `REPLAY` carries a run id, not a sentence.
pub fn default_next_step(code: &str) -> Option<&'static str> {
    Some(match code {
        "CLI_NOT_ALLOWED" => "call squad_quote with use_cli_seats: false.",
        "CLI_CONSENT_REQUIRED" => {
            "call squad_quote with allow_openrouter_fallback: true to price paid recovery (recommended)."
        }
        "INVALID_ARGUMENT" => {
            "fix the argument named above and call again (squad_quote shows every tool's arguments)."
        }
        "MISSING_ARGUMENT" => "pass the argument named above and call again.",
        "NOT_FOUND" => {
            "list runs with squad_runs_list and pass one of its runId values; for a path, check it exists."
        }
        "PATH_NOT_ALLOWED" => {
            "pass repo_path inside an allowed folder (squad_roster lists allowedPaths), or restart the server with --allow-path."
        }
        "PRICING_FAILED" => {
            "check the model names and the OpenRouter key with squad_roster, then ask squad_quote again."
        }
        "FIT_PROBLEM" => {
            "pass a fit choice the report lists as available (fit.choices), or narrow the pack with focus."
        }
        "OVER_MAX_USD" => {
            "raise max_usd to at least the worst case in the quote, or narrow the work."
        }
        "NEEDS_SELF_CONFIRM" => {
            "narrow the work to get under SQUAD_CONFIRM_USD (recommended), or restart the server with --allow-self-confirm; a receipt_id does not lift this limit."
        }
        "DAILY_CAP" => "wait for the day to roll over, or raise SQUAD_DAILY_MAX_USD.",
        "RECEIPT_INVALID" => "ask squad_quote for a new receiptId, or start without receipt_id.",
        "REQUEST_ID_REUSED" => {
            "use a new request_id for different arguments, or repeat the original arguments."
        }
        "REQUEST_IN_PROGRESS" => "retry the same call in a few seconds.",
        "TOO_MANY_RUNS" => {
            "wait for a run to end (squad_runs_list), or cancel one with squad_run_cancel."
        }
        "NOT_READY" => {
            "call squad_run_status with this runId and wait_seconds (240 in Claude Code; 50 where the client cuts calls after a minute, as Codex does by default). It answers as soon as the run ends; then call squad_run_result again. (recommended)"
        }
        "INTERNAL" => "retry once; if it repeats, read the server log and report it.",
        _ => return None,
    })
}

impl McpError {
    /// Every message ends with what to do next: a specific `Next:` when the caller wrote one,
    /// else the default for the code.
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        let mut message: String = message.into();
        if !message.contains("Next:")
            && let Some(step) = default_next_step(code)
        {
            message.push_str(if code.starts_with("CLI_") {
                "\nNext: "
            } else {
                " Next: "
            });
            message.push_str(step);
        }
        Self {
            code,
            message,
            data: None,
        }
    }
    fn with(mut self, data: Value) -> Self {
        self.data = Some(data);
        self
    }
    pub fn to_json(&self) -> Value {
        let mut value = json!({"code": self.code, "message": self.message});
        if let Some(Value::Object(extra)) = &self.data {
            for (k, v) in extra {
                value[k] = v.clone();
            }
        }
        value
    }
}

#[derive(Clone, Debug)]
pub struct Options {
    /// Folders a client may read, canonical. Empty means the working folder only.
    pub allow_paths: Vec<PathBuf>,
    pub allow_self_confirm: bool,
    pub allow_cli: bool,
    /// Runs whose worst case is above this need `allow_self_confirm`.
    pub confirm_usd: f64,
    pub tuning: engine::Tuning,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            allow_paths: Vec::new(),
            allow_self_confirm: false,
            allow_cli: false,
            confirm_usd: 2.0,
            tuning: engine::Tuning::default(),
        }
    }
}

/// The five paid tools.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    PlanIdea,
    PlanFeature,
    CodeReview,
    DesignReview,
    Debate,
}
impl Tool {
    pub fn name(self) -> &'static str {
        match self {
            Tool::PlanIdea => "squad_plan_idea",
            Tool::PlanFeature => "squad_plan_feature",
            Tool::CodeReview => "squad_code_review",
            Tool::DesignReview => "squad_design_review",
            Tool::Debate => "squad_debate",
        }
    }
    pub fn from_name(name: &str) -> Option<Self> {
        [
            Tool::PlanIdea,
            Tool::PlanFeature,
            Tool::CodeReview,
            Tool::DesignReview,
            Tool::Debate,
        ]
        .into_iter()
        .find(|t| t.name() == name)
    }
}

#[derive(Clone, Debug)]
enum Spec {
    Idea {
        idea: String,
        blow: bool,
    },
    Feature {
        repo: PathBuf,
        feature: String,
        focus: Vec<String>,
        include_review: bool,
        blow: bool,
        fit: FitChoice,
    },
    Review {
        repo: PathBuf,
        focus: Vec<String>,
        blow: bool,
        fit: FitChoice,
    },
    Design {
        url: String,
        /// The repository, when given: findings then cite `path:line`.
        repo: Option<PathBuf>,
        blow: bool,
        fit: FitChoice,
    },
    Debate {
        setup: Setup,
        summarize: bool,
    },
}

/// A parsed, confined start or quote request.
#[derive(Clone, Debug)]
pub struct Req {
    tool: Tool,
    spec: Spec,
    max_usd: Option<f64>,
    use_cli_seats: bool,
    allow_openrouter_fallback: bool,
    request_id: Option<String>,
    receipt_id: Option<String>,
    pub wait: bool,
    /// A `squad_quote`: it starts nothing, so it prices plan seats without `max_usd` too.
    quoting: bool,
}
impl Req {
    fn fit(&self) -> FitChoice {
        match &self.spec {
            Spec::Feature { fit, .. } | Spec::Review { fit, .. } | Spec::Design { fit, .. } => *fit,
            _ => FitChoice::Fail,
        }
    }
    fn without_blow(&self) -> Req {
        let mut req = self.clone();
        if let Spec::Idea { blow, .. }
        | Spec::Feature { blow, .. }
        | Spec::Review { blow, .. }
        | Spec::Design { blow, .. } = &mut req.spec
        {
            *blow = false;
        }
        req
    }
    fn debate_of(&self, rounds: usize, summary: bool) -> Req {
        let mut req = self.clone();
        if let Spec::Debate { setup, summarize } = &mut req.spec {
            setup.rounds = rounds;
            *summarize = summary;
        }
        req
    }
    fn blow(&self) -> bool {
        match &self.spec {
            Spec::Idea { blow, .. }
            | Spec::Feature { blow, .. }
            | Spec::Review { blow, .. }
            | Spec::Design { blow, .. } => *blow,
            Spec::Debate { .. } => false,
        }
    }
    /// What a receipt and a request id bind: the tool and its resolved arguments, not the
    /// ceiling, the wait flag or the ids themselves.
    fn fingerprint(&self) -> String {
        let body = match &self.spec {
            Spec::Idea { idea, blow } => json!({"idea": idea, "blow": blow}),
            Spec::Feature {
                repo,
                feature,
                focus,
                include_review,
                blow,
                fit,
            } => json!({
                "repo": repo, "feature": feature, "focus": focus, "include_review": include_review,
                "blow": blow, "fit": format!("{fit:?}"),
            }),
            Spec::Review {
                repo,
                focus,
                blow,
                fit,
            } => json!({
                "repo": repo, "focus": focus, "blow": blow, "fit": format!("{fit:?}"),
            }),
            Spec::Design {
                url,
                repo,
                blow,
                fit,
            } => json!({
                "url": url, "repo": repo, "blow": blow, "fit": format!("{fit:?}"),
            }),
            Spec::Debate { setup, summarize } => json!({
                "question": setup.prompt, "a": setup.a, "b": setup.b, "judge": setup.judge,
                "rounds": setup.rounds, "summarize": summarize,
            }),
        };
        format!(
            "{}:{}:{}:{}",
            self.tool.name(),
            body,
            self.use_cli_seats,
            self.allow_openrouter_fallback
        )
    }
}

struct Receipt {
    fingerprint: String,
    worst: Micros,
    made: Instant,
    used: bool,
}
/// What plan seats leave on OpenRouter, read from the stages this quote actually priced.
fn plan_seat_note(view: &Value, fallback: bool, cfg: &Config) -> String {
    let stages = &view["stages"];
    // A stage whose first call is on a plan carries a price only as the cover the caller
    // allowed, which is not OpenRouter work. The quote lists the seats that are on a plan.
    let on_plan = |who: &str| {
        view["cliSeats"]
            .as_array()
            .and_then(|lines| lines.iter().find(|line| line["who"] == who))
    };
    let leads = on_plan("Squad Leader").is_some();
    // A Gemini writer only writes: with paid cover its attack is bought on OpenRouter.
    let skipped = |nick: &str| {
        view["skippedWriters"]
            .as_array()
            .is_some_and(|lines| lines.iter().any(|line| line["nick"] == nick))
    };
    let blow_on_plans = leads
        && cfg.members.iter().filter(|m| !skipped(&m.nick)).all(|m| {
            on_plan(&m.nick).is_some_and(|line| {
                !fallback || line["kind"] != crate::cli_seats::CliKind::Gemini.bin_name()
            })
        });
    let mut paid = Vec::new();
    for (key, what) in [("writers", "writing"), ("debate", "debate calls")] {
        let names: Vec<&str> = stages[key]["calls"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|call| call["usd"].as_f64().is_some_and(|usd| usd > 0.0))
            .filter_map(|call| call["label"].as_str())
            .collect();
        if !names.is_empty() {
            paid.push(format!("{what} by {}", names.join(", ")));
        }
    }
    for (key, what, on_plan) in [
        ("combineWorstCaseUsd", "the combine", leads),
        ("blowItUpWorstCaseUsd", "Blow it up", blow_on_plans),
        ("summaryWorstCaseUsd", "the debate summary", leads),
    ] {
        if !on_plan && stages[key].as_f64().is_some_and(|usd| usd > 0.0) {
            paid.push(what.to_owned());
        }
    }
    if stages["writers"]["contingent"]
        .as_array()
        .is_some_and(|lines| !lines.is_empty())
    {
        paid.push(
            "format repair, only if a PRD misses a section and no plan seat repairs it".to_owned(),
        );
    }
    if fallback {
        paid.push("the cover you allowed, only if a plan seat fails".to_owned());
    }
    let paid = if paid.is_empty() {
        "nothing".to_owned()
    } else {
        paid.join("; ")
    };
    let start = if fallback {
        "Start with use_cli_seats: true, allow_openrouter_fallback: true and max_usd of at least startWith.max_usd; a plan seat that cannot do its call moves to its own OpenRouter model."
    } else {
        "Start with use_cli_seats: true and max_usd of at least startWith.max_usd; without allow_openrouter_fallback no seat's work moves to OpenRouter."
    };
    format!("Plan seat calls cost $0 on OpenRouter. {start} OpenRouter work in this quote: {paid}.")
}
const RECEIPT_TTL: Duration = Duration::from_secs(15 * 60);
const MAX_ACTIVE_RUNS: usize = 8;

enum RequestSlot {
    Starting(String),
    Started(String, String),
}

/// A priced run: the engine session holding the pending quote, and everything shown about it.
struct Priced {
    session: Session,
    view: Value,
    worst: Micros,
    /// What the run is expected to pay: the worst case without paid cover for plan seats.
    spend: Micros,
    expected: usize,
    cfg: Config,
    pack: Option<PackInfo>,
}

pub struct Backend {
    cfg: Config,
    cwd: PathBuf,
    ledger: SharedLedger,
    opts: Options,
    allow: Vec<PathBuf>,
    runs: Mutex<Vec<Arc<RunHandle>>>,
    receipts: Mutex<HashMap<String, Receipt>>,
    requests: Mutex<HashMap<String, RequestSlot>>,
}

fn hex(bytes: usize) -> String {
    use rand::Rng;
    let mut rng = rand::rng();
    (0..bytes)
        .map(|_| format!("{:02x}", rng.random::<u8>()))
        .collect()
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A key from the process environment, else the configuration file.
fn setting(cfg: &Config, key: &str) -> Option<String> {
    setting_with(cfg, key, &|k| std::env::var(k).ok())
}

/// `setting` with the process environment injected.
fn setting_with(
    cfg: &Config,
    key: &str,
    process: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    process(key).filter(|v| !v.trim().is_empty()).or_else(|| {
        let path = cfg.env_file.as_ref()?;
        let text = std::fs::read_to_string(path).ok()?;
        let entries = config::parse_env(&text, path).ok()?;
        let process_key = process("OPENROUTER_API_KEY");
        config::reread_entries(entries, cfg.env_trust, process_key.as_deref())
            .into_iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
            .filter(|v| !v.trim().is_empty())
    })
}

pub fn confirm_usd(cfg: &Config) -> f64 {
    confirm_usd_with(cfg, &|k| std::env::var(k).ok())
}

/// `confirm_usd` with the process environment injected.
pub fn confirm_usd_with(cfg: &Config, process: &dyn Fn(&str) -> Option<String>) -> f64 {
    setting_with(cfg, "SQUAD_CONFIRM_USD", process)
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v >= 0.0)
        .unwrap_or(config::DEFAULT_CONFIRM_USD)
}

impl Backend {
    pub fn new(
        mut cfg: Config,
        cwd: PathBuf,
        ledger: SharedLedger,
        mut opts: Options,
    ) -> Result<Self, String> {
        cfg.cli.off |= !opts.allow_cli;
        let cwd = cwd
            .canonicalize()
            .map_err(|_| "Cannot resolve the working directory.".to_owned())?;
        let mut allow: Vec<PathBuf> = Vec::new();
        for path in &opts.allow_paths {
            allow.push(
                path.canonicalize()
                    .map_err(|_| format!("--allow-path {} does not exist.", path.display()))?,
            );
        }
        if allow.is_empty() {
            allow.push(cwd.clone());
        }
        opts.allow_paths = allow.clone();
        Ok(Self {
            cfg,
            cwd,
            ledger,
            opts,
            allow,
            runs: Mutex::new(Vec::new()),
            receipts: Mutex::new(HashMap::new()),
            requests: Mutex::new(HashMap::new()),
        })
    }

    pub(super) fn cli_allowed(&self) -> bool {
        self.opts.allow_cli
    }
    /// Whether tool descriptions may offer plan seats: not while the operator switched them off.
    pub(super) fn offers_seats(&self) -> bool {
        self.opts.allow_cli && !self.cfg.cli.off
    }

    /// Every call starts from the server settings; no prior call can grant consent.
    fn call_config(&self, req: &Req) -> Config {
        let mut cfg = self.cfg.clone();
        cfg.cli.off |= !self.opts.allow_cli
            || !req.use_cli_seats
            || (req.max_usd.is_none() && !req.quoting)
            || matches!(req.spec, Spec::Design { .. });
        cfg.cli.skip_paid_attackers = !req.allow_openrouter_fallback;
        // One refusal names every seat that cannot run, not only those too small.
        cfg.cli.refused_sizes = Some(Default::default());
        // Only the seats this job can use, so a run without one keeps the short silence limit.
        cfg.seats
            .retain(|seat, _| Self::uses_seat(req, &self.cfg, seat));
        cfg.cli.on_failure = if req.allow_openrouter_fallback {
            crate::cli_seats::FailurePolicy::OpenRouter
        } else {
            crate::cli_seats::FailurePolicy::Fail
        };
        cfg
    }

    /// A start without max_usd leaves the plan seats out of its price.
    fn seats_left_unpriced(&self, req: &Req) -> bool {
        !req.quoting && req.max_usd.is_none() && self.plan_seats_asked(req)
    }

    /// Plan seats were asked for and would apply to this call.
    fn plan_seats_asked(&self, req: &Req) -> bool {
        req.use_cli_seats
            && !self.cfg.cli.off
            && !matches!(req.spec, Spec::Design { .. })
            && self
                .cfg
                .seats
                .keys()
                .any(|seat| Self::uses_seat(req, &self.cfg, seat))
    }

    fn uses_seat(req: &Req, cfg: &Config, seat: &str) -> bool {
        match &req.spec {
            Spec::Design { .. } => false,
            Spec::Debate { summarize, .. } => {
                matches!(seat, "debate_a" | "debate_b" | "debate_judge")
                    || (*summarize && seat == "leader")
            }
            _ => {
                seat == "leader"
                    || cfg
                        .members
                        .iter()
                        .any(|m| seat == format!("member:{}", m.nick))
            }
        }
    }

    async fn fingerprint(&self, req: &Req) -> String {
        let mut cfg = self.call_config(req);
        // Only this roster's seats and installations can affect its receipt.
        let kinds: std::collections::HashSet<_> = cfg.seats.values().copied().collect();
        cfg.cli.pins.retain(|kind, _| kinds.contains(kind));
        cfg.cli.models.retain(|kind, _| kinds.contains(kind));
        cfg.cli.proven.retain(|kind, _| kinds.contains(kind));
        let base = req.fingerprint();
        tokio::task::spawn_blocking(move || {
            if cfg.cli.off || cfg.seats.is_empty() {
                return base;
            }
            format!(
                "{}:{:?}:{:?}:{:?}:{:?}",
                base, cfg.seats, cfg.cli.pins, cfg.cli.models, cfg.cli.proven
            ) + &format!(
                "{:?}",
                cfg.cli
                    .pins
                    .iter()
                    .map(|(kind, pin)| (
                        kind,
                        crate::cli_seats::detect::hash(&pin.bin),
                        crate::cli_seats::detect::runtime_hash(*kind, &pin.bin),
                        pin.interp
                            .as_ref()
                            .and_then(|p| crate::cli_seats::detect::hash(p))
                    ))
                    .collect::<Vec<_>>()
            )
        })
        .await
        .expect("fingerprint worker")
    }

    pub(super) fn seat_error(problems: &[engine::SeatProblem]) -> McpError {
        use crate::cli_seats::health::CliOutcome;
        let code = if problems.iter().all(|p| p.outcome == CliOutcome::TooBig) {
            "CLI_PROMPT_TOO_BIG"
        } else if problems
            .iter()
            .any(|p| matches!(p.outcome, CliOutcome::Quota | CliOutcome::CallCap))
        {
            "CLI_QUOTA"
        } else {
            "CLI_UNHEALTHY"
        };
        let writer_only = problems.iter().any(|p| {
            p.outcome == CliOutcome::NotAdmitted
                && crate::cli_seats::writer_only(p.kind)
                && p.seat.starts_with("member:")
                && p.detail.contains("is not offered for this stage")
        });
        // Gemini, Antigravity and Codex cannot lead: another seat or paid cover is the way on.
        let cannot_lead = problems.iter().any(|p| {
            p.outcome == CliOutcome::NotAdmitted
                && p.seat == "leader"
                && p.detail.contains("is not offered for this stage")
        });
        // Engine details are written for interactive recovery lists. MCP clients get
        // stable factual outcomes and one action they can express in a tool call.
        let cause = if problems.iter().any(|p| p.outcome == CliOutcome::CallCap) {
            "Squad daily CLI call cap reached. "
        } else if problems.iter().any(|p| p.outcome == CliOutcome::Quota) {
            "Vendor plan quota unavailable. "
        } else if writer_only {
            "Gemini CLI seats support writers only; Blow it up requires paid OpenRouter for them. "
        } else {
            ""
        };
        let next = if writer_only {
            "Next: call squad_quote with blow_it_up: false to omit the unsupported attack stage (stays on plan seats at $0), or with allow_openrouter_fallback: true to price it on OpenRouter."
        } else if cannot_lead {
            "Next: call squad_quote with allow_openrouter_fallback: true to price the Squad Leader's stages on OpenRouter, or set SQUAD_LEADER_SEAT to a Claude Code or Muse seat."
        } else if problems.iter().all(|p| p.outcome == CliOutcome::TooBig) {
            "Next: narrow the job (focus, or a shorter idea) and keep use_cli_seats: true with max_usd to stay on plan seats, or call squad_quote with use_cli_seats: false to price an OpenRouter run."
        } else {
            "Next: call squad_quote with use_cli_seats: false to price an OpenRouter run."
        };
        McpError::new(
            code,
            format!(
                "{}; {cause}{next}",
                problems
                    .iter()
                    .map(|p| format!("{} ({}): {}", p.who, p.kind.bin_name(), p.outcome.label()))
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
        )
    }

    /// [`Self::seat_error`], with the sizes when a seat is too small for this call.
    fn seat_refusal(
        req: &Req,
        pack: Option<&PackInfo>,
        cfg: &Config,
        problems: &[engine::SeatProblem],
    ) -> McpError {
        let job = match (&req.spec, pack) {
            (Spec::Idea { idea, .. }, _) => too_big::Job::Text {
                noun: "idea",
                text: idea,
            },
            (Spec::Debate { setup, .. }, _) => too_big::Job::Text {
                noun: "question",
                text: &setup.prompt,
            },
            (Spec::Feature { focus, .. } | Spec::Review { focus, .. }, Some(pack)) => {
                too_big::Job::Code { pack, focus }
            }
            _ => return Self::seat_error(problems),
        };
        let sizes = cfg.cli.refused_sizes.as_ref().map(|s| lock(s).clone());
        too_big::explain(
            Self::seat_error(problems),
            problems,
            &sizes.unwrap_or_default(),
            &job,
        )
    }

    // ---- arguments ----

    /// The message plus the recovery step for a repo_path problem, with the allowed folders.
    fn repo_path_help(&self, what: &str) -> String {
        let list = self
            .allow
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "{what} Next: pass repo_path: an absolute path to a folder under one of the allowed folders: {list}."
        )
    }

    /// A repo path from a client: absolute or relative to the working folder, resolved through
    /// every symlink, and required to sit inside an allowed folder.
    pub fn confine(&self, raw: &str) -> Result<PathBuf, McpError> {
        if raw.trim().is_empty() || raw.contains('\0') {
            return Err(McpError::new(
                "INVALID_ARGUMENT",
                self.repo_path_help("repo_path is empty."),
            ));
        }
        let given = Path::new(raw.trim());
        let joined = if given.is_absolute() {
            given.to_path_buf()
        } else {
            self.cwd.join(given)
        };
        let canon = joined.canonicalize().map_err(|_| {
            McpError::new(
                "NOT_FOUND",
                self.repo_path_help(&format!(
                    "repo_path {raw} does not exist or cannot be read."
                )),
            )
        })?;
        if !canon.is_dir() {
            return Err(McpError::new(
                "INVALID_ARGUMENT",
                self.repo_path_help("repo_path must be a folder."),
            ));
        }
        if !self.allow.iter().any(|root| canon.starts_with(root)) {
            return Err(McpError::new(
                "PATH_NOT_ALLOWED",
                format!(
                    "{} is outside the folders this server may read. Allowed: {}. Restart the server with --allow-path to add one.",
                    canon.display(),
                    self.allow
                        .iter()
                        .map(|p| p.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        }
        Ok(canon)
    }

    fn focus(&self, focus: Option<Vec<String>>) -> Result<Vec<String>, McpError> {
        let focus = focus.unwrap_or_default();
        if focus.len() > 200 {
            return Err(McpError::new(
                "INVALID_ARGUMENT",
                "focus has more than 200 entries.",
            ));
        }
        let mut out = Vec::new();
        let mut whole_repo = false;
        for item in focus {
            let item = item.trim().to_owned();
            let path = Path::new(&item);
            let bad = item.is_empty()
                || item.contains('\0')
                || path.is_absolute()
                || path.components().any(|c| {
                    matches!(
                        c,
                        std::path::Component::ParentDir | std::path::Component::RootDir
                    )
                });
            if bad {
                return Err(McpError::new(
                    "INVALID_ARGUMENT",
                    format!(
                        "focus entries must be repo-relative paths without `..`; got {item:?}."
                    ),
                ));
            }
            // `src/./lib.rs` is `src/lib.rs`; `.` (or `./`) is the whole repository.
            let parts: Vec<String> = path
                .components()
                .filter_map(|c| match c {
                    std::path::Component::Normal(p) => Some(p.to_string_lossy().into_owned()),
                    _ => None,
                })
                .collect();
            if parts.is_empty() {
                whole_repo = true;
            } else {
                out.push(parts.join("/"));
            }
        }
        if whole_repo {
            out.clear();
        }
        Ok(out)
    }

    fn common(
        max_usd: Option<f64>,
        request_id: Option<String>,
    ) -> Result<(Option<f64>, Option<String>), McpError> {
        if let Some(m) = max_usd
            && (!m.is_finite() || m < 0.0)
        {
            return Err(McpError::new(
                "INVALID_ARGUMENT",
                "max_usd must be a non-negative amount.",
            ));
        }
        if let Some(id) = &request_id
            && (id.is_empty()
                || id.len() > 128
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b)))
        {
            return Err(McpError::new(
                "INVALID_ARGUMENT",
                "request_id must be 1 to 128 characters of letters, digits and . _ : -",
            ));
        }
        Ok((max_usd, request_id))
    }

    /// A required argument that the schema lists but serde leaves optional, so a missing one is
    /// a structured error naming the field and the next step.
    fn need(value: Option<String>, name: &str, what: &str) -> Result<String, McpError> {
        value.ok_or_else(|| {
            McpError::new(
                "MISSING_ARGUMENT",
                format!("The required argument {name} is missing. Next: pass {name}: {what}."),
            )
        })
    }

    fn need_repo(&self, value: Option<String>) -> Result<String, McpError> {
        value.ok_or_else(|| {
            McpError::new(
                "MISSING_ARGUMENT",
                self.repo_path_help("The required argument repo_path is missing."),
            )
        })
    }

    fn nonempty(text: &str, name: &str) -> Result<String, McpError> {
        let text = text.trim();
        if text.is_empty() || text.len() > 200_000 {
            return Err(McpError::new(
                "INVALID_ARGUMENT",
                format!("{name} must be between 1 and 200000 characters."),
            ));
        }
        Ok(text.to_owned())
    }

    /// Turn a tool name and its JSON arguments into a request.
    pub fn parse(&self, tool: Tool, args: Value) -> Result<Req, McpError> {
        let bad = |e: serde_json::Error| {
            let text = e.to_string();
            if text.contains("repo_path") {
                McpError::new(
                    "INVALID_ARGUMENT",
                    self.repo_path_help(&format!("Invalid arguments: {text}.")),
                )
            } else {
                McpError::new("INVALID_ARGUMENT", format!("Invalid arguments: {text}"))
            }
        };
        match tool {
            Tool::PlanIdea => {
                let a: PlanIdeaArgs = serde_json::from_value(args).map_err(bad)?;
                let (max_usd, request_id) = Self::common(a.max_usd, a.request_id)?;
                Ok(Req {
                    tool,
                    quoting: false,
                    spec: Spec::Idea {
                        idea: Self::nonempty(
                            &Self::need(a.idea, "idea", "what to plan, in plain words")?,
                            "idea",
                        )?,
                        blow: a.blow_it_up.unwrap_or(true),
                    },
                    max_usd,
                    use_cli_seats: a.use_cli_seats.unwrap_or(false),
                    allow_openrouter_fallback: a.allow_openrouter_fallback.unwrap_or(false),
                    request_id,
                    receipt_id: a.receipt_id,
                    wait: a.wait.unwrap_or(false),
                })
            }
            Tool::PlanFeature => {
                let a: PlanFeatureArgs = serde_json::from_value(args).map_err(bad)?;
                let (max_usd, request_id) = Self::common(a.max_usd, a.request_id)?;
                Ok(Req {
                    tool,
                    quoting: false,
                    spec: Spec::Feature {
                        repo: self.confine(&self.need_repo(a.repo_path)?)?,
                        feature: Self::nonempty(
                            &Self::need(
                                a.feature,
                                "feature",
                                "the feature to plan, in plain words",
                            )?,
                            "feature",
                        )?,
                        focus: self.focus(a.focus)?,
                        include_review: a.include_review.unwrap_or(false),
                        blow: a.blow_it_up.unwrap_or(true),
                        fit: a.fit.unwrap_or_default(),
                    },
                    max_usd,
                    use_cli_seats: a.use_cli_seats.unwrap_or(false),
                    allow_openrouter_fallback: a.allow_openrouter_fallback.unwrap_or(false),
                    request_id,
                    receipt_id: a.receipt_id,
                    wait: a.wait.unwrap_or(false),
                })
            }
            Tool::CodeReview => {
                let a: CodeReviewArgs = serde_json::from_value(args).map_err(bad)?;
                let (max_usd, request_id) = Self::common(a.max_usd, a.request_id)?;
                Ok(Req {
                    tool,
                    quoting: false,
                    spec: Spec::Review {
                        repo: self.confine(&self.need_repo(a.repo_path)?)?,
                        focus: self.focus(a.focus)?,
                        blow: a.blow_it_up.unwrap_or(true),
                        fit: a.fit.unwrap_or_default(),
                    },
                    max_usd,
                    use_cli_seats: a.use_cli_seats.unwrap_or(false),
                    allow_openrouter_fallback: a.allow_openrouter_fallback.unwrap_or(false),
                    request_id,
                    receipt_id: a.receipt_id,
                    wait: a.wait.unwrap_or(false),
                })
            }
            Tool::DesignReview => {
                let a: DesignReviewArgs = serde_json::from_value(args).map_err(bad)?;
                let (max_usd, request_id) = Self::common(a.max_usd, a.request_id)?;
                let url = design::validate_url(&Self::need(
                    a.url,
                    "url",
                    "the page to review: an http or https address, or localhost:PORT",
                )?)
                .map_err(|e| McpError::new("INVALID_ARGUMENT", format!("url: {e}")))?;
                design::refuse_metadata_host(&url)
                    .map_err(|e| McpError::new("INVALID_ARGUMENT", format!("url: {e}")))?;
                let repo = match a.repo_path.as_deref().map(str::trim) {
                    Some(path) if !path.is_empty() => Some(self.confine(path)?),
                    _ => None,
                };
                Ok(Req {
                    tool,
                    quoting: false,
                    spec: Spec::Design {
                        url,
                        repo,
                        blow: a.blow_it_up.unwrap_or(true),
                        fit: a.fit.unwrap_or_default(),
                    },
                    max_usd,
                    use_cli_seats: a.use_cli_seats.unwrap_or(false),
                    allow_openrouter_fallback: a.allow_openrouter_fallback.unwrap_or(false),
                    request_id,
                    receipt_id: a.receipt_id,
                    wait: a.wait.unwrap_or(false),
                })
            }
            Tool::Debate => {
                let a: DebateArgs = serde_json::from_value(args).map_err(bad)?;
                let (max_usd, request_id) = Self::common(a.max_usd, a.request_id)?;
                let defaults = rules::Defaults::resolve(|k| setting(&self.cfg, k));
                let rounds = a.rounds.map_or(defaults.rounds, |r| r as usize);
                if !(1..=rules::MAX_ROUNDS).contains(&rounds) {
                    return Err(McpError::new(
                        "INVALID_ARGUMENT",
                        format!("rounds must be 1 to {}.", rules::MAX_ROUNDS),
                    ));
                }
                let pick = |given: Option<String>, slot: usize| {
                    given
                        .map(|m| m.trim().to_owned())
                        .filter(|m| !m.is_empty())
                        .unwrap_or_else(|| defaults.ids[slot].clone())
                };
                let setup = Setup {
                    prompt: Self::nonempty(
                        &Self::need(a.question, "question", "the question to argue")?,
                        "question",
                    )?,
                    a: pick(a.model_a, 0),
                    b: pick(a.model_b, 1),
                    judge: pick(a.judge, 2),
                    rounds,
                };
                if setup.a == setup.b {
                    return Err(McpError::new(
                        "INVALID_ARGUMENT",
                        "model_a and model_b are the same model; that is a mirror, not a debate.",
                    ));
                }
                Ok(Req {
                    tool,
                    quoting: false,
                    spec: Spec::Debate {
                        setup,
                        summarize: a.summarize.unwrap_or(true),
                    },
                    max_usd,
                    use_cli_seats: a.use_cli_seats.unwrap_or(false),
                    allow_openrouter_fallback: a.allow_openrouter_fallback.unwrap_or(false),
                    request_id,
                    receipt_id: a.receipt_id,
                    wait: a.wait.unwrap_or(false),
                })
            }
        }
    }

    // ---- pricing ----

    fn session(&self, cfg: &Config) -> Result<Session, McpError> {
        Session::spawn(
            cfg.clone(),
            self.cwd.clone(),
            self.ledger.clone(),
            self.opts.tuning,
        )
        .map_err(|e| McpError::new("INTERNAL", e))
    }

    fn quote_lines(quote: &Quote) -> Value {
        json!({
            "title": quote.title,
            "calls": quote.lines.iter().map(|l| json!({"label": l.label, "model": l.model, "usd": usd(l.micros)})).collect::<Vec<_>>(),
            "contingent": quote.contingent.iter().map(|l| json!({"label": l.label, "model": l.model, "usd": usd(l.micros)})).collect::<Vec<_>>(),
            "retries": quote.extra.as_ref().map(|l| json!({"label": l.label, "usd": usd(l.micros)})),
            "totalUsd": usd(quote.total()),
        })
    }

    fn pack_json(p: &PackInfo) -> Value {
        json!({
            "name": p.name, "repo": p.repo.display().to_string(), "files": p.files,
            "skippedFiles": p.skipped, "lines": p.lines, "tokens": p.tokens, "bytes": p.bytes,
            "sha256": p.hash, "mode": p.mode.key(),
        })
    }

    fn fit_json(r: &FitReport) -> Value {
        let can_swap = !r.swap_to.is_empty();
        json!({
            "ok": false,
            "stage": match r.kind { Kind::Combine => "combine", Kind::Blow => "blow", _ => "writers" },
            "tooSmall": r.too_small.iter().map(|x| json!({"who": x.who, "model": x.model, "contextTokens": x.context})).collect::<Vec<_>>(),
            "neededTokens": r.needed,
            "packTokens": r.pack_tokens,
            "proposedSwaps": r.swap_to.iter().map(|(from, to)| json!({"from": from, "to": to})).collect::<Vec<_>>(),
            "canSwap": can_swap,
            "hasTests": r.has_tests,
            "testsCutBySize": r.tests_cut,
            "choices": {
                "swap": if can_swap { "available" } else { "no listed model fits" },
                "no_tests": Self::no_tests_choice(r),
                "fail": "stop with an error (default)",
            },
            "howToChoose": "Pass a fit choice listed as available in choices on the start call (or on squad_quote to see the new price), or narrow the pack with focus; \"fail\" (the default) stops with an error.",
        })
    }

    /// Whether leaving out the tests can help, and why not when it cannot.
    fn no_tests_choice(r: &FitReport) -> String {
        if r.can_trim && r.has_tests {
            "available".to_owned()
        } else if !r.can_trim {
            "not possible at this stage".to_owned()
        } else if r.tests_cut > 0 {
            format!(
                "not possible: the pack reached its {} limit before the tests, so {} test files are already left out; narrow it with focus",
                codepack::fmt_bytes(codepack::MAX_PACK_BYTES),
                r.tests_cut
            )
        } else {
            "not possible: the pack holds no tests".to_owned()
        }
    }

    /// The FIT_PROBLEM blocker for a code pack, naming only the choices that can help.
    fn fit_problem(r: &FitReport) -> String {
        let mut choices = Vec::new();
        if !r.swap_to.is_empty() {
            choices.push("fit: \"swap\"");
        }
        if r.can_trim && r.has_tests {
            choices.push("fit: \"no_tests\"");
        }
        choices.push("focus (only the code of the files or folders you name is sent; tests elsewhere are listed by path and test name)");
        let mut text = format!(
            "A model's context window cannot hold the code pack. Choose {}.",
            choices.join(", or ")
        );
        if r.can_trim && !r.has_tests && r.tests_cut > 0 {
            text.push_str(&format!(
                " Leaving out the tests cannot help: the pack reached its {} limit before them.",
                codepack::fmt_bytes(codepack::MAX_PACK_BYTES)
            ));
        }
        text
    }

    /// The typical cost of the writers, read back from the engine's plain-words note.
    fn typical_writers(notes: &[String]) -> Option<Micros> {
        notes.iter().find_map(|n| {
            let rest = n.split("Typical cost: about $").nth(1)?;
            let number: String = rest
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            number.parse::<f64>().ok().map(money::usd_up)
        })
    }

    /// Price a request without spending anything. For a fit problem that was not answered the
    /// error carries the report.
    async fn price(&self, req: &Req) -> Result<Result<Priced, Value>, McpError> {
        if self.opts.allow_cli
            && self.cfg.cli.off
            && req.use_cli_seats
            && req.max_usd.is_some()
            && !matches!(req.spec, Spec::Design { .. })
        {
            return Err(McpError::new(
                "CLI_NOT_ALLOWED",
                "CLI seats are disabled by the operator. Next: call squad_quote with use_cli_seats: false.",
            ));
        }
        let mut priced = match &req.spec {
            Spec::Debate { setup, summarize } => {
                Ok(self.price_debate(req, setup, *summarize).await?)
            }
            _ => self.price_prd(req).await?,
        };
        if let Ok(p) = &mut priced {
            if self.opts.allow_cli
                && !p.cfg.cli.off
                && p.view["cliSeats"].as_array().is_some_and(|l| !l.is_empty())
            {
                let note = plan_seat_note(&p.view, req.allow_openrouter_fallback, &p.cfg);
                p.view["notes"].as_array_mut().unwrap().push(json!(note));
            }
            if !self.opts.allow_cli {
                p.view.as_object_mut().unwrap().remove("cliSeats");
                p.view.as_object_mut().unwrap().remove("counterfactualUsd");
                if req.use_cli_seats {
                    p.view["notes"].as_array_mut().unwrap().push(json!("CLI seats were dropped because the server was started without --allow-cli; this quote uses OpenRouter."));
                }
                return Ok(priced);
            }
            if self.seats_left_unpriced(req) {
                let receipt = if self.over_confirm_line(p.worst) {
                    "."
                } else {
                    ", then use that new receipt_id to start. This receipt cannot authorize the changed arguments."
                };
                p.view["notes"].as_array_mut().unwrap().push(json!(format!("CLI seats were not priced because max_usd is missing; this quote uses OpenRouter. Adding max_usd with use_cli_seats: true enables configured CLI seats and changes the plan. Next: request a fresh squad_quote with max_usd and inspect its cliSeats and Muse notices{receipt}")));
            }
            if req.use_cli_seats && matches!(req.spec, Spec::Design { .. }) {
                p.view["notes"].as_array_mut().unwrap().push(json!(
                    "Design Review uses OpenRouter; CLI seats are not supported for this tool."
                ));
            }
            p.view["cliSeats"] = p.view.get("cliSeats").cloned().unwrap_or(json!([]));
            p.view["counterfactualUsd"] = Value::Null;
            let mut all = None;
            if !p.cfg.cli.off && !p.cfg.seats.is_empty() {
                let mut baseline = req.clone();
                baseline.use_cli_seats = false;
                let original = match &baseline.spec {
                    Spec::Debate { setup, summarize } => self
                        .price_debate(&baseline, setup, *summarize)
                        .await
                        .map(Ok),
                    _ => self.price_prd(&baseline).await,
                };
                if let Ok(Ok(original)) = original {
                    p.view["counterfactualUsd"] = original.view["typicalUsd"].clone();
                    all = Some(original.spend);
                }
            }
            Self::money_notes(&mut p.view, all, p.spend);
        }
        Ok(priced)
    }

    fn merge_seat_lines(lines: &mut Value, seats: &crate::cli_seats::plan::SeatQuote) {
        if let Some(lines) = lines.as_array_mut() {
            for line in Self::seat_lines(seats).as_array().into_iter().flatten() {
                if !lines.iter().any(|old| old["who"] == line["who"]) {
                    lines.push(line.clone());
                }
            }
        }
    }

    /// The OpenRouter money notes, from the same numbers as the fields beside them. The
    /// engine's own lines price later stages at their ceilings, so they are not used here.
    fn money_notes(view: &mut Value, all: Option<Micros>, left: Micros) {
        if view["cliSeats"].as_array().is_none_or(Vec::is_empty) {
            return;
        }
        // A debate has no typical figure, only the most it can cost.
        let (about, saved) = if view["tool"] == Tool::Debate.name() {
            ("at most", "up to ")
        } else {
            ("about", "")
        };
        let lines = match all {
            Some(all) => {
                let saving = all.saturating_sub(left);
                let pct = (saving * 100 + all / 2)
                    .checked_div(all)
                    .unwrap_or(0)
                    .min(100);
                let typical = if saved.is_empty() { " typical" } else { "" };
                vec![
                    format!(
                        "If these seats were OpenRouter: {about} {}{typical}",
                        money::fmt_usd(saving)
                    ),
                    format!(
                        "Estimated OpenRouter saving: {saved}{} ({pct}%)",
                        money::fmt_usd(saving)
                    ),
                ]
            }
            None => vec!["OpenRouter baseline unavailable".into()],
        };
        if let Some(notes) = view["notes"].as_array_mut() {
            notes.extend(lines.into_iter().map(Value::String));
        }
    }

    fn merge_seat_notes(
        notes: &mut Vec<String>,
        lines: &Value,
        seats: &crate::cli_seats::plan::SeatQuote,
    ) {
        const COUNT: &str = "on your plans · $0 OpenRouter · spends plan quota";
        notes.retain(|n| !n.contains(COUNT));
        for note in seats.notes() {
            let money = note.starts_with("If these seats were OpenRouter:")
                || note.starts_with("Estimated OpenRouter saving:")
                || note == "OpenRouter baseline unavailable";
            if !money && !note.contains(COUNT) && !notes.contains(&note) {
                notes.push(note);
            }
        }
        let count = lines.as_array().map_or(0, Vec::len);
        if count > 0 {
            notes.push(format!(
                "{count} {} {COUNT}",
                if count == 1 { "seat" } else { "seats" }
            ));
        }
    }

    fn seat_lines(seats: &crate::cli_seats::plan::SeatQuote) -> Value {
        json!(seats.cli.iter().map(|line| json!({"who":line.who,"kind":line.kind.bin_name(),"model":line.model,"version":line.version,"effort":line.effort})).collect::<Vec<_>>())
    }

    async fn price_prd(&self, req: &Req) -> Result<Result<Priced, Value>, McpError> {
        let cfg = self.call_config(req);
        let mut s = self.session(&cfg)?;
        let (first, repo_context) = match &req.spec {
            Spec::Idea { idea, .. } => (Cmd::Submit(idea.clone()), None),
            Spec::Feature {
                repo,
                feature,
                focus,
                include_review,
                ..
            } => {
                let context = include_review
                    .then(|| codepack::find_review_prd(&self.cwd, repo))
                    .flatten()
                    .and_then(|p| std::fs::read_to_string(p).ok());
                (
                    Cmd::SubmitCode(CodeJob {
                        mode: Mode::Feature,
                        repo: repo.clone(),
                        opts: PackOptions {
                            include_tests: true,
                            only: focus.clone(),
                        },
                        feature: feature.clone(),
                        context: context.clone(),
                    }),
                    Some(context.is_some()),
                )
            }
            Spec::Review { repo, focus, .. } => (
                Cmd::SubmitCode(CodeJob {
                    mode: Mode::Review,
                    repo: repo.clone(),
                    opts: PackOptions {
                        include_tests: true,
                        only: focus.clone(),
                    },
                    feature: String::new(),
                    context: None,
                }),
                None,
            ),
            Spec::Design { url, repo, .. } => (
                Cmd::SubmitCode(CodeJob {
                    mode: Mode::Design,
                    repo: repo.clone().unwrap_or_default(),
                    opts: PackOptions {
                        include_tests: true,
                        only: Vec::new(),
                    },
                    feature: url.clone(),
                    context: None,
                }),
                None,
            ),
            Spec::Debate { .. } => unreachable!("debates are priced elsewhere"),
        };
        s.send(first);
        let (mut notes, mut pack, mut applied, mut swaps) =
            (Vec::new(), None, None::<&str>, Vec::new());
        let mut cli_lines = json!([]);
        let (writers, skipped) = loop {
            match s
                .next()
                .await
                .map_err(|e| McpError::new("PRICING_FAILED", e))?
            {
                Ev::SeatIssue { problems, .. } => {
                    return Err(Self::seat_refusal(req, pack.as_ref(), &cfg, &problems));
                }
                Ev::QuoteNote(n) => notes.extend(n),
                Ev::Seats(seats) => {
                    cli_lines = Self::seat_lines(&seats);
                    Self::merge_seat_notes(&mut notes, &cli_lines, &seats);
                }
                Ev::Pack(p) => pack = Some(p),
                Ev::Quote {
                    kind: Kind::Members,
                    quote,
                    skipped,
                    ..
                } => break (quote, skipped),
                Ev::Failed {
                    kind: Kind::Members,
                    message,
                } => {
                    return Err(McpError::new("PRICING_FAILED", message));
                }
                Ev::Fit(report) => {
                    let answered = applied.is_none();
                    match req.fit() {
                        FitChoice::Swap if answered && !report.swap_to.is_empty() => {
                            swaps = report.swap_to.clone();
                            applied = Some("swap");
                            s.send(Cmd::FitSwap);
                        }
                        FitChoice::NoTests if answered && report.can_trim && report.has_tests => {
                            applied = Some("no_tests");
                            s.send(Cmd::FitNoTests);
                        }
                        _ => {
                            let mut view = json!({
                                "tool": req.tool.name(),
                                "fit": Self::fit_json(&report),
                                "pack": pack.as_ref().map(Self::pack_json),
                                "wouldStart": false,
                                "blockers": [{"code": "FIT_PROBLEM", "message": if req.tool == Tool::DesignReview { "A model cannot look at images, or its context window cannot hold the evidence. Choose fit: \"swap\" to put a model that takes images in its place.".to_owned() } else { Self::fit_problem(&report) }}],
                            });
                            view["chosen"] = json!(format!("{:?}", req.fit()));
                            return Ok(Err(view));
                        }
                    }
                }
                _ => {}
            }
        };
        s.send(Cmd::Estimate {
            blow: req.blow(),
            swap: req.fit() == FitChoice::Swap,
        });
        let (combine, blow, later_typical, later_counterfactual, later_swaps) = loop {
            match s
                .next()
                .await
                .map_err(|e| McpError::new("PRICING_FAILED", e))?
            {
                Ev::SeatIssue { problems, .. } => {
                    return Err(Self::seat_refusal(req, pack.as_ref(), &cfg, &problems));
                }
                Ev::QuoteNote(more) => {
                    for note in more {
                        if !notes.contains(&note) {
                            notes.push(note);
                        }
                    }
                }
                Ev::Seats(seats) => {
                    Self::merge_seat_lines(&mut cli_lines, &seats);
                    Self::merge_seat_notes(&mut notes, &cli_lines, &seats);
                }
                Ev::Estimate {
                    combine,
                    blow,
                    typical,
                    swapped,
                    plan_counterfactual,
                } => break (combine, blow, typical, plan_counterfactual, swapped),
                Ev::Failed { message, .. } => {
                    return Err(McpError::new(
                        "PRICING_FAILED",
                        format!("The whole run cannot be priced up front: {message}"),
                    ));
                }
                _ => {}
            }
        };
        // CLI writers have no paid quote line; count every prepared writer.
        let expected = cfg.members.len().saturating_sub(skipped.len());
        let writers_total = writers.total();
        let worst = writers_total + combine + blow;
        // Display only: the typical writers plus the typical later stages, never above the worst case.
        let typical = (Self::typical_writers(&notes)
            .map_or(writers_total, |w| w.min(writers_total))
            + later_typical)
            .min(worst);
        // The engine's note is written for the price screen, where the worst case is "above".
        // A free run has nothing to say here: the seat note already covers plan quota.
        if worst == 0 {
            notes.retain(|n| !n.starts_with("Typical cost: about "));
        }
        for n in notes.iter_mut() {
            if let Some(rest) = n.strip_prefix("Typical cost: about ") {
                *n = format!("Writers: typical about {rest}")
                    .replace("the worst case above", "worstCaseUsd");
            }
        }
        notes.push(format!(
            "Total typical for the whole run (writers, combine and Blow it up): about {}; the worst case is {}.",
            money::fmt_usd(typical),
            money::fmt_usd(worst)
        ));
        let mut view = json!({
            "tool": req.tool.name(),
            "cliSeats": cli_lines,
            "worstCaseMicros": worst,
            "worstCaseUsd": usd(worst),
            "withCachingLikelyUsd": usd(typical),
            "typicalUsd": usd(typical),
            "stages": {
                "writers": Self::quote_lines(&writers),
                "combineWorstCaseUsd": usd(combine),
                "blowItUpWorstCaseUsd": usd(blow),
                "note": "The combine and Blow it up are bounded before any PRD exists (each PRD assumed at the 64,000-token ceiling a writer may produce, the combine output at its 128,000-token ceiling); each is priced again from the real text and a stage that would pass max_usd does not start.",
            },
            "notes": notes,
            "pack": pack.as_ref().map(Self::pack_json),
            "usedPriorReview": repo_context,
            "skippedWriters": skipped.iter().map(|(n, r)| json!({"nick": n, "reason": r})).collect::<Vec<_>>(),
            "blowItUp": req.blow(),
            "fit": match applied {
                Some(how) => json!({"ok": true, "applied": how, "swaps": swaps.iter().chain(&later_swaps).map(|(f, t)| json!({"from": f, "to": t})).collect::<Vec<_>>()}),
                None if !later_swaps.is_empty() => json!({"ok": true, "applied": "swap", "swaps": later_swaps.iter().map(|(f, t)| json!({"from": f, "to": t})).collect::<Vec<_>>()}),
                None => json!({"ok": true, "applied": null}),
            },
        });
        if !cfg.cli.off && !cfg.seats.is_empty() {
            view["stages"]["laterCounterfactualTypicalUsd"] = json!(later_counterfactual.map(usd));
        }
        view["roster"] = json!(
            cfg.members
                .iter()
                .map(|m| json!({"nick": m.nick, "model": m.model}))
                .collect::<Vec<_>>()
        );
        Ok(Ok(Priced {
            session: s,
            view,
            worst,
            spend: typical,
            expected,
            cfg,
            pack,
        }))
    }

    async fn price_debate(
        &self,
        req: &Req,
        setup: &Setup,
        summarize: bool,
    ) -> Result<Priced, McpError> {
        let cfg = self.call_config(req);
        let mut s = self.session(&cfg)?;
        let id = crate::debate::runner::next_id();
        s.debate(DebateCmd::Prepare(setup.clone(), id));
        let mut cli_lines = json!([]);
        let mut notes = Vec::new();
        let quote = loop {
            match s
                .next()
                .await
                .map_err(|e| McpError::new("PRICING_FAILED", e))?
            {
                Ev::Debate(DebateEv::Seats(seats)) => {
                    cli_lines = Self::seat_lines(&seats);
                    Self::merge_seat_notes(&mut notes, &cli_lines, &seats);
                }
                Ev::Debate(DebateEv::SeatIssue { problems, .. }) => {
                    return Err(Self::seat_refusal(req, None, &cfg, &problems));
                }
                Ev::Debate(DebateEv::Quote {
                    quote,
                    summary: false,
                }) => break quote,
                Ev::Debate(DebateEv::Failed(m)) => return Err(McpError::new("PRICING_FAILED", m)),
                _ => {}
            }
        };
        // A debate line is one try and its two retries make three; a plan seat's line is $0, so
        // this leaves out the paid cover bought in case a seat fails.
        let paid = |q: &Quote| q.lines.iter().map(|l| l.micros).sum::<Micros>() * 3;
        let mut spend = paid(&quote);
        let mut summary_total = 0;
        if summarize {
            s.debate(DebateCmd::EstimateSummary(
                setup.clone(),
                crate::debate::runner::next_id(),
            ));
            summary_total = loop {
                match s
                    .next()
                    .await
                    .map_err(|e| McpError::new("PRICING_FAILED", e))?
                {
                    Ev::Debate(DebateEv::Seats(seats)) => {
                        Self::merge_seat_lines(&mut cli_lines, &seats);
                        Self::merge_seat_notes(&mut notes, &cli_lines, &seats);
                    }
                    Ev::Debate(DebateEv::SeatIssue { problems, .. }) => {
                        return Err(Self::seat_refusal(req, None, &cfg, &problems));
                    }
                    Ev::Debate(DebateEv::Quote {
                        quote,
                        summary: true,
                    }) => {
                        spend += paid(&quote);
                        break quote.total();
                    }
                    Ev::Debate(DebateEv::Failed(m)) => {
                        return Err(McpError::new("PRICING_FAILED", m));
                    }
                    _ => {}
                }
            };
        }
        notes.sort();
        notes.dedup();
        let worst = quote.total() + summary_total;
        let view = json!({
            "tool": req.tool.name(),
            "cliSeats": cli_lines,
            "worstCaseMicros": worst,
            "worstCaseUsd": usd(worst),
            "withCachingLikelyUsd": usd(worst),
            "typicalUsd": usd(worst),
            "stages": {
                "debate": Self::quote_lines(&quote),
                "summaryWorstCaseUsd": usd(summary_total),
            },
            "notes": notes,
            "pack": null,
            "fit": {"ok": true, "applied": null},
            "debaterA": setup.a, "debaterB": setup.b, "judge": setup.judge, "rounds": setup.rounds,
            "summarize": summarize,
        });
        Ok(Priced {
            session: s,
            view,
            worst,
            spend,
            expected: 0,
            cfg,
            pack: None,
        })
    }

    // ---- money gates ----

    fn daily(&self) -> (Micros, Micros) {
        let spent = lock(&self.ledger).spent();
        (spent, money::usd_up(self.cfg.daily_max_usd))
    }

    fn blockers(&self, req: &Req, worst: Micros) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        let max = req.max_usd.map(money::usd_up);
        let held = self.over_confirm_line(worst);
        if held {
            out.push((
                "NEEDS_SELF_CONFIRM",
                format!(
                    "The worst case {} is above SQUAD_CONFIRM_USD ({}). A run this large starts only when the server was started with --allow-self-confirm, and a receipt_id does not change that. Nothing was started. Next: {}",
                    money::fmt_usd(worst),
                    money::fmt_usd(money::usd_up(self.opts.confirm_usd)),
                    self_confirm_advice(worst, money::usd_up(self.opts.confirm_usd))
                ),
            ));
        }
        // Plan seats start only with a ceiling, even one of $0.
        let seats_need_one = req.quoting && self.opts.allow_cli && self.plan_seats_asked(req);
        match max {
            None if worst > 0 || seats_need_one => out.push((
                "MAX_USD_REQUIRED",
                format!(
                    "No max_usd was given, so this is a quote only. The complete worst case is {}; {}",
                    money::fmt_usd(worst),
                    if held {
                        "a max_usd alone will not start it (see NEEDS_SELF_CONFIRM)."
                    } else {
                        "pass max_usd of at least that to start."
                    }
                ),
            )),
            Some(max) if worst > max => out.push((
                "OVER_MAX_USD",
                format!(
                    "The complete worst case, retries included, is {}, above your max_usd of {}. Nothing was started.",
                    money::fmt_usd(worst),
                    money::fmt_usd(max)
                ),
            )),
            _ => {}
        }
        let (spent, cap) = self.daily();
        if spent.saturating_add(worst) > cap {
            out.push((
                "DAILY_CAP",
                money::Refusal::DailyCap {
                    spent,
                    cap,
                    needs: worst,
                }
                .to_string(),
            ));
        }
        out
    }

    fn over_confirm_line(&self, worst: Micros) -> bool {
        worst > money::usd_up(self.opts.confirm_usd) && !self.opts.allow_self_confirm
    }

    /// The worst case of a request that would start as it stands, else None.
    async fn startable(&self, req: &Req) -> Option<Micros> {
        let mut req = req.clone();
        // A ceiling at the line prices plan seats the way the start will.
        req.max_usd = Some(self.opts.confirm_usd);
        let worst = self.price(&req).await.ok()?.ok()?.worst;
        self.blockers(&req, worst).is_empty().then_some(worst)
    }

    /// The largest smaller version of a held request that would start: the arguments to
    /// change and its worst case.
    async fn smaller_that_starts(&self, req: &Req) -> Option<(Value, Micros)> {
        let Spec::Debate { setup, summarize } = &req.spec else {
            if !req.blow() {
                return None;
            }
            let worst = self.startable(&req.without_blow()).await?;
            return Some((json!({"blow_it_up": false}), worst));
        };
        // Fewer rounds cost less, so search for the most that fit without a summary.
        let (mut low, mut high) = (1, setup.rounds - usize::from(!summarize));
        let mut best = None;
        while low <= high {
            let rounds = (low + high) / 2;
            match self.startable(&req.debate_of(rounds, false)).await {
                Some(worst) => {
                    best = Some((rounds, worst));
                    low = rounds + 1;
                }
                None => high = rounds - 1,
            }
        }
        let (rounds, worst) = best?;
        if *summarize
            && rounds < setup.rounds
            && let Some(worst) = self.startable(&req.debate_of(rounds, true)).await
        {
            return Some((json!({"rounds": rounds, "summarize": true}), worst));
        }
        Some((json!({"rounds": rounds, "summarize": false}), worst))
    }

    /// When the run is held at the confirm line, say which smaller version would start.
    async fn offer_smaller(
        &self,
        req: &Req,
        blockers: &mut [(&'static str, String)],
        view: &mut Value,
    ) {
        let Some((_, message)) = blockers
            .iter_mut()
            .find(|(code, _)| *code == "NEEDS_SELF_CONFIRM")
        else {
            return;
        };
        let Some((change, worst, whole)) = self.offer_that_starts(req).await else {
            view["smallerThatStarts"] = Value::Null;
            return;
        };
        let words = change
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        if let Some(at) = message.find("Next:") {
            message.truncate(at);
        }
        let what = if whole {
            "plan seats were not priced without max_usd, and with it the whole job would start. Get the user's yes (recommended)"
        } else {
            "offer the user the smaller version that would start (recommended)"
        };
        message.push_str(&format!(
            "Next: {what}: squad_quote with {words} (worst case {}), or ask them to restart the server with --allow-self-confirm.",
            money::fmt_usd(worst)
        ));
        if whole && let Some((_, text)) = blockers.iter_mut().find(|b| b.0 == "MAX_USD_REQUIRED") {
            *text = "No max_usd was given, so this is a quote only, priced on OpenRouter. See NEEDS_SELF_CONFIRM.".into();
        }
        view["smallerThatStarts"] =
            json!({"args": change, "worstCaseUsd": usd(worst), "max_usd": usd(worst)});
    }

    /// The arguments to add to a held request so that it starts, its worst case, and whether
    /// it is still the whole job.
    async fn offer_that_starts(&self, req: &Req) -> Option<(Value, Micros, bool)> {
        let design = matches!(req.spec, Spec::Design { .. });
        let mut base = req.clone();
        // Seats the operator switched off would refuse the max_usd offered here.
        let drop_seats = self.opts.allow_cli && self.cfg.cli.off && req.use_cli_seats && !design;
        base.use_cli_seats &= !drop_seats;
        // Asked-for seats are priced only with a ceiling: the whole job may start on them.
        let whole = if self.seats_left_unpriced(req) {
            self.startable(&base).await
        } else {
            None
        };
        let (mut change, worst) = match whole {
            Some(worst) => (json!({}), worst),
            None => self.smaller_that_starts(&base).await?,
        };
        if drop_seats {
            change["use_cli_seats"] = json!(false);
        }
        change["max_usd"] = json!(usd(worst));
        Some((change, worst, whole.is_some()))
    }

    fn gate_json(&self, req: &Req, worst: Micros, blockers: &[(&'static str, String)]) -> Value {
        let (spent, cap) = self.daily();
        let threshold = money::usd_up(self.opts.confirm_usd);
        json!({
            "maxUsd": req.max_usd,
            "confirm": {
                "thresholdUsd": self.opts.confirm_usd,
                "aboveThreshold": worst > threshold,
                "selfConfirmEnabled": self.opts.allow_self_confirm,
            },
            "dailyCap": {
                "capUsd": usd(cap), "spentUsd": usd(spent),
                "remainingUsd": usd(cap.saturating_sub(spent)),
                "fits": spent.saturating_add(worst) <= cap,
            },
            "blockers": blockers.iter().map(|(c, m)| json!({"code": c, "message": m})).collect::<Vec<_>>(),
        })
    }

    fn new_receipt(&self, fingerprint: String, worst: Micros) -> String {
        let id = format!("rc-{}", hex(10));
        let mut receipts = lock(&self.receipts);
        receipts.retain(|_, r| !r.used && r.made.elapsed() < RECEIPT_TTL);
        receipts.insert(
            id.clone(),
            Receipt {
                fingerprint,
                worst,
                made: Instant::now(),
                used: false,
            },
        );
        id
    }

    fn too_many() -> McpError {
        McpError::new(
            "TOO_MANY_RUNS",
            format!(
                "{MAX_ACTIVE_RUNS} runs are already in progress. Wait for one to end or cancel one."
            ),
        )
    }

    fn check_slots(&self) -> Result<(), McpError> {
        let active = lock(&self.runs).iter().filter(|r| !r.is_terminal()).count();
        if active >= MAX_ACTIVE_RUNS {
            return Err(Self::too_many());
        }
        Ok(())
    }

    /// Validate and mark a receipt used under one lock.
    fn take_receipt(&self, id: &str, fingerprint: &str, worst: Micros) -> Result<(), McpError> {
        let mut receipts = lock(&self.receipts);
        let bad = |why: &str| {
            McpError::new(
                "RECEIPT_INVALID",
                format!("receipt_id {id}: {why}. Ask squad_quote for a new one."),
            )
        };
        let r = receipts
            .get_mut(id)
            .ok_or_else(|| bad("unknown or expired"))?;
        if r.used {
            return Err(bad("already used"));
        }
        if r.made.elapsed() >= RECEIPT_TTL {
            return Err(bad("expired"));
        }
        if r.fingerprint != fingerprint {
            return Err(bad("it was issued for different arguments"));
        }
        if worst > r.worst {
            return Err(bad("the price rose since the quote"));
        }
        r.used = true;
        Ok(())
    }

    fn untake_receipt(&self, id: Option<&str>) {
        if let Some(id) = id
            && let Some(r) = lock(&self.receipts).get_mut(id)
        {
            r.used = false;
        }
    }

    fn check_receipt(&self, id: &str, fingerprint: &str, worst: Micros) -> Result<(), McpError> {
        let receipts = lock(&self.receipts);
        let bad = |why: &str| {
            McpError::new(
                "RECEIPT_INVALID",
                format!("receipt_id {id}: {why}. Ask squad_quote for a new one."),
            )
        };
        let r = receipts.get(id).ok_or_else(|| bad("unknown or expired"))?;
        if r.used {
            return Err(bad("already used"));
        }
        if r.made.elapsed() >= RECEIPT_TTL {
            return Err(bad("expired"));
        }
        if r.fingerprint != fingerprint {
            return Err(bad("it was issued for different arguments"));
        }
        if worst > r.worst {
            return Err(bad(&format!(
                "the price rose from {} to {} since the quote",
                money::fmt_usd(r.worst),
                money::fmt_usd(worst)
            )));
        }
        Ok(())
    }

    // ---- tools ----

    /// `squad_quote`: price a tool call, read-only.
    pub async fn quote(&self, args: QuoteArgs) -> Result<Value, McpError> {
        let tool = Tool::from_name(&args.tool).ok_or_else(|| {
            McpError::new(
                "INVALID_ARGUMENT",
                "tool must be one of squad_plan_idea, squad_plan_feature, squad_code_review, squad_design_review, squad_debate.",
            )
        })?;
        let mut req = self.parse(tool, args.args)?;
        req.quoting = true;
        match self.price(&req).await? {
            Err(view) => Ok(view),
            Ok(priced) => {
                let (mut view, worst) = (priced.view, priced.worst);
                let mut blockers = self.blockers(&req, worst);
                self.offer_smaller(&req, &mut blockers, &mut view).await;
                let gates = self.gate_json(&req, worst, &blockers);
                for (k, v) in gates.as_object().into_iter().flatten() {
                    view[k] = v.clone();
                }
                // A quote with no ceiling still shows what it would take to start.
                let only_ceiling = blockers.iter().all(|(c, _)| *c == "MAX_USD_REQUIRED");
                view["wouldStart"] = json!(blockers.is_empty());
                let held = self.over_confirm_line(worst);
                view["startWith"] = json!({"max_usd": usd(worst), "needsSelfConfirm": held, "onlyMissingCeiling": only_ceiling && !blockers.is_empty()});
                view["receiptNote"] = if held {
                    json!(
                        "No receipt: this server refuses a run this large, and a receipt would not change that."
                    )
                } else {
                    view["receiptId"] =
                        json!(self.new_receipt(self.fingerprint(&req).await, worst));
                    json!(
                        "One use, 15 minutes, bound to these exact arguments. Pass it as receipt_id on the start call."
                    )
                };
                Ok(view)
            }
        }
    }

    fn claim(&self, req: &Req, fp: String) -> Result<Option<RequestGuard<'_>>, McpError> {
        let Some(id) = &req.request_id else {
            return Ok(None);
        };
        let mut requests = lock(&self.requests);
        match requests.get(id) {
            Some(RequestSlot::Started(f, _)) | Some(RequestSlot::Starting(f)) if *f != fp => {
                Err(McpError::new(
                    "REQUEST_ID_REUSED",
                    format!("request_id {id} was already used with different arguments."),
                ))
            }
            Some(RequestSlot::Starting(_)) => Err(McpError::new(
                "REQUEST_IN_PROGRESS",
                format!("request_id {id} is being started by another call; retry in a moment."),
            )),
            Some(RequestSlot::Started(_, run)) => Err(McpError::new("REPLAY", run.clone())),
            None => {
                requests.insert(id.clone(), RequestSlot::Starting(fp));
                Ok(Some(RequestGuard {
                    backend: self,
                    id: id.clone(),
                    done: false,
                }))
            }
        }
    }

    pub fn find_run(&self, id: &str) -> Option<Arc<RunHandle>> {
        lock(&self.runs).iter().find(|r| r.id == id).cloned()
    }

    /// Start a paid tool. Returns the response value and, for a run that started, its handle.
    pub async fn start(
        &self,
        tool: Tool,
        args: Value,
    ) -> Result<(Value, Option<Arc<RunHandle>>), McpError> {
        let req = self.parse(tool, args)?;
        let fingerprint = self.fingerprint(&req).await;
        let mut guard = match self.claim(&req, fingerprint.clone()) {
            Ok(g) => g,
            Err(e) if e.code == "REPLAY" => {
                let run = self.find_run(&e.message).ok_or_else(|| {
                    McpError::new(
                        "NOT_FOUND",
                        "The run for this request_id is no longer held in memory.",
                    )
                })?;
                return Ok((
                    json!({"runId": run.id, "status": run.status().word(), "tool": run.tool, "idempotentReplay": true,
                           "note": "This request_id already started this run; no second run was created."}),
                    Some(run),
                ));
            }
            Err(e) => return Err(e),
        };
        self.check_slots()?;
        if let Some(id) = &req.receipt_id {
            self.check_receipt(id, &fingerprint, 0)?;
        }
        let priced = match self.price(&req).await? {
            Err(view) => {
                return Err(McpError::new(
                    "FIT_PROBLEM",
                    format!(
                        "fit was \"{}\" and it cannot resolve this. {}",
                        match req.fit() {
                            FitChoice::Fail => "fail",
                            FitChoice::Swap => "swap",
                            FitChoice::NoTests => "no_tests",
                        },
                        view["blockers"][0]["message"].as_str().unwrap_or(
                            "A model's context window cannot hold the code pack. Narrow it with focus."
                        )
                    ),
                )
                .with(view));
            }
            Ok(p) => p,
        };
        let worst = priced.worst;
        if let Some(id) = &req.receipt_id {
            self.check_receipt(id, &fingerprint, worst)?;
        }
        let mut view = priced.view.clone();
        let mut blockers = self.blockers(&req, worst);
        self.offer_smaller(&req, &mut blockers, &mut view).await;
        let gates = self.gate_json(&req, worst, &blockers);
        for (k, v) in gates.as_object().into_iter().flatten() {
            view[k] = v.clone();
        }
        // Without a ceiling a paid run is a quote only; that is an answer, not an error.
        if blockers.len() == 1 && blockers[0].0 == "MAX_USD_REQUIRED" {
            view["started"] = json!(false);
            view["wouldStart"] = json!(false);
            view["receiptId"] = json!(self.new_receipt(fingerprint.clone(), worst));
            view["message"] = json!(blockers[0].1);
            return Ok((view, None));
        }
        if let Some((code, message)) = blockers.first() {
            let code: &'static str = code;
            return Err(McpError::new(code, message.clone()).with(json!({"quote": view})));
        }
        // Check and mark the receipt under one lock, so two starts cannot both use it.
        if let Some(id) = &req.receipt_id {
            self.take_receipt(id, &fingerprint, worst)?;
        }
        // The run's ceiling: max_usd, else the quote itself (never none), and without
        // --allow-self-confirm never above SQUAD_CONFIRM_USD, which stages priced at run time
        // must also respect.
        let mut ceiling = req.max_usd.map_or(worst, money::usd_up);
        if !self.opts.allow_self_confirm {
            ceiling = ceiling.min(money::usd_up(self.opts.confirm_usd));
        }
        let max_micros = Some(ceiling);
        let run_id = format!("run-{}", hex(6));
        let lanes: Vec<Lane> = match &req.spec {
            Spec::Debate { .. } => Vec::new(),
            _ => priced
                .cfg
                .members
                .iter()
                .map(|m| Lane {
                    nick: m.nick.clone(),
                    model: m.model.clone(),
                    state: "waiting".into(),
                    reason: None,
                })
                .collect(),
        };
        let handle = RunHandle::new(run_id.clone(), tool.name(), max_micros, worst, lanes);
        {
            // Count and push under one lock: the early check is only a quick refusal.
            let mut runs = lock(&self.runs);
            let active = runs.iter().filter(|r| !r.is_terminal()).count();
            if active >= MAX_ACTIVE_RUNS {
                drop(runs);
                self.untake_receipt(req.receipt_id.as_deref());
                return Err(Self::too_many());
            }
            runs.push(handle.clone());
        }
        handle.note(
            "started",
            format!("Run started; worst case {}.", money::fmt_usd(worst)),
        );
        match req.spec.clone() {
            Spec::Debate { setup, summarize } => {
                // `price_debate` left the debate pending; the driver approves it.
                let plan = DebateDrive {
                    allow_openrouter_fallback: req.allow_openrouter_fallback,
                    setup,
                    summarize,
                    routed: !priced.cfg.cli.off
                        && priced.view["cliSeats"]
                            .as_array()
                            .is_some_and(|lines| !lines.is_empty()),
                    base: self.cwd.clone(),
                };
                tokio::spawn(runs::drive_debate(handle.clone(), priced.session, plan));
            }
            _ => {
                let plan = PrdDrive {
                    cfg: priced.cfg.clone(),
                    mode: match &req.spec {
                        Spec::Feature { .. } => Mode::Feature,
                        Spec::Review { .. } => Mode::Review,
                        Spec::Design { .. } => Mode::Design,
                        _ => Mode::Plan,
                    },
                    blow: req.blow(),
                    fit: req.fit(),
                    expected: priced.expected,
                    pack: priced.pack.clone(),
                };
                tokio::spawn(runs::drive_prd(handle.clone(), priced.session, plan));
            }
        }
        if let Some(g) = &mut guard {
            g.commit(&run_id);
        }
        view["started"] = json!(true);
        view["runId"] = json!(run_id);
        view["status"] = json!("running");
        view["next"] = json!(
            "Call squad_run_status with this runId and wait_seconds (240 in Claude Code; 50 where the client cuts calls after a minute, as Codex does by default) until the run ends, then read squad_run_result. wait: true on the start call also works, if the client keeps a call open for the whole run."
        );
        Ok((view, Some(handle)))
    }

    pub fn run_status(&self, id: &str) -> Result<Value, McpError> {
        match self.find_run(id) {
            Some(run) => Ok(run.status_json(false)),
            None => saved_status(&self.cwd, id),
        }
    }

    pub fn run_result(&self, id: &str) -> Result<Value, McpError> {
        self.run_result_with(id, false)
    }

    /// The result with the short facts in `atAGlance`; long texts are cut unless `full_text`.
    pub fn run_result_with(&self, id: &str, full_text: bool) -> Result<Value, McpError> {
        let mut result = self.stored_result(id)?;
        result["atAGlance"] = at_a_glance(&result);
        if !full_text {
            cut_long_texts(&mut result);
        }
        Ok(result)
    }

    fn stored_result(&self, id: &str) -> Result<Value, McpError> {
        match self.find_run(id) {
            Some(run) => match run.result_value() {
                Some(mut result) => {
                    result["runId"] = json!(run.id);
                    Ok(result)
                }
                None => Err(McpError::new(
                    "NOT_READY",
                    format!(
                        "Run {id} is still {}.",
                        run.status_json(false)["phase"]
                            .as_str()
                            .unwrap_or("running")
                    ),
                )
                .with(run.status_json(false))),
            },
            None => saved_result(&self.cwd, id),
        }
    }

    pub async fn run_cancel(&self, id: &str) -> Result<Value, McpError> {
        let run = self
            .find_run(id)
            .ok_or_else(|| McpError::new("NOT_FOUND", format!("No run {id} in this server. Next: list runs with squad_runs_list and pass one of its runId values.")))?;
        if run.is_terminal() {
            return Ok(
                json!({"runId": id, "status": run.status().word(), "note": "The run had already ended."}),
            );
        }
        run.request_cancel();
        let mut rx = run.subscribe();
        let wait = async {
            while !run.is_terminal() {
                if rx.changed().await.is_err() {
                    break;
                }
            }
        };
        let _ = tokio::time::timeout(Duration::from_secs(10), wait).await;
        let status = if run.is_terminal() {
            run.status().word()
        } else {
            "cancelling"
        };
        Ok(json!({
            "runId": id, "status": status,
            "note": "Writers that were running were stopped and unstarted reservations released. A call already in flight finishes and is billed.",
            "spentUsd": usd(run.spent()),
        }))
    }

    pub fn runs_list(&self) -> Value {
        let mut live: Vec<Value> = lock(&self.runs)
            .iter()
            .rev()
            .map(|r| {
                let s = r.status_json(false);
                json!({"runId": s["runId"], "tool": s["tool"], "status": s["status"], "phase": s["phase"], "startedAt": s["startedAt"], "spentUsd": s["spentUsd"], "folder": s["folder"]})
            })
            .collect();
        live.extend(saved_list(&self.cwd));
        json!({"runs": live})
    }

    pub async fn roster(&self) -> Result<Value, McpError> {
        let http = openrouter::http_client().map_err(|e| McpError::new("INTERNAL", e))?;
        let catalog = openrouter::fetch_catalog(&http, &self.cfg).await;
        let describe = |role: &str, nick: Option<&str>, model: &str| {
            let mut v = json!({"role": role, "nick": nick, "model": model});
            match catalog.as_ref().ok().and_then(|c| c.0.get(model)) {
                Some(i) => {
                    v["priced"] = json!(true);
                    v["promptUsdPerMillion"] = json!(openrouter::per_million(i.prompt));
                    v["outputUsdPerMillion"] = json!(openrouter::per_million(i.output_rate()));
                    v["contextTokens"] = json!(i.context_length);
                    v["maxOutputTokens"] = json!(i.max_completion);
                    v["vision"] = json!(i.vision);
                    v["reasoning"] = json!(i.supports_reasoning);
                    v["cacheReadUsdPerMillion"] =
                        json!(i.cache_read_rate().map(openrouter::per_million));
                }
                None => v["priced"] = json!(false),
            }
            v
        };
        let mut models: Vec<Value> = self
            .cfg
            .members
            .iter()
            .map(|m| describe("writer", Some(&m.nick), &m.model))
            .collect();
        models.push(describe("leader", None, &self.cfg.leader));
        models.push(describe("format", None, &self.cfg.format_model));
        for f in &self.cfg.fallback_models {
            models.push(describe("fallback", None, f));
        }
        let d = rules::Defaults::resolve(|k| setting(&self.cfg, k));
        let (spent, cap) = self.daily();
        let mut view = json!({
            "models": models,
            "catalogError": catalog.as_ref().err(),
            "debateDefaults": {"modelA": d.ids[0], "modelB": d.ids[1], "judge": d.ids[2], "rounds": d.rounds},
            "dailyBudget": {"capUsd": usd(cap), "spentUsd": usd(spent), "remainingUsd": usd(cap.saturating_sub(spent))},
            "confirmThresholdUsd": self.opts.confirm_usd,
            "selfConfirmEnabled": self.opts.allow_self_confirm,
            "cliAllowed": self.opts.allow_cli && !self.cfg.cli.off,
            "cliSeats": self.cfg.seats.iter().filter(|_| self.opts.allow_cli && !self.cfg.cli.off).map(|(seat, kind)| json!({"seat":seat,"kind":kind.bin_name()})).collect::<Vec<_>>(),
            "allowedPaths": self.allow.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
            "tools": ["squad_plan_idea", "squad_plan_feature", "squad_code_review", "squad_design_review", "squad_debate"],
            "notYetBuilt": [],
        });
        if !self.opts.allow_cli {
            view.as_object_mut().unwrap().remove("cliAllowed");
            view.as_object_mut().unwrap().remove("cliSeats");
        }
        Ok(view)
    }

    /// Stop every run that is still going (the server is shutting down).
    pub async fn shutdown(&self) {
        let runs: Vec<_> = lock(&self.runs)
            .iter()
            .filter(|r| !r.is_terminal())
            .cloned()
            .collect();
        for run in &runs {
            run.request_cancel();
        }
        for run in runs {
            let mut rx = run.subscribe();
            let wait = async {
                while !run.is_terminal() {
                    if rx.changed().await.is_err() {
                        break;
                    }
                }
            };
            let _ = tokio::time::timeout(Duration::from_secs(5), wait).await;
        }
    }
}

struct RequestGuard<'a> {
    backend: &'a Backend,
    id: String,
    done: bool,
}
impl RequestGuard<'_> {
    fn commit(&mut self, run_id: &str) {
        let mut requests = lock(&self.backend.requests);
        if let Some(RequestSlot::Starting(fp)) = requests.remove(&self.id) {
            requests.insert(self.id.clone(), RequestSlot::Started(fp, run_id.to_owned()));
        }
        self.done = true;
    }
}
impl Drop for RequestGuard<'_> {
    fn drop(&mut self) {
        if !self.done {
            lock(&self.backend.requests).remove(&self.id);
        }
    }
}

// ---- runs saved on disk by an earlier process ----

fn saved_dir(base: &Path, id: &str) -> Result<(bool, PathBuf), McpError> {
    let rest = id
        .strip_prefix("saved:")
        .ok_or_else(|| McpError::new("NOT_FOUND", format!("No run {id}. Next: list runs with squad_runs_list and pass one of its runId values.")))?;
    let (kind, name) = rest
        .split_once('/')
        .ok_or_else(|| McpError::new("NOT_FOUND", format!("No run {id}. Next: list runs with squad_runs_list and pass one of its runId values.")))?;
    let debate = match kind {
        "prds" => false,
        "debates" => true,
        _ => {
            return Err(McpError::new(
                "NOT_FOUND",
                format!(
                    "No run {id}. Next: list runs with squad_runs_list and pass one of its runId values."
                ),
            ));
        }
    };
    if name.is_empty() || name.contains(['/', '\\', '\0']) || name == "." || name == ".." {
        return Err(McpError::new(
            "NOT_FOUND",
            format!(
                "No run {id}. Next: list runs with squad_runs_list and pass one of its runId values."
            ),
        ));
    }
    let dir = base
        .join(if debate {
            "squad-debates"
        } else {
            "squad-prds"
        })
        .join(name);
    if dir.is_dir() {
        Ok((debate, dir))
    } else {
        Err(McpError::new(
            "NOT_FOUND",
            format!(
                "No saved run {id} under {}. Next: list runs with squad_runs_list and pass one of its runId values.",
                base.display()
            ),
        ))
    }
}

fn modified(path: &Path) -> Option<String> {
    let time = path.metadata().ok()?.modified().ok()?;
    Some(
        chrono::DateTime::<chrono::Local>::from(time)
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
    )
}

fn saved_list(base: &Path) -> Vec<Value> {
    let mut found: Vec<(std::time::SystemTime, Value)> = Vec::new();
    for (sub, debate) in [("squad-prds", false), ("squad-debates", true)] {
        for entry in std::fs::read_dir(base.join(sub))
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = entry.path();
            let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
                continue;
            };
            let Some(time) = path.metadata().ok().and_then(|m| m.modified().ok()) else {
                continue;
            };
            if !path.is_dir() {
                continue;
            }
            let mode = if debate {
                "debate".to_owned()
            } else {
                files::read_code_info(&path).map_or("plan".to_owned(), |c| c.mode)
            };
            found.push((
                time,
                json!({
                    "runId": format!("saved:{}/{name}", if debate { "debates" } else { "prds" }),
                    "tool": match mode.as_str() { "review" => "squad_code_review", "design" => "squad_design_review", "feature" => "squad_plan_feature", "debate" => "squad_debate", _ => "squad_plan_idea" },
                    "status": "saved", "mode": mode, "folder": path.display().to_string(),
                    "startedAt": modified(&path),
                }),
            ));
        }
    }
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    found.into_iter().take(50).map(|f| f.1).collect()
}

fn saved_status(base: &Path, id: &str) -> Result<Value, McpError> {
    let (debate, dir) = saved_dir(base, id)?;
    Ok(
        json!({"runId": id, "status": "saved", "mode": if debate { "debate" } else { "prd" }, "folder": dir.display().to_string(), "modifiedAt": modified(&dir), "note": "Saved by an earlier server process; read it with squad_run_result.", "next": format!("Call squad_run_result with run_id \"{id}\". (recommended)")}),
    )
}

fn saved_result(base: &Path, id: &str) -> Result<Value, McpError> {
    let (debate, dir) = saved_dir(base, id)?;
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let read = |p: &Path| std::fs::read_to_string(p).ok();
    if debate {
        let log = dir.join(format!("{name}-debate-log.md"));
        let summary = dir.join(format!("{name}-debate-summary.md"));
        return Ok(json!({
            "runId": id, "status": "saved", "mode": "debate", "folder": dir.display().to_string(),
            "logPath": log.is_file().then(|| log.display().to_string()), "logText": read(&log),
            "summaryPath": summary.is_file().then(|| summary.display().to_string()), "summaryText": read(&summary),
        }));
    }
    let candidates = [
        dir.join(format!("{name}.prd.md")),
        dir.join(format!("{name}-ultimate-v2.prd.md")),
        dir.join(format!("{name}-ultimate.prd.md")),
    ];
    let final_path = candidates.iter().find(|p| p.is_file());
    let costs: Option<files::RunCosts> =
        read(&dir.join("run.json")).and_then(|t| serde_json::from_str(&t).ok());
    Ok(json!({
        "runId": id, "status": "saved", "mode": costs.as_ref().and_then(|c| c.code.as_ref()).map_or("plan", |c| c.mode.as_str()),
        "folder": dir.display().to_string(),
        "finalPath": final_path.map(|p| p.display().to_string()),
        "finalText": final_path.and_then(|p| read(p)),
        "costUsd": costs.as_ref().map(|c| usd(c.total_micros)),
        "findings": costs.as_ref().and_then(|c| c.blow).map(|b| json!({"found": b.found, "accepted": b.accepted, "rejected": b.rejected, "merged": b.merged, "other": b.other, "patchedSections": b.patched})),
        "notice": "This is a proposal written by models. It is not evidence that anything was built or tested.",
    }))
}

/// What a reader needs first. Keys are sent sorted, so this name puts it at the top.
fn at_a_glance(result: &Value) -> Value {
    let mut glance = json!({});
    for key in [
        "status",
        "finalPath",
        "summaryPath",
        "logPath",
        "winner",
        "costUsd",
        "warnings",
    ] {
        if !result[key].is_null() {
            glance[key] = result[key].clone();
        }
    }
    if result["findings"].is_object() {
        glance["findings"] = json!({"accepted": result["findings"]["accepted"], "rejected": result["findings"]["rejected"]});
    }
    let Some(members) = result["members"].as_array() else {
        return glance;
    };
    let (mut finished, mut sat_out) = (Vec::new(), Vec::new());
    for m in members {
        if m["failed"].is_null() && !m["path"].is_null() {
            finished.push(m["nick"].clone());
        } else {
            let why = m["failed"].as_str().unwrap_or("did not write");
            sat_out.push(json!({"nick": m["nick"], "stage": "writing", "why": why}));
        }
    }
    for a in result["attackers"].as_array().into_iter().flatten() {
        if a["state"] == "skipped" || a["state"] == "failed" {
            let why = a["reason"].as_str().or(a["state"].as_str());
            sat_out.push(json!({"nick": a["nick"], "stage": "attack", "why": why}));
        }
    }
    glance["finished"] = json!(finished);
    glance["satOut"] = json!(sat_out);
    glance
}

/// What a coding agent can read in one answer; the whole text is always in the saved file.
const RESULT_TEXT_CHARS: usize = 40_000;

/// Cut the long texts to one shared budget, the most useful first.
fn cut_long_texts(result: &mut Value) {
    let mut left = RESULT_TEXT_CHARS;
    for (text, path) in [
        ("finalText", "finalPath"),
        ("summaryText", "summaryPath"),
        ("logText", "logPath"),
    ] {
        let Some(whole) = result[text].as_str() else {
            continue;
        };
        let Some((end, _)) = whole.char_indices().nth(left) else {
            left -= whole.chars().count();
            continue;
        };
        let head = &whole[..end];
        let head = &head[..head.rfind('\n').unwrap_or(end)];
        left -= head.chars().count();
        let file = result[path].as_str().unwrap_or("the run folder");
        let cut = format!(
            "{head}\n\n[cut here, the rest is in {file}. Next: read that file (recommended), or call squad_run_result again with full_text: true.]"
        );
        result[text] = json!(cut);
        result["textCut"] = json!(true);
    }
}

/// A ledger on disk, as the TUI opens it.
pub fn open_ledger(cfg: &Config) -> SharedLedger {
    Arc::new(Mutex::new(Ledger::open(&cfg.data_dir)))
}

#[cfg(all(test, unix))]
mod cli_seat_gate_tests {
    use super::*;
    #[tokio::test]
    async fn configured_debate_and_leader_seats_keep_mcp_original_pricing_and_return() {
        let t = tempfile::tempdir().unwrap();
        let server =
            crate::engine::cli_test_support::OfflineServer::start(&["test/a", "test/b", "test/j"])
                .await;
        let env = [
            ("OPENROUTER_API_KEY".into(), "synthetic-key".into()),
            ("HOME".into(), t.path().display().to_string()),
            ("SQUAD_DEBATE_SEAT_A".into(), "muse".into()),
            ("SQUAD_LEADER_SEAT".into(), "claude".into()),
            ("SQUAD_LEADER".into(), "test/j".into()),
        ]
        .into();
        let mut cfg = config::from_entries(&[], &env, None).unwrap();
        cfg.base_url = server.base_url.clone();
        cfg.leader = "test/j".into();
        assert!(!cfg.seats.is_empty());
        let backend = Backend::new(
            cfg,
            t.path().into(),
            Arc::new(Mutex::new(Ledger::in_memory())),
            Options::default(),
        )
        .unwrap();
        let setup = Setup {
            prompt: "Tabs or spaces?".into(),
            a: "test/a".into(),
            b: "test/b".into(),
            judge: "test/j".into(),
            rounds: 1,
        };
        let req = Req {
            tool: Tool::Debate,
            spec: Spec::Debate {
                setup: setup.clone(),
                summarize: true,
            },
            max_usd: None,
            use_cli_seats: false,
            allow_openrouter_fallback: false,
            request_id: None,
            receipt_id: None,
            wait: false,
            quoting: false,
        };
        let priced = tokio::time::timeout(
            Duration::from_secs(10),
            backend.price_debate(&req, &setup, true),
        )
        .await
        .expect("MCP pricing must return without recovery")
        .unwrap();
        assert!(backend.cfg.cli.off);
        assert!(priced.worst > 0);
        for model in ["test/a", "test/b", "test/j"] {
            assert_eq!(server.chat_requests(model), 0);
        }
    }
    #[test]
    fn constructor_forces_cli_seats_off() {
        let t = tempfile::tempdir().unwrap();
        let env = [
            ("OPENROUTER_API_KEY".into(), "fixture-abcdefgh".into()),
            ("HOME".into(), t.path().display().to_string()),
        ]
        .into();
        let cfg = config::from_entries(&[], &env, None).unwrap();
        assert!(!cfg.cli.off);
        let backend = Backend::new(
            cfg,
            t.path().into(),
            Arc::new(Mutex::new(crate::money::Ledger::in_memory())),
            Options::default(),
        )
        .unwrap();
        assert!(backend.cfg.cli.off);
    }
}

#[cfg(all(test, unix))]
#[path = "cli_seats_tests.rs"]
mod cli_seats_tests;
