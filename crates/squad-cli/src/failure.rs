//! The CLI error boundary. Public causes carry closed source facts.
//! Private diagnostics never become PublicCause. The legacy render adapter is
//! retained for older core/TUI interfaces documented in the reconciliation report.
use squad_protocol::ErrorCode;

/// Closed local vocabulary. Adding a public cause requires a source review here;
/// neither diagnostics nor Display/Debug implementations can create one.
#[derive(Clone, Copy, Debug)]
pub enum PublicPhrase {
    Fullscreen,
    Plain,
    HeadlessJson,
    PaidConfirmation,
    StartOver,
    PlanPing,
    PlanQuestionReview,
    PlanQuestionCeiling,
    PlanQuestionChanged,
    PlanPricingReview,
    PingQuestionReview,
    ApprovalQuoteRejected,
    ContestDraftReview,
    PingNoWait,
    ProofCancelled,
    TooManyQuotes,
    QuoteCeiling,
    BudgetPing,
    DeleteConfirmation,
    NoSessions,
    NoSuchSession,
    ShortSelector,
    AmbiguousSelector,
    MissingSelector,
    InvalidSessionName,
    DamagedSession,
    SessionBusy,
    SessionPermission,
    RetainedLedger,
    ThemeName,
    ThemeSource,
    ThemeColour,
    ThemeExists,
    ThemeStorage,
    DataStorage,
    SessionAccess,
    SessionDatabaseBusy,
    NewerSessionSchema,
    InvalidKey,
    NoListedPrice,
}
impl PublicPhrase {
    pub fn text(self) -> &'static str {
        use PublicPhrase::*;
        match self {
            Fullscreen => {
                "Full-screen UI unavailable: no interactive TTY. Use headless commands (recommended): squad send, squad doctor, squad sessions, squad export. Open a terminal: run squad setup. Cancel: exit without starting work."
            }
            Plain => crate::onboarding::PLAIN_HELP,
            NoListedPrice => {
                "The complete worst case cannot be bounded: a selected model has no listed price. No provider request was sent. Use a listed, priced model ID (recommended): squad catalog, then squad setup. Cancel without dispatch: keep saved results."
            }
            PaidConfirmation => {
                "Confirmation required for paid work. Review the quoted ceiling and run with --max-usd (recommended), or explicitly approve with --yes-paid. Use free models: squad setup. Cancel: no work was approved."
            }
            HeadlessJson => {
                "--json is for headless commands; MCP uses its own JSON-RPC protocol. Use a headless command (recommended): squad doctor --json. Open setup: omit --json and use a terminal. Cancel: exit."
            }
            StartOver => {
                "Start over needs a goal and a new session. New job (recommended): squad run plan --start-over '<goal>'. Resume: squad -r run plan. Cancel: retain the saved job."
            }
            QuoteCeiling => {
                "The exact quote exceeds the available --max-usd ceiling. Review a smaller request (recommended) or set a ceiling you can approve with --max-usd. Cancel: retain the session."
            }
            ContestDraftReview => {
                "This contest needs approval for the shown maximum. Run the printed command (recommended) to approve and send the saved draft. Cancel: keep the draft without running the contest."
            }
            ApprovalQuoteRejected => {
                "The exact quote could not be approved. Review a fresh quote (recommended) or choose cheaper work. Cancel: retain the session."
            }
            ProofCancelled => "Model proof cancelled. No proof calls were started.",
            PingNoWait => {
                "Model checks cannot use --no-wait. Wait for the checks (recommended): squad send /ping. Cancel: leave the session without running checks."
            }
            TooManyQuotes => {
                "You can quote at most 12 saved messages. Remove extra --quote references (recommended), then retry. Cancel: keep the saved messages."
            }
            PingQuestionReview => {
                "The model checks need approval for the shown maximum. Review a fresh quote and approve once (recommended): squad -r ping --yes. Cancel: keep the session without running these checks."
            }
            PlanQuestionCeiling => {
                "This quote is above the remaining plan ceiling or its receipt does not carry a compatible limit. Keep the plan paused (recommended) and review the price. Inspect completed work: squad -r export room. Cancel: retain the saved plan."
            }
            PlanQuestionReview => {
                "This stage needs approval for the exact quote. Resume and approve one quote (recommended): squad -r run plan --yes --max-usd <cap>. Inspect completed work: squad -r export room."
            }
            PlanPricingReview => {
                "The plan needs a reviewed price for the complete chain. Use a priced roster and resume with --max-usd <amount> (recommended). Explicit paid approval where the stage supports it: --yes-paid. Cancel: keep the saved plan paused."
            }
            PlanQuestionChanged => {
                "This stage returned a second quote. Review it before resuming (recommended): squad -r run plan --yes --max-usd <cap>. Inspect completed work: squad -r export room. Cancel: keep the plan paused."
            }
            PlanPing => {
                "Planning holds paid work for whole-chain review. Omit --ping (recommended). Check provider metadata separately: squad doctor --online. Cancel: retain the saved job."
            }
            BudgetPing => {
                "--max-usd excludes optional startup model checks. Budgeted send (recommended): omit --ping. Check models separately: squad doctor --online. Cancel: retain saved work."
            }
            DeleteConfirmation => {
                "Deletion needs confirmation. Use --yes (required with --json or without a terminal), or omit --json and confirm in a terminal."
            }
            NoSessions => crate::onboarding::NO_SESSIONS,
            NoSuchSession => {
                "No such session. Fix: run squad sessions to list owned sessions, or run a bare squad to start a new session."
            }
            ShortSelector => {
                "Session prefixes need at least 8 characters. Fix: run squad sessions to list owned sessions, then use a longer prefix."
            }
            AmbiguousSelector => {
                "Ambiguous session id: use a longer prefix. Fix: run squad sessions to list owned sessions."
            }
            MissingSelector => {
                "No session id supplied. Run squad sessions list and choose a UUID or unique prefix of at least 8 characters."
            }
            InvalidSessionName => {
                "Session name must contain 1 to 256 characters and no control characters."
            }
            DamagedSession => {
                "Session store is damaged or missing.\nFix: restore this store from backup, or run a bare squad to start a new session.\nRestore (recommended): restore this store from backup.\nStart fresh: run a bare squad to start a new session."
            }
            SessionBusy => {
                "Session is open in another room. Close it before deleting. Keep the session (recommended): close its other Squad process, then retry. Cancel: leave this session unchanged."
            }
            SessionPermission => {
                "The session lock could not be opened. Fix permissions (recommended): check directory ownership and permissions before retrying. Cancel: leave this session unchanged."
            }
            RetainedLedger => {
                "Retained ledger already exists; it will not be replaced. Keep data (recommended): leave this session unchanged and inspect its retained billing ledger. Recover: restore from backup before retrying. Cancel: exit."
            }
            ThemeName => "Choose a new theme name with lowercase letters, digits, - or _.",
            ThemeSource => "--from must name a built-in editor theme.",
            ThemeColour => "Theme source has an unsupported colour.",
            ThemeExists => "Theme already exists; the existing file was kept.",
            SessionAccess => {
                "Cannot access this session database or its WAL sidecars. Check permissions (recommended), allow SQLite to recover the WAL, then retry. Cancel: leave the session files unchanged."
            }
            SessionDatabaseBusy => {
                "The session database is busy or locked; its files are kept. Close the other writer (recommended), then retry. Cancel: leave the session unchanged."
            }
            NewerSessionSchema => {
                "This session uses a newer Squad schema. Use a newer Squad release (recommended), or inspect a backup without modifying this session. Cancel: leave all files unchanged."
            }
            DataStorage => {
                "Data directory is not writable or its layout is unsafe. Fix permissions and layout (recommended), or select squad --data-dir <writable-directory>. Cancel: leave saved data unchanged."
            }
            ThemeStorage => {
                "Could not create theme: the configuration destination is not writable. Choose writable configuration (recommended): set XDG_CONFIG_HOME to a writable absolute directory and retry. Repair destination: check ownership, permissions, and available space. Keep current theme: leave existing theme files unchanged."
            }
            InvalidKey => {
                "OPENROUTER_API_KEY has an invalid format. Replace the key (recommended): squad setup. Check configuration: squad doctor --env. Cancel: leave settings unchanged."
            }
        }
    }
}
#[derive(Clone, Debug)]
enum PublicFact {
    Phrase(PublicPhrase),
    Http(u16),
    Arguments(crate::args::ArgumentFailure),
    Runtime(crate::async_runtime::InvalidWorkerOverride),
    Session { id: uuid::Uuid, issue: PublicPhrase },
    Configuration(crate::configuration_failure::ConfigurationFailure),
    Theme(crate::themes::ThemeFailure),
    QuestionReview(squad_protocol::EventId),
    Reservation(crate::send::ReservationBalance),
    ProofRetirement { id: String, listed: bool },
    MissingQuote(u64),
    PlanStage(crate::plan::StageReport),
    NewerStore(std::path::PathBuf),
}
#[derive(Clone, Debug)]
/// Arbitrary diagnostics have no promotion constructor.
/// ```compile_fail
/// use squad_cli::failure::PublicCause;
/// let _ = PublicCause::local(String::from("private diagnostic"));
/// ```
/// ```compile_fail
/// use squad_cli::failure::PublicCause;
/// let _ = PublicCause::http(401, "private provider body");
/// ```
pub struct PublicCause(Box<PublicFact>);
impl PublicCause {
    pub(crate) fn plan_stage(report: crate::plan::StageReport) -> Self {
        Self(Box::new(PublicFact::PlanStage(report)))
    }
    pub fn fixed(phrase: PublicPhrase) -> Self {
        Self(Box::new(PublicFact::Phrase(phrase)))
    }
    pub fn question_review(run: squad_protocol::EventId) -> Self {
        Self(Box::new(PublicFact::QuestionReview(run)))
    }
    pub(crate) fn reservation(balance: crate::send::ReservationBalance) -> Self {
        Self(Box::new(PublicFact::Reservation(balance)))
    }
    pub(crate) fn proof_retirement(id: &str, listed: bool) -> Option<Self> {
        squad_agents::catalog::retirement::reason(id)?;
        Some(Self(Box::new(PublicFact::ProofRetirement {
            id: id.into(),
            listed,
        })))
    }
    pub(crate) fn newer_store(path: &std::path::Path) -> Self {
        Self(Box::new(PublicFact::NewerStore(path.to_owned())))
    }
    pub fn missing_quote(sequence: u64) -> Self {
        Self(Box::new(PublicFact::MissingQuote(sequence)))
    }
    pub fn http(status: u16) -> Self {
        Self(Box::new(PublicFact::Http(status)))
    }
    pub fn arguments(facts: crate::args::ArgumentFailure) -> Self {
        Self(Box::new(PublicFact::Arguments(facts)))
    }
    pub fn runtime(fact: crate::async_runtime::InvalidWorkerOverride) -> Self {
        Self(Box::new(PublicFact::Runtime(fact)))
    }
    pub fn theme(fact: crate::themes::ThemeFailure) -> Self {
        Self(Box::new(PublicFact::Theme(fact)))
    }
    pub fn configuration(fact: crate::configuration_failure::ConfigurationFailure) -> Self {
        Self(Box::new(PublicFact::Configuration(fact)))
    }
    pub fn session(session: &crate::sessions::Session, issue: PublicPhrase) -> Self {
        match uuid::Uuid::parse_str(&session.id) {
            Ok(id) => Self(Box::new(PublicFact::Session { id, issue })),
            Err(_) => Self::fixed(issue),
        }
    }
    pub(crate) fn machine_reason(&self) -> Option<&'static str> {
        match self.0.as_ref() {
            PublicFact::ProofRetirement { .. } => Some("model_retired"),
            _ => None,
        }
    }
    pub fn report(&self) -> String {
        match self.0.as_ref() {
            PublicFact::Phrase(phrase) => {
                let mut text = if matches!(phrase, PublicPhrase::Fullscreen) {
                    format!(
                        "Full-screen UI unavailable: no interactive TTY. {}",
                        crate::onboarding::TERMINAL_HELP
                    )
                } else {
                    phrase.text().to_owned()
                };
                if matches!(
                    phrase,
                    PublicPhrase::ThemeName
                        | PublicPhrase::ThemeSource
                        | PublicPhrase::ThemeColour
                        | PublicPhrase::ThemeExists
                ) {
                    text.push_str("\nReview choices (recommended): squad theme list.\nTry a new name: squad theme new <unused-name> --from dracula.\nKeep current theme: start squad without changing the theme files.");
                }
                text
            }
            PublicFact::QuestionReview(run) => format!(
                "This question needs approval for the shown maximum. From the same data directory and session, approve (recommended): squad -r send --confirm-question {run}. Cancel: squad -r send --cancel-question {run}. No work has started."
            ),
            PublicFact::Reservation(balance) => balance.report(),
            PublicFact::ProofRetirement { id, listed } => {
                squad_agents::catalog::retirement::message(
                    id,
                    &squad_agents::catalog::retirement::reason(id).unwrap_or_default(),
                    *listed,
                )
            }
            PublicFact::PlanStage(report) => report.text().to_owned(),
            PublicFact::MissingQuote(sequence) => format!(
                "No saved message at sequence {sequence}. Choose an available saved reply to quote (recommended): run squad export room with the same session selection, then retry with its sequence in --quote. Cancel: leave the saved messages."
            ),
            PublicFact::Http(status) => format!(
                "HTTP {status}: {}",
                match status {
                    401 => KEY_REFUSED,
                    403 => ACCESS_REFUSED,
                    402 => "The OpenRouter account needs credits.",
                    429 => "The provider is rate limiting this request.",
                    _ => "OpenRouter could not complete this request.",
                }
            ),
            PublicFact::Arguments(facts) => facts.report(),
            PublicFact::Runtime(fact) => fact.report(),
            PublicFact::Session { id, issue } => format!("Session {id}: {}", issue.text()),
            PublicFact::NewerStore(path) => squad_store::StoreError::from(
                rusqlite::Error::InvalidParameterName("squad-newer-schema".into()),
            )
            .at_path(path)
            .to_string(),
            PublicFact::Configuration(fact) => fact.report(),
            PublicFact::Theme(fact) => fact.report(),
        }
    }
    fn charge(&self) -> Charge {
        match self.0.as_ref() {
            PublicFact::PlanStage(report) => report.charge(),
            PublicFact::Http(_) => Charge::Unknown,
            _ => Charge::NotStarted,
        }
    }
    /// A plan failure that carries its own labelled choices needs no generic list.
    fn has_own_choices(&self) -> bool {
        matches!(self.0.as_ref(), PublicFact::PlanStage(report) if report.text().contains("\n1. Recommended"))
    }
}
#[derive(Clone, Copy, Debug)]
pub enum PrivateClass {
    ProviderResponse,
    ModelOutput,
    KeyMaterial,
    RejectedReply,
}
/// Private payloads remain available to the owning diagnostic code, not output.
pub struct PrivateDiagnostic<'a> {
    pub class: PrivateClass,
    pub diagnostic: &'a str,
}
pub enum FailureCause<'a> {
    Public(&'a PublicCause),
    Private(PrivateDiagnostic<'a>),
}

pub fn render_cause(code: ErrorCode, cause: FailureCause<'_>) -> String {
    match cause {
        FailureCause::Public(cause)
            if matches!(
                cause.0.as_ref(),
                PublicFact::Phrase(PublicPhrase::ProofCancelled)
            ) =>
        {
            cause.report()
        }
        FailureCause::Public(cause) if cause.has_own_choices() => {
            format!("{}\n{}", cause.report(), charge_text(cause.charge()))
        }
        FailureCause::Public(cause) => format!(
            "{}\n1. Recommended — Follow the repair above, or inspect command help: squad --help\n2. Inspect saved data without starting work: squad doctor\n3. Exit; keep saved files and results.\n{}",
            cause.report(),
            charge_text(cause.charge())
        ),
        FailureCause::Private(private) => {
            // Deliberately never inspect or format the payload. The source owns
            // its classification; arbitrary model text cannot select a repair.
            let _ = private.class;
            render(code, "")
        }
    }
}
pub fn render_public(code: ErrorCode, cause: &PublicCause) -> String {
    render_cause(code, FailureCause::Public(cause))
}

pub const ACCESS_REFUSED: &str = "OpenRouter refused access. Check account permissions, guardrails and spending limits; this does not necessarily mean the key is invalid.";
pub const KEY_REFUSED: &str = "Key rejected; OpenRouter refused this key.";
pub const NO_MODELS: &str = "None of these models answered.";

/// Preserve actionable recovery types without reflecting drafts or diagnostics.
pub fn recovery(decision: &squad_protocol::RecoveryDecision) -> squad_protocol::RecoveryDecision {
    use squad_protocol::RecoveryAction::*;
    let mut safe = decision.clone();
    safe.details = serde_json::json!({"privateDiagnosticWithheld": true});
    let preferred = safe
        .options
        .iter()
        .position(|o| o.action == Edit)
        .or_else(|| safe.options.iter().position(|o| o.action == Cancel));
    for (index, option) in safe.options.iter_mut().enumerate() {
        option.selected = preferred == Some(index);
        option.key = if option.action == Cancel {
            "Esc".into()
        } else {
            (index + 1).to_string()
        };
        let label = match option.action {
            RaiseLimit => "Review a higher spending limit",
            Submit => "Review this smaller request before submitting",
            Edit => "Edit the request and review it before retrying",
            Models => "Choose other models with squad setup",
            Cancel => "Cancel; keep the draft",
        };
        option.label = if option.selected {
            format!("Recommended: {label}")
        } else {
            label.into()
        };
        option.draft = None;
    }
    safe
}

/// A failed transport does not establish whether the provider billed the call.
#[derive(Clone, Copy, Debug)]
pub enum Charge {
    Unknown,
    Known(f64),
    NotStarted,
    /// A plan stage was refused before it started. Earlier stages may have run.
    StageNotStarted,
    /// The call's worst-case ceiling is provably $0 (free model): it cannot be billed.
    Free,
}

pub fn charge_text(charge: Charge) -> String {
    match charge {
        Charge::Unknown => squad_protocol::public_failure::UNKNOWN_CHARGE.into(),
        Charge::Known(amount) if !amount.is_finite() || amount < 0.0 => {
            charge_text(Charge::Unknown)
        }
        Charge::Known(amount) => format!(
            "Known cost {}. Check OpenRouter usage at https://openrouter.ai/activity before retrying; a retry starts a new potentially billable call.",
            squad_protocol::human_money::usd(
                amount,
                squad_protocol::human_money::Rounding::Nearest
            )
        ),
        Charge::NotStarted => {
            "No work started; no new provider charge is possible for this refused request.".into()
        }
        Charge::StageNotStarted => "No new work started for this stage; no new provider charge is possible for it. Stages that already ran keep their saved results and charges.".into(),
        Charge::Free => "Free model, no charge possible: this call's worst-case ceiling is $0.000000, so it cannot be billed.".into(),
    }
}

fn summary(code: ErrorCode) -> &'static str {
    use ErrorCode::*;
    match code {
        INVALID_ENVELOPE | UNSUPPORTED_VERSION => {
            "This request uses an unsupported format or version."
        }
        INVALID_COMMAND | COMMAND_NOT_IMPLEMENTED => "This command or option is not supported.",
        RECIPIENT_REQUIRED => "The message needs a recipient.",
        UNKNOWN_RECIPIENT => "This recipient is not a configured room member.",
        INVALID_REFERENCE | JUDGE_QUOTE_REQUIRED => {
            "This saved reference could not be used; choose an available saved reply to quote."
        }
        ROOM_NOT_FOUND | SESSION_NOT_FOUND => "This saved session could not be found.",
        ROOM_CLEARED => "The room was cleared; this request belongs to its earlier state.",
        PRODUCER_FORBIDDEN => "This action is not allowed from this room connection.",
        IDEMPOTENCY_CONFLICT => {
            "This request identifier already belongs to a different submission."
        }
        CURSOR_EXPIRED | CURSOR_INVALID => {
            "The saved position is no longer available in this session."
        }
        MODEL_PARAMETER_UNSUPPORTED => "A selected model does not support these request settings.",
        AGENT_QUEUE_FULL => "The selected member already has too much queued work.",
        DEBATE_SOURCE_MISSING
        | GRILL_SOURCE_MISSING
        | CENSUS_SOURCE_MISSING
        | CROSSCHECK_SOURCE_MISSING
        | SURVEY_SOURCE_MISSING => "This mode needs saved source replies before it can start.",
        DEBATE_BUSY | CONTEST_BUSY => "Another run is already using these participants.",
        DEBATE_PLAN_EXPIRED | CONTEST_PLAN_EXPIRED => "The cost estimate has expired.",
        DEBATE_PLAN_STALE | CONTEST_PLAN_STALE | CROSSCHECK_ACCEPTANCE_STALE => {
            "The room changed after this request was previewed."
        }
        INVALID_STATE_TRANSITION | STALE_WORK_ATTEMPT => {
            "This request no longer matches the current work state."
        }
        CASE_REFERENCE_AMBIGUOUS => "More than one saved case matches this reference.",
        REGEN_NOT_ALLOWED => "This reply cannot be regenerated from its current state.",
        NOTHING_TO_STOP => "No work is currently running to stop.",
        WORK_CANCELLED => {
            "The work was cancelled; already started provider calls may remain billable."
        }
        STORAGE_LIMIT => "The saved-data limit prevents this request from continuing.",
        DATA_DIR_NOT_WRITABLE => "Squad could not write to the saved-data folder.",
        UNAVAILABLE | NOT_READY => "The room is not available to complete this command yet.",
        CONTEST_PICK_INVALID => "This participant selection cannot be used for the run.",
        CONTEST_NOT_ENOUGH_ANSWERS => "Too few usable answers are available to finish this run.",
        TOURNAMENT_ENTRANTS_REQUIRED
        | GRILL_PARTICIPANTS_REQUIRED
        | CENSUS_PARTICIPANTS_REQUIRED
        | CROSSCHECK_PARTICIPANTS_REQUIRED
        | SURVEY_PARTICIPANTS_REQUIRED
        | PROBE_PARTICIPANTS_REQUIRED => "This mode needs more distinct configured participants.",
        CROSSCHECK_ASSIGNMENT_INVALID => "These crosscheck assignments cannot be used together.",
        PROBE_INPUT_REQUIRED => "The probe needs material to examine before it can start.",
        _ => "Squad could not complete this command.",
    }
}

/// Compatibility adapter for older string-only error interfaces. It emits fixed
/// translations, but its text-based diagnosis is not source classification. New
/// callers must use render_public or render_cause; private main errors pass no text.
pub fn render(code: ErrorCode, diagnostic: &str) -> String {
    use ErrorCode::*;
    let facts = numeric_facts(code, diagnostic);
    let catalog_status = diagnostic
        .lines()
        .find_map(|line| {
            line.strip_prefix("details: HTTP ")
                .and_then(|status| status.parse::<u16>().ok())
        })
        .filter(|status| (100..600).contains(status));
    let (code, nested_status) = squad_protocol::public_failure::unwrap_error(code, diagnostic);
    let diagnostic = match nested_status {
        Some(401) => KEY_REFUSED,
        Some(403) => ACCESS_REFUSED,
        Some(402) => "The OpenRouter account needs credits.",
        Some(429) => "The provider is rate limiting this request.",
        _ => diagnostic,
    };
    let recognized = if matches!(code, CONTEXT_TOO_LARGE | MESSAGE_TOO_LARGE) {
        None
    } else {
        squad_protocol::public_failure::recognized_cause(diagnostic.lines().next().unwrap_or(""))
    };
    if let Ok(report) = serde_json::from_str::<squad_core::ping::PingReport>(diagnostic) {
        return model_checks(&report);
    }
    // A size failure cannot become a key failure because a reflected body says
    // "invalid key". The typed size code takes precedence over all prose.
    let diagnostic = if matches!(code, CONTEXT_TOO_LARGE | MESSAGE_TOO_LARGE) {
        ""
    } else {
        diagnostic
    };
    // Provider prose can reflect a prompt. Only structured status-derived causes
    // may override a provider error's family; words in a body cannot diagnose a key.
    let diagnostic = if matches!(
        code,
        PROVIDER_ERROR
            | PROVIDER_TIMEOUT
            | PROVIDER_NETWORK_ERROR
            | MODE_INVALID_OUTPUT
            | JUDGE_INVALID_MODE_OUTPUT
            | JUDGE_INVALID_VERDICT
            | JUDGE_INVALID_RANKING
    ) && ![
        KEY_REFUSED,
        ACCESS_REFUSED,
        "The OpenRouter account needs credits.",
        "The provider is rate limiting this request.",
    ]
    .contains(&diagnostic)
    {
        ""
    } else {
        diagnostic
    };
    let lower = diagnostic.to_ascii_lowercase();
    let default_repair: String = match code {
        ErrorCode::INTERNAL_ERROR | ErrorCode::UNAVAILABLE => {
            "Check configuration and saved data: squad doctor".into()
        }
        ErrorCode::IDEMPOTENCY_CONFLICT | ErrorCode::REGEN_NOT_ALLOWED | ErrorCode::WORK_CANCELLED => "Inspect retained work before considering another call: squad export room".into(),
        ErrorCode::RECIPIENT_REQUIRED | ErrorCode::UNKNOWN_RECIPIENT | ErrorCode::INVALID_REFERENCE | ErrorCode::JUDGE_QUOTE_REQUIRED => "Inspect configured members and saved replies without submitting: squad models; squad export room; prepare a recipient such as @all before sending".into(),
        _ => "Inspect the retained session and command help without submitting work: squad --help".into(),
    };
    let setting = diagnostic.split_whitespace().find(|word| {
        word.starts_with("SQUAD_")
            && word.len() <= 100
            && word
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
    });
    let config_repair = setting.map(|setting| format!("Correct {setting} locally or remove the process override: unset {setting}; inspect accepted values: squad doctor --env"));
    let model_check = serde_json::from_str::<squad_core::ping::PingReport>(diagnostic).ok();
    let interrupted_check = model_check.as_ref().is_some_and(|report| {
        report.models.iter().any(|model| {
            matches!(
                model.failure(),
                Some(
                    squad_core::ping::FailureKind::TimedOut
                        | squad_core::ping::FailureKind::Connection
                )
            )
        })
    });
    let (sentence, recommended, alternative) = if diagnostic.starts_with("TOKIO_WORKER_THREADS ")
        || diagnostic.starts_with("Cannot start async runtime: TOKIO_WORKER_THREADS ")
    {
        (
            "TOKIO_WORKER_THREADS must be a positive whole number; the async worker could not start.",
            "Remove the invalid override: unset TOKIO_WORKER_THREADS",
            "Set a positive number before restarting; no provider work has started",
        )
    } else if [
        "A command-line option is not recognized.",
        "The requested command is not recognized.",
        "A command-line value is not accepted for this option.",
        "A required command-line value or option is missing.",
        "These command-line options cannot be combined.",
    ]
    .contains(&diagnostic)
    {
        (
            diagnostic,
            "Inspect accepted commands and options without starting work: squad --help",
            "Correct the arguments locally before running the command again",
        )
    } else if diagnostic == "--quote accepts at most 12 sequences" {
        (
            "--quote accepts at most 12 sequences.",
            "Edit the quote list locally to contain at most 12 saved reply sequences",
            "Inspect quoting options without submitting work: squad send --help",
        )
    } else if diagnostic == "Tune evaluation did not finish." {
        (
            "Tune evaluation did not finish; the existing prompt and evidence are kept.",
            "Inspect saved evidence without rerunning the evaluation: squad export room",
            "Keep the prompt and exit",
        )
    } else if diagnostic == "Tune result could not be read." {
        (
            "The saved Tune result could not be read safely.",
            "Keep the session files and inspect an existing backup without rerunning work",
            "Exit and report the saved result reference",
        )
    } else if diagnostic.starts_with("Could not save data directory writer version") {
        (
            "The data folder writer-version marker could not be saved; existing files are kept.",
            "Inspect the selected data folder permissions and writer-version marker locally before opening work",
            "Use a separate data folder only after reviewing its settings: squad --help",
        )
    } else if lower.contains("writer version could not be read") {
        (
            "The saved writer-version marker could not be read; existing files are kept.",
            "Inspect the selected data folder and its writer-version marker locally without opening paid work",
            "Use a separate data folder only after reviewing its settings",
        )
    } else if diagnostic.starts_with("Plan output must end in -prd.md") {
        (
            "The plan output filename must end in -prd.md.",
            "Correct the -o filename, for example: squad run plan 'goal' -o service-prd.md",
            "Read plan options without running work: squad run plan --help",
        )
    } else if diagnostic.starts_with("Cannot write plan output to") {
        (
            "The completed PRD could not be copied to the requested output destination; its original file is kept.",
            "Inspect the completed session's saved PRD before copying it to a writable destination",
            "Keep the result and exit; do not generate another PRD",
        )
    } else if diagnostic.starts_with("Non-loopback HTTP requires")
        || diagnostic.starts_with("MCP public URL")
        || diagnostic.starts_with("missing MCP public URL")
    {
        (
            "The MCP listener address and public URL do not satisfy remote-access requirements.",
            "Inspect connection options: squad mcp --help; choose loopback or a valid HTTPS public URL",
            "Stop without starting the listener",
        )
    } else if diagnostic.to_ascii_lowercase().contains("oauth") {
        (
            "The MCP OAuth configuration or discovery check failed.",
            "Review the issuer, audience and signing-key settings: squad mcp --help",
            "Stop and keep the existing configuration",
        )
    } else if diagnostic
        .to_ascii_lowercase()
        .contains("address already in use")
        || diagnostic.to_ascii_lowercase().contains("failed to bind")
    {
        (
            "The requested MCP listener address is already in use or could not be bound.",
            "Inspect the local listener and choose an unused address: squad mcp --help",
            "Stop without replacing the existing listener",
        )
    } else if diagnostic.to_ascii_lowercase().contains("handshake") {
        (
            "The MCP client connection ended before its handshake completed.",
            "Check the client's stdio command and connection configuration: squad mcp --help",
            "Disconnect and keep saved data",
        )
    } else if code == CREDENTIALS_MISSING
        || lower.contains("openrouter_api_key is required")
        || lower.contains("no openrouter key is configured")
    {
        (
            "No OpenRouter key is configured.",
            "Configure a key: squad setup",
            "Check configuration: squad doctor",
        )
    } else if lower.contains("openrouter_api_key must contain valid utf-8") {
        (
            "OPENROUTER_API_KEY must contain valid UTF-8.",
            "Replace the unreadable key: squad setup",
            "Check the corrected key: squad doctor --online",
        )
    } else if matches!(code, CONFIG_INVALID | CREDENTIALS_MISSING)
        && (diagnostic.starts_with("Invalid key")
            || diagnostic == "Paste a key without whitespace."
            || lower.starts_with("the configured openrouter key has an invalid format")
            || lower.starts_with("openrouter_api_key is a placeholder"))
    {
        (
            "The configured OpenRouter key has an invalid format.",
            "Correct the key: squad setup",
            "Check the key without generating replies: squad doctor --online",
        )
    } else if (matches!(code, CONFIG_INVALID | CREDENTIALS_MISSING)
        && (lower.starts_with("key rejected") || lower.starts_with("openrouter key was refused")))
        || diagnostic == KEY_REFUSED
    {
        (
            KEY_REFUSED,
            "Replace or correct the key: squad setup",
            "Check the key without generating replies: squad doctor --online",
        )
    } else if diagnostic == ACCESS_REFUSED {
        (
            ACCESS_REFUSED,
            "Review account permissions and limits: https://openrouter.ai/settings",
            "Check access again: squad doctor --online",
        )
    } else if lower.contains("invalid provider url") {
        (
            "The configured provider URL is invalid; use an HTTP or HTTPS address without embedded credentials.",
            "Remove the invalid process override and inspect the environment file: unset OPENROUTER_BASE_URL",
            "Review accepted settings without generating work: squad doctor --env",
        )
    } else if lower.contains("invalid credential format") {
        (
            "The configured OpenRouter key has an invalid format.",
            "Correct the key locally before any account check: squad setup",
            "Review the key settings: https://openrouter.ai/keys",
        )
    } else if diagnostic == "OpenRouter's account check service is temporarily unavailable." {
        (
            "OpenRouter's account check service is temporarily unavailable.",
            "Inspect provider service status before another free account check: https://status.openrouter.ai",
            "Keep settings and exit; no model call was made for this check",
        )
    } else if lower.contains("network request failed") {
        (
            "The free account check could not reach the configured provider endpoint.",
            "Inspect the connection and provider URL before checking again: squad doctor --env",
            "Keep settings and exit",
        )
    } else if lower.contains("invalid endpoint response") {
        (
            "The account endpoint returned an unreadable response.",
            "Inspect the configured provider URL and account endpoint: squad doctor --env",
            "Keep settings and exit",
        )
    } else if diagnostic == "OpenRouter returned an unreadable account check response." {
        (
            "OpenRouter returned an unreadable account check response.",
            "Check the account endpoint: squad doctor --online",
            "Try setup later: squad setup",
        )
    } else if diagnostic == "HTTP client unavailable." {
        (
            "Squad could not prepare the account check.",
            "Check system connection settings: squad doctor --online",
            "Try setup later: squad setup",
        )
    } else if diagnostic == "OpenRouter could not complete this account check." {
        (
            "OpenRouter could not complete this account check.",
            "Check connection and try the free account check later: squad doctor --online",
            "Leave setup and try again later: squad setup",
        )
    } else if diagnostic == "The OpenRouter account needs credits." {
        (
            "The OpenRouter account is out of credit.",
            "Add credit at https://openrouter.ai/settings/credits, then send the request again",
            "Switch to free models instead: squad setup",
        )
    } else if diagnostic == "The provider is rate limiting this request." {
        (
            "The provider is rate limiting this request; the reset time is unknown.",
            "Wait about a minute, then send the request again",
            "Switch to another model: squad setup",
        )
    } else if lower.contains("none of") && lower.contains("answered")
        || model_check
            .as_ref()
            .is_some_and(|report| report.models.iter().all(|model| !model.ok))
    {
        (
            NO_MODELS,
            "Inspect available models without running checks: squad catalog",
            "Check connection and access: squad doctor --online",
        )
    } else if model_check.is_some()
        || diagnostic == "Some model checks failed; review the selected members and judge."
    {
        (
            "Some model checks failed; review the selected members and judge.",
            "Inspect available models without running checks: squad catalog",
            "Check connection and access: squad doctor --online",
        )
    } else if lower.contains("input exceeds") || code == MESSAGE_TOO_LARGE {
        (
            "Material exceeds the room input limit. File input must be at most 1 MiB of UTF-8 text.",
            "Shorten the input locally to at most 1 MiB before returning to the same command",
            "Choose another UTF-8 text file; do not resubmit until you have reviewed it",
        )
    } else if lower.contains("input is empty") || lower.starts_with("supply a message") {
        (
            "The input contains no text.",
            "Add text to the input file or draft before returning to the same command",
            "Choose another nonempty UTF-8 text file",
        )
    } else if diagnostic == "Input file does not exist" {
        (
            "The input file does not exist.",
            "Correct the --file path or restore the file locally before returning to the same command",
            "Prepare the text in a readable file without submitting it",
        )
    } else if diagnostic == "File permissions prevent reading the input file" {
        (
            "File permissions prevent reading the input file.",
            "Repair the input file permissions locally before returning to the same command",
            "Choose a readable copy of the input file",
        )
    } else if diagnostic == "Input file is not UTF-8" {
        (
            "The input file is not UTF-8 text.",
            "Convert a copy of the input file to UTF-8 locally before returning to the same command",
            "Prepare a shorter UTF-8 text file without submitting it",
        )
    } else if diagnostic == "Cannot read input file completely" {
        (
            "The input could not be read completely.",
            "Inspect the local input stream or file and prepare a readable copy before returning to the same command",
            "Keep the draft and exit",
        )
    } else if lower.contains("input file") || lower.contains("readable utf-8") {
        (
            "The input could not be read as UTF-8 text.",
            "Check the input file's permissions and encoding locally; use readable UTF-8 text",
            "Choose another text file before returning to the same command",
        )
    } else if lower.contains("could not read export snapshot")
        || lower.contains("invalid committed export snapshot")
    {
        (
            "The saved result could not be read safely; its files are kept.",
            "Inspect saved sessions before restoring a backup: squad sessions list",
            "Open another session: squad",
        )
    } else if lower.contains("report path is not valid utf-8") {
        (
            "The export destination name could not be read as UTF-8 text.",
            "Choose a simple destination name: squad export room -o transcript.md",
            "Inspect saved sessions: squad sessions list",
        )
    } else if lower.contains("could not write export output") {
        (
            "The exported result could not be written to the output stream.",
            "Save to a writable file instead: squad export room -o <path>",
            "Inspect saved sessions: squad sessions list",
        )
    } else if lower.contains("could not write export")
        || lower.contains("could not save")
        || lower.contains("cannot save")
    {
        (
            "The file was not saved. Keep the session and recover the result before generating more work.",
            "Save the retained transcript to a writable folder: squad export room -o <path>",
            "Inspect saved sessions: squad sessions list",
        )
    } else if code == MODEL_CATALOG_UNAVAILABLE || lower.contains("model_resolution_failed catalog")
    {
        (
            "Could not reach OpenRouter to load the model list.",
            "Check connection and access: squad doctor --online",
            "Choose models later: squad setup",
        )
    } else if lower.starts_with("model_resolution_failed")
        && (lower.contains("no validated concrete target") || lower.contains("alias"))
    {
        (
            "This configured model shortcut has no validated current model target.",
            "Inspect the current catalog and edit the shortcut locally: squad catalog",
            "Inspect configured models without starting a scan: squad models",
        )
    } else if lower.contains("model_resolution_failed")
        || lower.starts_with("unknown model")
        || lower.starts_with("unknown openrouter model")
    {
        (
            "This model name could not be resolved.",
            "Inspect the current catalog and edit model settings locally: squad catalog",
            "Check connection and access: squad doctor --online",
        )
    } else if code == MODEL_UNAVAILABLE {
        (
            "A selected model is unavailable or no longer offered.",
            "Pick another model: squad catalog shows what is available, then squad setup chooses it",
            "Check connection and access: squad doctor --online",
        )
    } else if matches!(code, PROVIDER_TIMEOUT | PROVIDER_NETWORK_ERROR)
        || lower.contains("room feed closed")
        || lower.contains("ran out of time")
        || lower.contains("no provider activity")
        || lower.contains("produced no output")
    {
        (
            "The reply stopped before completion; accepted work may still have run.",
            "Inspect OpenRouter usage before retrying: https://openrouter.ai/activity",
            "Inspect saved sessions before reopening the same session: squad sessions list",
        )
    } else if matches!(
        code,
        MODE_INVALID_OUTPUT
            | JUDGE_INVALID_MODE_OUTPUT
            | JUDGE_INVALID_VERDICT
            | JUDGE_INVALID_RANKING
    ) || lower.contains("required format")
        || lower.contains("usable decision")
    {
        (
            "The model returned an unusable answer; review any retained evidence before retrying.",
            "Export retained evidence: squad export room",
            "Choose other models; new calls may cost money: squad setup",
        )
    } else if code == PROVIDER_ERROR || lower.contains("provider rejected") {
        (
            "The provider could not complete this reply.",
            "Check connection, account access and limits: squad doctor --online",
            "Choose another model: squad setup",
        )
    } else if lower.starts_with("cannot start async runtime")
        || lower.starts_with("executor runtime")
        || lower.starts_with("cannot start the room router")
    {
        (
            "The room could not start its background worker.",
            "Check system resources and saved data: squad doctor",
            "Open another session later: squad",
        )
    } else if lower.contains("already open in another squad process") {
        (
            "This session is already open in another Squad process.",
            "Close the other Squad process before reopening this session",
            "Start another session: squad",
        )
    } else if lower.starts_with("no sessions yet") {
        (
            "No sessions yet.",
            "Create a session: run squad in an interactive terminal",
            "Read help: squad --help",
        )
    } else if lower.starts_with("confirmation required") {
        (
            "Confirmation required. Review the request and its cost before approving work.",
            "Review the preview above before explicitly approving its cost",
            "Change models before requesting another preview: squad setup",
        )
    } else if code == CONFIG_INVALID {
        (
            "The configuration contains an invalid setting.",
            config_repair
                .as_deref()
                .unwrap_or("Find and correct the setting: squad doctor"),
            "Review accepted settings: squad doctor --env",
        )
    } else if code == SESSION_NOT_FOUND
        || lower
            .split(|ch: char| !ch.is_ascii_alphanumeric())
            .any(|word| word == "store")
        || lower.contains("database")
        || lower.contains("wal sidecar")
    {
        if lower.contains("permission") || lower.contains("cannot access") {
            (
                "This session could not be opened because its files could not be accessed.",
                "Inspect the selected session's file permissions locally without deleting or reopening the database",
                "Start another session: squad",
            )
        } else if lower.contains("damaged") || lower.contains("corrupt") {
            (
                "This session could not be read safely; keep its files for recovery.",
                "Keep this session's files untouched and inspect an existing backup before restoring anything",
                "Start another session: squad",
            )
        } else {
            (
                "Saved session data could not be accessed.",
                "Inspect the selected session's files locally; keep the database and its WAL files together",
                "Start another session: squad",
            )
        }
    } else if code == DEBATE_TOPIC_MISMATCH {
        (
            "Debaters' solutions must answer the same user message.",
            "Review the saved questions and replies before making another paid request: squad export room",
            "Prepare one shared question for both debaters; wait for both replies only after explicitly approving a new request",
        )
    } else if diagnostic.contains(crate::onboarding::TERMINAL_HELP) {
        (
            "Squad needs an interactive terminal to open the room.",
            "Open an interactive terminal and run: squad",
            "Use headless commands: squad send '@all <question>'; squad export room; squad doctor; squad run plan '<request>' -o <path>",
        )
    } else if matches!(code, CONTEST_NOT_FOUND | DEBATE_NOT_FOUND | CASE_NOT_FOUND) {
        (
            "Run not found.",
            "Inspect saved history: squad export room",
            "Inspect sessions: squad sessions list",
        )
    } else if code == COST_UNKNOWN
        && (lower.contains("pricing is unavailable")
            || lower.contains("cannot price")
            || lower.contains("published prices"))
    {
        (
            "No usable price is available for a selected model, so this call cannot be quoted safely.",
            "Inspect published prices without making a model call: squad catalog",
            "Refresh the model list: squad catalog --refresh",
        )
    } else if code == COST_UNKNOWN
        && (lower.contains("receipt")
            || lower.contains("unreconciled")
            || lower.contains("pending"))
    {
        (
            "Cost unknown: this call has no final receipt.",
            "Inspect pending usage: https://openrouter.ai/activity",
            "Wait, then inspect accounting: squad doctor",
        )
    } else if code == COST_UNKNOWN {
        (
            "The cost cannot be confirmed; a missing price and a missing final receipt need different repairs.",
            "Inspect pending usage and prices: squad doctor",
            "Review provider usage: https://openrouter.ai/activity",
        )
    } else if code == DAILY_MAX_REACHED {
        (
            "This request exceeds the remaining spending allowance.",
            "Raise the limit: --max-usd <higher cap> on squad send or squad run plan, or SQUAD_DAILY_MAX_USD=<amount> before starting squad",
            "Inspect spending without generating work: squad doctor",
        )
    } else if code == CONTEXT_TOO_LARGE {
        (
            "The material exceeds a selected model's context.",
            "Shorten the material and review the request: squad --help",
            "Choose a model with more room: squad setup",
        )
    } else if code == RATE_LIMITED {
        (
            "The provider is rate limiting this request; the reset time is unknown.",
            "Wait about a minute, then send the request again",
            "Switch to another model: squad setup",
        )
    } else if diagnostic == crate::onboarding::NO_SESSIONS || lower.contains("no sessions") {
        (
            "No sessions yet.",
            "Create a session in an interactive terminal: squad",
            "Read help: squad --help",
        )
    } else {
        (
            summary(code),
            default_repair.as_str(),
            "Read command help: squad --help",
        )
    };
    let mut text = format!(
        "{sentence}\n1. Recommended — {recommended}\n2. {alternative}\n3. Exit; keep saved files: stop here (Ctrl+C if still running)."
    );
    if matches!(
        code,
        PROVIDER_ERROR
            | PROVIDER_TIMEOUT
            | PROVIDER_NETWORK_ERROR
            | MODE_INVALID_OUTPUT
            | JUDGE_INVALID_MODE_OUTPUT
            | JUDGE_INVALID_VERDICT
            | JUDGE_INVALID_RANKING
    ) || interrupted_check
        || lower.contains("room feed closed")
        || lower.contains("ran out of time")
        || lower.contains("no provider activity")
        || lower.contains("produced no output")
    {
        text.push('\n');
        text.push_str(&charge_text(Charge::Unknown));
    }
    text.push_str(&format!(
        "\nFix: {recommended}\ndetails: {code:?}; private diagnostic withheld."
    ));
    if lower.contains("already open in another squad process")
        && let Some(pid) = lower
            .split("pid ")
            .nth(1)
            .and_then(|tail| tail.split(|ch: char| !ch.is_ascii_digit()).next())
            .and_then(|digits| digits.parse::<u32>().ok())
    {
        text.push_str(&format!("\ndetails: owner pid {pid}"));
    }

    let safe_cause = if lower.contains("could not bind mcp http listener")
        && lower.contains("permission")
    {
        Some(
            "Operating-system permissions prevented opening the requested MCP listener address."
                .into(),
        )
    } else if code == COST_UNKNOWN {
        Some(squad_protocol::public_failure::cost_cause(diagnostic).to_owned())
    } else if diagnostic.starts_with("Room worker unavailable: ") {
        let cause = diagnostic.trim_start_matches("Room worker unavailable: ");
        let known = [
            "this process does not own the selected execution.",
            "the selected execution could not be found.",
            "the selected execution is not ready to run.",
            "the selected work changed before the operation completed.",
            "the saved database is busy or locked.",
            "file permissions blocked access to saved data.",
            "saved data does not match its expected format.",
            "saved data could not be read safely.",
        ];
        Some(if known.contains(&cause) {
            format!("The room worker could not complete its operation: {cause}")
        } else {
            "The room worker could not complete its operation.".into()
        })
    } else if diagnostic == "No cached model snapshot exists." {
        Some("No cached model snapshot exists for this session.".into())
    } else if diagnostic == "Cached model resolution no longer matches the configured roster." {
        Some("The saved model resolution no longer matches the configured roster.".into())
    } else if diagnostic.starts_with("Could not read model cache") {
        Some("The saved model-resolution cache could not be read safely.".into())
    } else if diagnostic.starts_with("Invalid stored contract") {
        Some("The saved result does not match the expected data format; its files are kept.".into())
    } else if lower.contains("cannot resolve data directory without home") {
        Some(
            "The data folder cannot be resolved without HOME; set SQUAD_DATA_DIR or --data-dir."
                .into(),
        )
    } else if lower.contains("data directory is not writable") {
        Some("The saved-data folder is not writable; existing files are kept.".into())
    } else if lower.contains("invalid environment file") {
        Some(
            "The environment file has an invalid entry; correct its NAME=value syntax locally."
                .into(),
        )
    } else if lower.contains("environment file not found") {
        Some("The selected environment file does not exist; correct --env-file or restore that file.".into())
    } else if lower.contains("cannot read environment file") {
        Some("The selected environment file could not be read; inspect its permissions and text encoding.".into())
    } else if diagnostic.starts_with("Configuration: ") {
        let raw = diagnostic.trim_start_matches("Configuration: ");
        let prefix = raw.split(':').next().unwrap_or("");
        if [
            "SQUAD_",
            "OPENROUTER_",
            "Reserved member nick",
            "Invalid member nick",
            "Duplicate member nick",
            "Environment file",
            "Cannot read environment file",
            "Invalid environment file",
        ]
        .iter()
        .any(|start| prefix.starts_with(start))
        {
            Some(format!("{}.", prefix.trim_end_matches('.')))
        } else {
            Some("A configuration setting cannot be used; inspect the configuration report.".into())
        }
    } else if lower.contains("data path is not a directory") {
        Some("The saved-data path names a file instead of a folder.".into())
    } else if diagnostic.starts_with("Prompt pack:") {
        Some("The configured prompt pack could not be loaded; its files are kept.".into())
    } else if diagnostic.starts_with("Logging:") {
        Some("The diagnostic log folder could not be opened for writing.".into())
    } else if diagnostic.starts_with("Model resolution:")
        || diagnostic.contains("Cached model resolution is missing or stale")
    {
        Some(
            "Cached model resolution is missing, stale or unreadable; it has not been refreshed."
                .into(),
        )
    } else if diagnostic.starts_with("Diagnostics:") {
        Some("Saved session diagnostics could not read the selected data safely.".into())
    } else if matches!(
        code,
        PROVIDER_ERROR
            | PROVIDER_TIMEOUT
            | PROVIDER_NETWORK_ERROR
            | CONTEXT_TOO_LARGE
            | MESSAGE_TOO_LARGE
            | MODE_INVALID_OUTPUT
            | JUDGE_INVALID_MODE_OUTPUT
            | JUDGE_INVALID_VERDICT
            | JUDGE_INVALID_RANKING
    ) {
        Some(
            recognized
                .unwrap_or_else(|| squad_protocol::public_failure::cause(code, nested_status, ""))
                .to_owned(),
        )
    } else if code == MODEL_CATALOG_UNAVAILABLE
        || diagnostic.starts_with("MODEL_RESOLUTION_FAILED catalog")
    {
        Some(
            if diagnostic.to_ascii_lowercase().contains("invalid")
                || diagnostic.to_ascii_lowercase().contains("parse")
                || diagnostic.to_ascii_lowercase().contains("malformed")
            {
                "OpenRouter returned a model catalog that could not be read safely."
            } else {
                "Could not reach OpenRouter to load the model list."
            }
            .into(),
        )
    } else if lower.contains("database disk image is malformed") || lower.contains("not a database")
    {
        Some("The saved database is damaged or is not a valid session database; keep its files for recovery.".into())
    } else if lower.contains("database is locked")
        || lower.contains("database is busy")
        || lower.contains("sqlite_busy")
    {
        Some("The saved session database is busy or locked by another operation.".into())
    } else if lower.contains("store is damaged or missing")
        || (lower.contains("no such file")
            && (code == SESSION_NOT_FOUND
                || lower.contains("database")
                || lower.contains("wal sidecar")))
    {
        Some("The selected session's saved database is missing or cannot be read safely.".into())
    } else if lower.contains("permission denied") {
        Some("File permissions prevented this operation; the existing files are kept.".into())
    } else if lower.contains("no space left") || lower.contains("disk full") {
        Some("The destination has no free space; the result could not be saved.".into())
    } else {
        None
    };
    if let Some(cause) = safe_cause {
        text = text.replacen(sentence, &cause, 1);
    }
    if matches!(code, MODEL_UNAVAILABLE | CONFIG_INVALID)
        && let Some(setting) = diagnostic
            .split_whitespace()
            .map(|word| word.trim_matches(|ch: char| ch == ':' || ch == ','))
            .find(|word| {
                word.starts_with("SQUAD_")
                    && word.len() <= 100
                    && word
                        .chars()
                        .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_')
            })
    {
        text.push_str(&format!("\nReference: configuration setting {setting}"));
    }
    if code == DAILY_MAX_REACHED
        && let Some(cause) = squad_protocol::public_failure::budget_cause(diagnostic)
    {
        text = text.replacen(sentence, &cause, 1);
    }
    if code == DAILY_MAX_REACHED {
        text.push_str("\nThe request was not sent. The limit is tracked per session (a new session has its own ledger) and resets each local calendar day.");
    }
    if diagnostic.starts_with("Session ")
        && let Some(id) = diagnostic
            .split_whitespace()
            .nth(1)
            .and_then(|id| uuid::Uuid::parse_str(id).ok())
    {
        text.push_str(&format!("\nReference: selected session {id}"));
    }
    if let Some(destination) = diagnostic
        .strip_prefix("Cannot write plan output to ")
        .and_then(|text| {
            text.split_once(". The completed PRD remains at ")
                .map(|(destination, _)| destination)
        })
    {
        text.push_str(&format!(
            "\nDestination: {}",
            squad_protocol::public_failure::redact_text(destination)
        ));
    }
    if let Some(path) = diagnostic
        .strip_prefix("Configuration: ")
        .unwrap_or(diagnostic)
        .strip_prefix("Environment file not found: ")
    {
        text.push_str(&format!(
            "\nReference: selected environment file {}",
            squad_protocol::public_failure::redact_text(path.trim_end_matches('.'))
        ));
    }
    if diagnostic.starts_with("Cannot write plan output to")
        && let Some(saved) = diagnostic
            .split("The completed PRD remains at ")
            .nth(1)
            .and_then(|tail| tail.split(". Choose a writable destination").next())
    {
        text.push_str(&format!(
            "\nReference: retained PRD {}",
            squad_protocol::public_failure::redact_text(saved)
        ));
    }
    if recognized == Some(squad_protocol::public_failure::NOT_SENT) {
        text = text.replace(
            &charge_text(Charge::Unknown),
            "No request was sent; no provider charge is possible for this attempt.",
        );
    }
    // The saved-snapshot read, the retirement gate and a price refusal all stop
    // before any provider request, so no started call can be billable.
    if proves_no_dispatch(code, diagnostic) {
        text = text.replace(
            &charge_text(Charge::Unknown),
            squad_protocol::public_failure::NO_MODEL_CHARGE,
        );
    }
    if let Some(facts) = facts {
        text.push_str(&format!("\n{facts}"));
    }
    if code == MODEL_CATALOG_UNAVAILABLE
        && let Some(status) = catalog_status
    {
        text.push_str(&format!("\ndetails: HTTP {status}; inspect the local included or cached model list without a check: squad catalog"));
        if status >= 500 {
            text = text.replacen(
                "Could not reach OpenRouter to load the model list.",
                "OpenRouter's model list service is temporarily unavailable.",
                1,
            );
        }
    }
    if !text.contains("Cost unknown:") && !text.contains("no provider charge is possible") {
        // Local failures never reached a provider. Only a failure that can follow
        // a started request may carry the possible-charge warning.
        let local = matches!(
            code,
            CREDENTIALS_MISSING
                | CONFIG_INVALID
                | INVALID_COMMAND
                | MODEL_CATALOG_UNAVAILABLE
                | SESSION_NOT_FOUND
                | CONTEST_NOT_FOUND
                | DEBATE_NOT_FOUND
                | CASE_NOT_FOUND
                | INVALID_STATE_TRANSITION
                | CONTEXT_TOO_LARGE
                | MESSAGE_TOO_LARGE
                | DAILY_MAX_REACHED
                | COST_EXCEEDED_APPROVAL
        ) || diagnostic.starts_with("Input ")
            || diagnostic.starts_with("Cannot read input")
            || proves_no_dispatch(code, diagnostic)
            // These storage failures happen before any request is made. The same
            // codes can also follow a started request (a worker fault, a full
            // disk mid-run), so only a diagnostic that proves it is local counts.
            || (code == DATA_DIR_NOT_WRITABLE
                && (diagnostic.starts_with("Could not write export")
                    || diagnostic.starts_with("Squad could not read the saved plan")
                    || diagnostic.starts_with("The saved plan file is damaged")));
        text.push('\n');
        text.push_str(if local {
            squad_protocol::public_failure::NO_MODEL_CHARGE
        } else {
            squad_protocol::public_failure::UNKNOWN_CHARGE
        });
    }
    squad_protocol::public_failure::redact_text(&text)
}

fn proves_no_dispatch(code: ErrorCode, diagnostic: &str) -> bool {
    diagnostic == "No cached model snapshot exists."
        || diagnostic.starts_with("MODEL_RETIRED:")
        || (code == ErrorCode::COST_UNKNOWN && refuses_before_dispatch(diagnostic))
        // An approval refusal that says no call was started leaves nothing awaiting a final cost.
        || (code == ErrorCode::COST_EXCEEDED_APPROVAL
            && diagnostic.contains("no provider call was started"))
}

/// A cost refusal that names itself a pre-dispatch refusal: nothing was sent, so no
/// started call is waiting for a final cost. Refusals about missing receipts or
/// pending usage are not covered and keep the billable-call warning.
fn refuses_before_dispatch(diagnostic: &str) -> bool {
    let lower = diagnostic.to_ascii_lowercase();
    !(lower.contains("receipt") || lower.contains("unreconciled") || lower.contains("pending"))
        && (lower.contains("cannot be bounded")
            || lower.contains("without dispatch")
            || lower.contains("no new provider request")
            || lower.contains("pricing is unavailable")
            || lower.contains("cannot price")
            || lower.contains("published prices"))
}

/// A model check is a separate operation; it must not recommend another paid scan.
pub fn model_checks(report: &squad_core::ping::PingReport) -> String {
    use squad_core::ping::FailureKind as Kind;
    let failed = report
        .models
        .iter()
        .filter(|model| !model.ok)
        .collect::<Vec<_>>();
    let headline = if failed.is_empty() && report.can_continue() {
        "All reported model checks answered."
    } else if failed.is_empty() {
        "The selected room has no checked member-and-judge combination."
    } else if failed.len() == report.models.len() {
        NO_MODELS
    } else {
        "Some model checks failed; working answers are kept."
    };
    let mut text = headline.to_owned();
    for (index, model) in report
        .models
        .iter()
        .enumerate()
        .filter(|(_, model)| !model.ok)
    {
        let cause = match model.failure() {
            Some(Kind::NoAccess) if model.detail.starts_with("no access; key rejected") => {
                "Key rejected; OpenRouter refused this key."
            }
            Some(Kind::NoAccess) => {
                "OpenRouter refused model access; check the key and account permissions."
            }
            Some(Kind::NeedsCredits) => "The account needs credits before this model can be used.",
            Some(Kind::NotFound) => "This model is missing or retired.",
            Some(Kind::PriceUnavailable) => "The model's current price could not be confirmed.",
            Some(Kind::NotChecked) => {
                "This model was not checked; paid checks need separate approval."
            }
            Some(Kind::TimedOut) => "The model check timed out without a complete answer.",
            Some(Kind::Connection)
                if model
                    .detail
                    .starts_with("connection failed before a request was sent") =>
            {
                squad_protocol::public_failure::NOT_SENT
            }
            Some(Kind::Connection) => "The connection dropped during this model check.",
            Some(Kind::Busy) => {
                "The provider is rate limiting this model; its reset time is unknown."
            }
            Some(Kind::CheckBlocked) => {
                "Local budget or saved-data checks blocked this model check."
            }
            Some(Kind::BadResponse) => "The model returned an unreadable answer.",
            _ => "The model check failed without a recognized public cause.",
        };
        text.push_str(&format!("\nModel check {}: {cause}", index + 1));
    }
    let recommended = if failed.iter().any(|m| m.failure() == Some(Kind::NoAccess)) {
        "Review the key and model-access settings without generating work: https://openrouter.ai/settings"
    } else if failed
        .iter()
        .any(|m| m.failure() == Some(Kind::NeedsCredits))
    {
        "Review account credits and limits before approving any new check: https://openrouter.ai/settings/credits"
    } else if failed
        .iter()
        .any(|m| matches!(m.failure(), Some(Kind::TimedOut | Kind::Connection)))
    {
        "Inspect usage before considering another check: https://openrouter.ai/activity"
    } else {
        "Inspect the available models without checking them: squad catalog"
    };
    text.push_str(&format!("\n1. Recommended — {recommended}\n2. Edit the selected model settings locally; a later paid check needs separate approval.\n3. Exit; keep settings and saved work.\nFix: {recommended}\ndetails: model check response bodies withheld."));
    text.push_str(&format!("\n{}", report.charge_message()));
    text
}

pub fn render_payload(error: &squad_protocol::ErrorPayload) -> String {
    let (code, nested_status) =
        squad_protocol::public_failure::unwrap_error(error.code, error.text.as_str());
    let status = error.provider_status.or(nested_status);
    // A failure whose request durably started but left no local result is an
    // unknown charge, whatever code carried it.
    let result_unknown = error
        .recovery
        .as_ref()
        .is_some_and(|recovery| recovery.details["resultUnknown"] == true);
    if status.is_none()
        && !result_unknown
        && !matches!(
            code,
            ErrorCode::PROVIDER_ERROR
                | ErrorCode::PROVIDER_TIMEOUT
                | ErrorCode::PROVIDER_NETWORK_ERROR
                | ErrorCode::CONTEXT_TOO_LARGE
                | ErrorCode::MODE_INVALID_OUTPUT
                | ErrorCode::JUDGE_INVALID_MODE_OUTPUT
                | ErrorCode::JUDGE_INVALID_VERDICT
                | ErrorCode::JUDGE_INVALID_RANKING
        )
    {
        let mut text = render(code, error.text.as_str());
        if let Some(work) = error.work_id {
            text.push_str(&format!("\nReference: work {work}"));
        }
        return text;
    }
    let hint = error.provider_message.as_deref().unwrap_or("");
    let cause = if !matches!(
        code,
        ErrorCode::CONTEXT_TOO_LARGE | ErrorCode::MESSAGE_TOO_LARGE
    ) {
        error
            .text
            .as_str()
            .lines()
            .next()
            .and_then(squad_protocol::public_failure::recognized_cause)
    } else {
        None
    }
    .unwrap_or_else(|| squad_protocol::public_failure::cause(code, status, hint));
    let (recommended, alternative) = match status {
        Some(401) => (
            "Correct the rejected key before any further call: squad setup",
            "Inspect key settings: https://openrouter.ai/keys",
        ),
        Some(402) => (
            "Add credit at https://openrouter.ai/settings/credits, then send the request again",
            "Switch to free models instead: squad setup",
        ),
        Some(403) => (
            "Review account access and limits: https://openrouter.ai/settings",
            "Choose another model: squad setup",
        ),
        Some(404) => (
            "Pick another model: squad catalog shows what is available, then squad setup chooses it",
            "Check connection and access: squad doctor --online",
        ),
        Some(429) => (
            "Wait about a minute, then send the request again",
            "Switch to another model: squad setup",
        ),
        _ => (
            "Inspect the retained request and evidence, then correct the cause above without submitting more work",
            "Inspect configured models without generating replies: squad models",
        ),
    };
    let mut text = format!(
        "{cause}\n1. Recommended — {recommended}\n2. {alternative}\n3. Exit; keep saved work."
    );
    if hint == squad_protocol::public_failure::NOT_SENT {
        text.push_str("\nNo request was sent; no provider charge is possible for this attempt.");
    } else {
        // A provider status can accompany any stable code. No receipt reached
        // this boundary, so even a size/policy rejection cannot prove zero cost.
        text.push_str(&format!("\n{}", charge_text(Charge::Unknown)));
    }
    if let Some(work) = error.work_id {
        text.push_str(&format!("\nReference: work {work}"));
    }
    text.push_str(&format!(
        "\nFix: {recommended}\ndetails: {code:?}; provider body withheld."
    ));
    text
}

pub fn write_public_failure(code: ErrorCode, cause: &PublicCause) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr().lock(), "{}", render_public(code, cause));
}

/// Diagnostic reports retain their successful checks. Each failed check is
/// translated independently; interpolated paths and lower-layer Display are not
/// copied into a shareable command.result record.
pub fn diagnostic_report(report: &str) -> String {
    let lines = report.lines().collect::<Vec<_>>();
    let mut out = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        if let Some((label, raw)) = line.split_once(": FAIL - ") {
            let code = if label.contains("Credential presence") {
                ErrorCode::CREDENTIALS_MISSING
            } else if label.contains("Configuration") {
                ErrorCode::CONFIG_INVALID
            } else if label.contains("Data directory") || label.contains("Logging") {
                ErrorCode::DATA_DIR_NOT_WRITABLE
            } else {
                ErrorCode::UNAVAILABLE
            };
            let rendered = if lines
                .get(index + 1)
                .is_some_and(|line| line.starts_with("1. Recommended"))
            {
                // An existing boundary-rendered block is already safe.
                out.push(line.to_owned());
                index += 1;
                continue;
            } else {
                render(code, &format!("{label}: {raw}"))
            };
            out.push(format!("{label}: FAIL - {rendered}"));
            index += 1;
            if lines
                .get(index)
                .is_some_and(|line| line.starts_with("Fix:"))
            {
                index += 1;
            }
            continue;
        }
        out.push(line.to_owned());
        index += 1;
    }
    squad_protocol::public_failure::redact_text(&(out.join("\n") + "\n"))
}

pub fn notice(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    if [
        "could not",
        "cannot",
        "damaged",
        "unreadable",
        "failed",
        "unavailable",
    ]
    .iter()
    .any(|word| lower.contains(word))
    {
        render(ErrorCode::UNAVAILABLE, text)
    } else {
        text.to_owned()
    }
}

pub fn write_notice(text: &str) {
    use std::io::Write;
    let _ = writeln!(
        std::io::stderr().lock(),
        "{}",
        crate::presentation::text(&notice(text))
    );
}

pub fn install_panic_boundary() {
    std::panic::set_hook(Box::new(|_| {
        use std::io::Write;
        let text = "Squad stopped because an operation failed unexpectedly.\n1. Recommended: keep saved files and inspect the session before restarting.\n2. Report the failure with the session identifier, without credentials or request bodies.\n3. Exit; do not repeat paid work until usage has been checked.\ndetails: unexpected operation failure; private panic payload withheld.";
        let _ = writeln!(
            std::io::stderr().lock(),
            "{text}\n{}",
            squad_protocol::public_failure::UNKNOWN_CHARGE
        );
    }));
}

pub fn proof_failure(cause: &'static str, charge: Charge) -> String {
    format!(
        "{cause}\n1. Recommended: inspect the provider usage and retained proof before authorizing another call: https://openrouter.ai/activity\n2. Review model prices and proof limits without running checks: squad catalog\n3. Stop; keep the recorded proof and usage.\n{}\n",
        charge_text(charge)
    )
}

/// Typed errors emitted by read-only session discovery, outside main's return path.
pub fn write_failure(code: ErrorCode, diagnostic: &str) {
    use std::io::Write;
    let _ = writeln!(
        std::io::stderr().lock(),
        "{}",
        crate::presentation::text(&render(code, diagnostic))
    );
}

/// Session identity comes from main's selected Session, not provider prose.
pub fn render_with_session(code: ErrorCode, diagnostic: &str, session: Option<&str>) -> String {
    let mut text = render(code, diagnostic);
    if let Some(id) = session.and_then(|id| uuid::Uuid::parse_str(id).ok()) {
        text = text.replace(
            "squad -r export room",
            &format!("squad -r {id} export room"),
        );
        text.push_str(&format!("\nReference: selected session {id}"));
        if matches!(
            code,
            ErrorCode::PROVIDER_ERROR
                | ErrorCode::PROVIDER_TIMEOUT
                | ErrorCode::PROVIDER_NETWORK_ERROR
        ) || diagnostic.contains("Room feed closed")
        {
            text.push_str(&format!(
                "\nRead this session without generating work: squad -r {id} export room"
            ));
        }
    }
    text
}

/// Proof transport metadata is available here, so do not turn a known receipt
/// or a known-unsent request into an unknown charge.
pub fn proof_transport_failure(
    error: &squad_agents::openrouter::TransportError,
    cost: Option<f64>,
) -> String {
    use squad_agents::openrouter::TransportError as T;
    let charge = if matches!(error, T::RequestNotSent) {
        Charge::NotStarted
    } else {
        cost.filter(|cost| cost.is_finite() && *cost >= 0.0)
            .map_or(Charge::Unknown, Charge::Known)
    };
    let code = match error {
        T::FirstTokenTimeout { .. } | T::IdleTimeout | T::Deadline => ErrorCode::PROVIDER_TIMEOUT,
        T::Network | T::Disconnected => ErrorCode::PROVIDER_NETWORK_ERROR,
        _ => ErrorCode::PROVIDER_ERROR,
    };
    let hint = if matches!(error, T::RequestNotSent) {
        squad_protocol::public_failure::NOT_SENT
    } else {
        error
            .failure_kind()
            .map(|kind| kind.message())
            .unwrap_or("")
    };
    proof_failure(
        squad_protocol::public_failure::cause(code, error.http_status(), hint),
        charge,
    )
}

/// The executable parses here before the protected legacy exiting helper can
/// reflect rejected argument values. Generated help/version are nonfailure exits.
pub fn arguments() -> Result<crate::args::Cli, u8> {
    use clap::{CommandFactory, Parser};
    let parsed = crate::args::Cli::try_parse().and_then(|cli| {
        if matches!(&cli.command, Some(crate::args::Command::Send(send)) if send.quote.len() > 12) {
            Err(crate::args::Cli::command().error(
                clap::error::ErrorKind::TooManyValues,
                "--quote accepts at most 12 sequences",
            ))
        } else {
            Ok(cli)
        }
    });
    let error = match parsed {
        Ok(cli) => return Ok(cli),
        Err(error) => error,
    };
    let json = std::env::args_os().any(|arg| arg == "--json");
    let mut output = crate::output::Output {
        quiet: false,
        json,
        stdout: &mut std::io::stdout(),
        stderr: &mut std::io::stderr(),
    };
    if !error.use_stderr() {
        if json {
            let _ = output.record(serde_json::json!({"type":if error.kind() == clap::error::ErrorKind::DisplayVersion { "version" } else { "help" },"text":error.to_string()}));
        } else {
            let _ = error.print();
        }
        return Err(0);
    }
    let _ = output.argument_error(&error);
    Err(2)
}

/// Only bounded numeric facts from known local refusal templates survive.
fn numeric_facts(code: ErrorCode, text: &str) -> Option<String> {
    fn number(text: &str, prefix: &str) -> Option<u64> {
        text.split_once(prefix)?
            .1
            .split(|c: char| !c.is_ascii_digit())
            .next()?
            .parse()
            .ok()
    }
    match code {
        ErrorCode::CONTEXT_TOO_LARGE
            if text.split_once(": context ").is_some_and(|(model, _)| {
                !model.is_empty()
                    && model.chars().all(|c| {
                        c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_' | '.' | ':')
                    })
            }) =>
        {
            Some(format!(
                "The model's context limit is {} tokens; this step needs {} tokens ({} over the limit).",
                number(text, "context ")?,
                number(text, "requires ")?,
                number(text, "over by ")?
            ))
        }
        ErrorCode::TOURNAMENT_ENTRANTS_REQUIRED
            if text.starts_with("Tournament needs at least 3 entrants; ") =>
        {
            Some(format!(
                "{} selected; at least 3 distinct configured members are required.",
                number(text, "entrants; ")?
            ))
        }
        _ => None,
    }
}

pub fn argument_message(error: &clap::Error) -> String {
    let args = std::env::args_os()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    crate::args::argument_error(error, &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_keys_tokens_bodies_paths_and_error_chains_in_every_family() {
        for code in [
            ErrorCode::PROVIDER_ERROR,
            ErrorCode::INTERNAL_ERROR,
            ErrorCode::CONFIG_INVALID,
            ErrorCode::PROVIDER_TIMEOUT,
        ] {
            let text = render(
                code,
                "HTTP 500 sk-or-v1-0123456789abcdef token=secret /private/db: SQL failure request body: private prompt",
            );
            for private in [
                "sk-or-v1-0123456789abcdef",
                "secret",
                "/private/db",
                "SQL failure",
                "private prompt",
            ] {
                assert!(!text.contains(private), "{text}");
            }
            assert!(text.contains("Recommended"));
            assert!(text.contains("3. Exit"));
            assert!(text.contains("details:"));
        }
    }

    #[test]
    fn translates_each_reachable_family() {
        for (code, raw, expected) in [
            (ErrorCode::CREDENTIALS_MISSING, "", "No OpenRouter key"),
            (
                ErrorCode::CONFIG_INVALID,
                "Invalid key format",
                "invalid format",
            ),
            (
                ErrorCode::MODEL_UNAVAILABLE,
                "None of the 3 models answered",
                NO_MODELS,
            ),
            (
                ErrorCode::INTERNAL_ERROR,
                "Input exceeds 1 MiB",
                "Material exceeds the room input limit.",
            ),
            (ErrorCode::INTERNAL_ERROR, "Input is empty", "no text"),
            (
                ErrorCode::INTERNAL_ERROR,
                "Input must be readable UTF-8",
                "read as UTF-8",
            ),
            (
                ErrorCode::DATA_DIR_NOT_WRITABLE,
                "Could not write export: /secret",
                "file was not saved",
            ),
            (
                ErrorCode::UNAVAILABLE,
                "Session store is damaged",
                "read safely",
            ),
            (
                ErrorCode::MODEL_UNAVAILABLE,
                "MODEL_RESOLUTION_FAILED alias",
                "model shortcut has no validated current model target",
            ),
            (
                ErrorCode::MODE_INVALID_OUTPUT,
                "raw schema",
                "required format",
            ),
        ] {
            let text = render(code, raw);
            assert!(text.contains(expected), "{text}");
            assert!(text.contains("1. Recommended"));
            assert!(text.contains("3. Exit"));
        }
    }

    #[test]
    fn interruption_never_claims_no_charge_and_explains_readback() {
        for (code, raw) in [
            (ErrorCode::PROVIDER_TIMEOUT, "timeout"),
            (
                ErrorCode::INTERNAL_ERROR,
                "Room feed closed before request completion.",
            ),
        ] {
            let text = render(code, raw);
            assert!(text.contains("Cost unknown"));
            assert!(text.contains("https://openrouter.ai/activity"));
            assert!(text.contains("new potentially billable call"));
            assert!(!text.contains("No work started"));
        }
        assert!(charge_text(Charge::NotStarted).contains("no new provider charge"));
        assert!(charge_text(Charge::Known(0.25)).contains("$0.25"));
    }
}

#[cfg(test)]
mod local_failures_are_not_billable {
    use super::*;

    #[test]
    fn local_failures_never_warn_about_billable_provider_calls() {
        use ErrorCode::*;
        for code in [
            INVALID_STATE_TRANSITION,
            CONTEXT_TOO_LARGE,
            DAILY_MAX_REACHED,
        ] {
            let text = render(code, "");
            assert!(!text.contains("Cost unknown"), "{code:?}: {text}");
            assert!(!text.contains("may remain billable"), "{code:?}: {text}");
            assert!(
                text.contains("no new provider charge is possible"),
                "{code:?}: {text}"
            );
        }
    }

    #[test]
    fn failures_after_a_started_request_keep_the_warning() {
        use ErrorCode::*;
        for code in [
            PROVIDER_ERROR,
            PROVIDER_TIMEOUT,
            PROVIDER_NETWORK_ERROR,
            WORK_CANCELLED,
            COST_UNKNOWN,
            RATE_LIMITED,
            // Not provably pre-send: a worker or storage fault can follow a started request.
            INTERNAL_ERROR,
            NOT_READY,
            UNAVAILABLE,
            STORAGE_LIMIT,
            DATA_DIR_NOT_WRITABLE,
        ] {
            let text = render(code, "");
            assert!(text.contains("Cost unknown"), "{code:?}: {text}");
            assert!(
                !text.contains("No model call was started"),
                "{code:?}: {text}"
            );
        }
    }

    #[test]
    fn storage_failures_that_prove_no_request_was_made_stay_free() {
        use ErrorCode::*;
        for diagnostic in [
            "Could not write export: /x/y. denied",
            "The saved plan file is damaged (bad json), so it cannot be resumed.",
            "Squad could not read the saved plan file (cli-plan.json); permissions.",
        ] {
            let text = render(DATA_DIR_NOT_WRITABLE, diagnostic);
            assert!(!text.contains("Cost unknown"), "{text}");
            assert!(
                text.contains("no new provider charge is possible"),
                "{text}"
            );
        }
    }

    #[test]
    fn rate_limit_and_missing_credit_name_the_next_step() {
        let limited = render(ErrorCode::RATE_LIMITED, "");
        assert!(
            limited.contains("Wait about a minute, then send the request again"),
            "{limited}"
        );
        assert!(limited.contains("squad setup"), "{limited}");
        assert!(!limited.contains("doctor --online"), "{limited}");
        let credit = render(
            ErrorCode::PROVIDER_ERROR,
            "The OpenRouter account needs credits.",
        );
        assert!(
            credit.contains("Add credit at https://openrouter.ai/settings/credits"),
            "{credit}"
        );
        let spent = render(ErrorCode::DAILY_MAX_REACHED, "");
        assert!(spent.contains("--max-usd"), "{spent}");
        assert!(spent.contains("SQUAD_DAILY_MAX_USD"), "{spent}");
        assert!(spent.contains("request was not sent"), "{spent}");
    }
}

#[cfg(test)]
mod pre_dispatch_refusals_do_not_warn_about_started_calls {
    use super::*;

    const UNKNOWN: &str = squad_protocol::public_failure::UNKNOWN_CHARGE;
    const NONE_SENT: &str = squad_protocol::public_failure::NO_MODEL_CHARGE;

    #[test]
    fn an_unpriced_alias_refusal_says_nothing_was_sent() {
        let text = render(
            ErrorCode::COST_UNKNOWN,
            "The complete worst case cannot be bounded: OpenRouter lists no price for ~x/y-latest. No provider request was sent.",
        );
        assert!(!text.contains(UNKNOWN), "{text}");
        assert!(text.contains(NONE_SENT), "{text}");
    }

    #[test]
    fn a_missing_model_snapshot_says_nothing_was_sent() {
        let text = render(
            ErrorCode::MODEL_UNAVAILABLE,
            "No cached model snapshot exists.",
        );
        assert!(!text.contains(UNKNOWN), "{text}");
        assert!(text.contains(NONE_SENT), "{text}");
    }

    #[test]
    fn a_cost_refusal_about_a_missing_receipt_keeps_the_billable_warning() {
        let text = render(
            ErrorCode::COST_UNKNOWN,
            "A started call has no final receipt, so the cost is pending.",
        );
        assert!(text.contains("Cost unknown"), "{text}");
    }
}
#[cfg(test)]
mod approval_refusal_before_dispatch {
    use super::*;
    #[test]
    fn a_share_refusal_with_no_call_started_has_no_cost_unknown_paragraph() {
        let text = render(
            ErrorCode::COST_EXCEEDED_APPROVAL,
            "This saved step now needs $0.020266, above its approved $0.011064 share. Review a fresh quote (recommended), choose cheaper models, or cancel; no provider call was started.",
        );
        assert!(!text.contains("Cost unknown"), "{text}");
        assert!(!text.contains("may remain billable"), "{text}");
    }
}
