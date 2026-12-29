//! The step 1 flow: price, ask, write the PRDs at once, repair format if needed, combine.
//!
//! The engine runs as one task. The screen sends [`Cmd`]s and receives [`Ev`]s; neither
//! side shares state. A failed call is tried up to 3 times, then on each fallback model (members only).
use crate::{
    codepack::{self, Pack, PackOptions},
    config::{Config, Member},
    design::{self, Evidence},
    files::OutputDir,
    modes::Mode,
    money::{self, CallPlan, Cost, Micros, Quote, QuoteLine, SharedLedger},
    openrouter::{self, CallError, Catalog, Completion, Delta, ModelInfo, Sent},
    prompts,
};
mod asking;
mod seats;
use crate::cli_seats;
use asking::TYPICAL_ASK_OUT;
use rand::seq::SliceRandom;
#[cfg(test)]
pub(crate) use seats::assert_recovery_label_action;
#[cfg(all(test, unix))]
pub(crate) use seats::support as cli_test_support;
pub use seats::{
    RecoveryAction, RecoveryOption, RecoveryResolution, SeatProblem, SeatSize, smallest_first,
};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::{
    mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    watch,
};

/// The reason a writer shows when you skipped it.
pub(crate) const SKIPPED: &str = "Skipped by you.";

/// Resolves once the skip flag is set.
pub(crate) async fn skipped(rx: &mut watch::Receiver<bool>) {
    while !*rx.borrow_and_update() {
        if rx.changed().await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Members,
    Combine,
    /// Step 2: every member attacks the Ultimate PRD, then the leader rules and rewrites.
    Blow,
    /// Calling one failed member again, on the user's say-so.
    Retry(usize),
}

impl Kind {
    pub(crate) fn record_key(self) -> String {
        match self {
            Self::Members => "members".into(),
            Self::Combine => "combine".into(),
            Self::Blow => "blow".into(),
            Self::Retry(index) => format!("retry:{index}"),
        }
    }
}

/// From the screen to the engine.
#[derive(Debug)]
pub enum Cmd {
    SeatsConfigure(cli_seats::walkthrough::Action),
    /// Persist the completed shared draft, then reload routing for the next quote.
    SeatsReload,
    Seat(SeatCommand),
    /// The idea, exactly as typed.
    Submit(String),
    /// Spend what the last quote showed.
    Approve,
    /// Drop the last quote.
    Decline,
    /// Cancel an in-progress local proof or pending quote.
    Cancel,
    /// Ask what combining the finished PRDs would cost.
    PrepareCombine,
    /// [`Cmd::PrepareCombine`], and the price also covers one leader call that finds where the
    /// writers disagreed. After `Approve` the engine sends [`Ev::Ask`] and waits for
    /// [`Cmd::Decide`] before it combines. Outside Plan My Idea it is a plain `PrepareCombine`.
    PrepareCombineAsking,
    /// The answers to [`AskEv::Questions`], in order; empty lets the leader settle everything.
    /// The combine starts at once: its price was approved with the questions.
    Decide(Vec<crate::ask::Answer>),
    /// Ask what calling one failed member again would cost. Nothing is sent until `Approve`.
    PrepareRetry(usize),
    /// Stop one writer that is still running. Its hold is released and only what it spent counts.
    SkipMember(usize),
    /// Ask what blowing up the Ultimate PRD would cost. Nothing is sent until `Approve`.
    PrepareBlow,
    /// Hand the engine a result folder loaded from disk (`squad --open`); no model is called.
    Restore(Box<Restore>),
    /// Model Debate: everything it asks of the engine (see `crate::debate`).
    Debate(crate::debate::runner::DebateCmd),
    /// Code Review or Plan a New Feature: read the repository, then price the writers.
    SubmitCode(CodeJob),
    /// The fit check's choice: swap in models whose context window holds the pack.
    FitSwap,
    /// The fit check's choice: leave the tests out of the pack and price again.
    FitNoTests,
    /// The fit check's choice: read only these repo-relative paths and price again.
    FitPaths(Vec<String>),
    /// Bound what the stages after the writers would cost (the combine, and with `blow` the
    /// attack and ruling), from PRDs of an assumed worst-case length. Sends nothing to a model,
    /// leaves the pending quote alone and answers with [`Ev::Estimate`]. For the MCP server.
    /// With `swap`, a combine or blow stage whose window cannot hold the PRDs is re-priced with
    /// the proposed model swap (applied for the rest of the session), not reported as a failure.
    Estimate {
        blow: bool,
        swap: bool,
    },
}

/// What a code mode needs to start: which mode, which repository, and the feature text.
#[derive(Clone, Debug)]
pub struct CodeJob {
    pub mode: Mode,
    pub repo: PathBuf,
    pub opts: PackOptions,
    /// The feature as typed (Plan a New Feature); empty for a review.
    pub feature: String,
    /// An earlier code review of this repo, offered to the writers as context.
    pub context: Option<String>,
}

/// Recovery commands share one dispatch type across the engine and UIs.
#[derive(Debug)]
pub enum SeatCommand {
    UseOpenRouter {
        kind: Kind,
        seat: String,
    },
    Skip {
        kind: Kind,
        seat: String,
    },
    /// [`SeatCommand::UseOpenRouter`] for one stage only, with the seat's own model and no
    /// other fallback: what a caller without a screen consented to.
    PayStage {
        kind: Kind,
        seat: String,
    },
    Recheck {
        kind: Kind,
    },
    Pin {
        kind: Kind,
        cli: cli_seats::CliKind,
        path: PathBuf,
    },
    Prove {
        kind: Kind,
        cli: cli_seats::CliKind,
        seat: String,
    },
    FewerWriters,
    Reload,
}

/// The pack of the run in flight, shown on the repo and price screens and saved in `run.json`.
#[derive(Clone, Debug)]
pub struct PackInfo {
    pub mode: Mode,
    pub name: String,
    pub repo: PathBuf,
    pub files: usize,
    pub skipped: usize,
    pub lines: usize,
    pub tokens: u64,
    /// The realistic count, for showing the size against a plan seat's limit.
    pub est_tokens: u64,
    /// Characters and lines of the pack's text.
    pub size: (usize, usize),
    /// The file's path, when the pack is one file.
    pub only_file: Option<String>,
    pub bytes: u64,
    pub hash: String,
}

/// One model the pack does not fit.
#[derive(Clone, Debug)]
pub struct FitRow {
    /// Who: a member's nick, or "Squad Leader".
    pub who: String,
    pub model: String,
    pub context: u64,
}

/// The fit check found models whose context window cannot hold the pack and the answer.
#[derive(Clone, Debug)]
pub struct FitReport {
    pub kind: Kind,
    pub too_small: Vec<FitRow>,
    /// Tokens a call needs: the pack, the prompt and room for the answer.
    pub needed: u64,
    pub pack_tokens: u64,
    /// The model each too-small one would be swapped for; empty when no listed model fits.
    pub swap_to: Vec<(String, String)>,
    /// Leaving out tests or limiting paths is possible (only before the writers start).
    pub can_trim: bool,
    /// The pack holds tests that could be left out.
    pub has_tests: bool,
    /// Test files the pack's size limit already cut (so leaving tests out cannot help).
    pub tests_cut: usize,
}

#[derive(Debug)]
pub(crate) enum QuoteErr {
    Msg(String),
    Fit(Box<FitReport>),
    Seat(Vec<SeatProblem>),
}
impl From<String> for QuoteErr {
    fn from(message: String) -> Self {
        Self::Msg(message)
    }
}
impl From<&str> for QuoteErr {
    fn from(message: &str) -> Self {
        Self::Msg(message.to_owned())
    }
}

/// The run's code pack and what goes with it.
pub(crate) struct CodeCtx {
    pub(crate) job: CodeJob,
    pub(crate) pack: Arc<Pack>,
    /// The pack text, shared by every call as its cached first block.
    pub(crate) text: Arc<String>,
    /// The pack's token upper bound (every price and fit check uses it).
    pub(crate) tokens: u64,
    /// The realistic token count, used for the fit check and the window.
    pub(crate) est_tokens: u64,
    /// The pack's character count, for the Claude window rule (`money::pack_window_tokens`).
    pub(crate) chars: usize,
    /// The one line that stands for the request in prompts: the feature, or what is reviewed.
    pub(crate) idea: String,
    /// Design Review: the screenshots (also in `images`) and what was captured.
    pub(crate) evidence: Option<Arc<Evidence>>,
    /// Design Review: the screenshots as data URLs, sent with the user message of every call.
    pub(crate) images: Arc<Vec<String>>,
}

/// Tokens a combine or Blow it up call must keep free for its answer.
const FIT_OUTPUT_TOKENS: u64 = 32_000;
/// Tokens a writer call must keep free for its answer (a PRD is far shorter than a combine).
pub(crate) const MEMBER_FIT_OUTPUT_TOKENS: u64 = 16_000;

/// The answer room a call to `info` must keep free: the stage's minimum, or the model's own
/// completion limit when that is lower, so a smaller-output model still qualifies.
fn allowance(info: &ModelInfo, stage_min: u64) -> u64 {
    stage_min.min(info.max_completion.unwrap_or(stage_min))
}

/// An earlier run, loaded from its folder.
#[derive(Debug)]
pub struct Restore {
    pub idea: String,
    pub dir: OutputDir,
    /// One slot per configured member.
    pub plans: Vec<Option<String>>,
    pub ultimate: Option<String>,
}

#[derive(Clone, Debug)]
pub enum MemberEv {
    Running,
    /// The exact messages about to be sent to `model`, before any answer.
    Prompt {
        label: String,
        model: String,
        system: Option<String>,
        user: String,
    },
    /// Answer text that just arrived.
    Text(String),
    /// Reasoning text that just arrived.
    Think(String),
    Repairing,
    /// A free refusal (429, 404) is being waited out; the call goes again soon.
    Retrying(String),
    /// This member's own model failed three times; this fallback model is being called.
    Fallback(String),
    Done {
        text: String,
        warning: Option<String>,
        cost: Cost,
    },
    Failed {
        reason: String,
        cost: Cost,
    },
    /// An attacker left out of the round before any call, and why. Not a failure.
    SatOut(String),
}

/// The question call before a combine started with [`Cmd::PrepareCombineAsking`]. It ends with
/// `Questions` (the engine then waits for [`Cmd::Decide`]) or `Skipped` (the combine starts by
/// itself), never with a failure of the combine.
#[derive(Clone, Debug)]
pub enum AskEv {
    Running,
    Retrying(String),
    /// At least one question.
    Questions {
        questions: Vec<crate::ask::Question>,
        cost: Cost,
    },
    /// No question worth asking, or the call failed; `reason` is one plain sentence.
    Skipped {
        reason: String,
        cost: Cost,
    },
}

#[derive(Clone, Debug)]
pub enum CombineEv {
    Retrying(String),
    Running,
    Prompt {
        label: String,
        model: String,
        system: Option<String>,
        user: String,
    },
    Text(String),
    Think(String),
    Done {
        text: String,
        warning: Option<String>,
        cost: Cost,
        path: PathBuf,
    },
    Failed {
        reason: String,
        cost: Cost,
    },
}

/// The findings file: its text, and where it was saved.
#[derive(Clone, Debug)]
pub struct Findings {
    pub text: String,
    pub path: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub enum RuleEv {
    Running,
    Prompt {
        label: String,
        model: String,
        system: Option<String>,
        user: String,
    },
    Text(String),
    Think(String),
    Retrying(String),
    Done {
        rulings: String,
        /// The revised PRD, when it passed the guard and was saved.
        v2: Option<(String, PathBuf)>,
        /// Why v1 stays the Ultimate PRD, when v2 was not kept.
        kept_v1: Option<String>,
        warning: Option<String>,
        cost: Cost,
        findings: Findings,
    },
    Failed {
        reason: String,
        cost: Cost,
        findings: Option<Findings>,
    },
}

/// From the engine to the screen.
#[derive(Clone, Debug)]
pub enum Ev {
    SeatsConfig(Option<cli_seats::walkthrough::View>),
    /// Pricing was cancelled by the user; no recovery decision is needed.
    PricingCancelled(Kind),
    /// The seats changed: what each writer's plan now takes, smallest first.
    PlanRooms(Vec<(cli_seats::CliKind, u64)>),
    /// The same for Plan a New Feature, whose words take other room than a review's.
    FeatureRooms(Vec<(cli_seats::CliKind, u64)>),
    /// Whether leaving out the tests brings every refused writer under its limits.
    LeaveTestsOut(bool),
    /// Sent with a too-big refusal: the rooms of the writers still in the run.
    RunRooms(Vec<(cli_seats::CliKind, u64)>),
    /// The price check is waiting for a seat another Squad run holds; None when it has it.
    SeatBusy(Option<cli_seats::CliKind>),
    Seats(cli_seats::plan::SeatQuote),
    SeatIssue {
        kind: Kind,
        problems: Vec<SeatProblem>,
    },
    Pricing(Kind),
    Quote {
        kind: Kind,
        quote: Quote,
        /// Seat-related paid routing must be approved even under YOLO.
        requires_price_approval: bool,
        /// Members that cannot be priced and so will not be called: (nick, reason).
        skipped: Vec<(String, String)>,
    },
    Failed {
        kind: Kind,
        message: String,
    },
    Started {
        folder: PathBuf,
    },
    /// A member's PRD was saved to this file.
    Saved {
        index: usize,
        path: PathBuf,
    },
    Member(usize, MemberEv),
    /// Ask me first: the question call before the combine.
    Ask(AskEv),
    Combine(CombineEv),
    /// One member's attack on the Ultimate PRD (same events as writing a PRD).
    Attack(usize, MemberEv),
    Rule(RuleEv),
    /// Model Debate: everything the engine tells its screen.
    Debate(crate::debate::runner::DebateEv),
    /// The code pack was read: its size, for the screens and `run.json`.
    Pack(PackInfo),
    /// Plain-words lines for the price screen that follows (the pack, and what caching changes).
    QuoteNote(Vec<String>),
    /// Some model cannot hold the pack: the screen asks which way out to take.
    Fit(FitReport),
    /// The answer to [`Cmd::Estimate`]: the worst case of the combine and of Blow it up.
    Estimate {
        combine: Micros,
        blow: Micros,
        /// What the combine and Blow it up typically cost together (display only; the
        /// worst cases above are what is held).
        typical: Micros,
        /// Typical OpenRouter cost of the stages routed to plans, never clamped to $0.
        plan_counterfactual: Option<Micros>,
        /// Model swaps applied to make the later stages fit (`from`, `to`).
        swapped: Vec<(String, String)>,
    },
}

/// Why the combine of an asking request was given up.
const ASK_CANCELLED: &str = "Cancelled before the combine. Only the question call was charged.";

/// Attempts on each model before moving on.
const ATTEMPTS: usize = 3;

/// Client errors that a retry of the same request cannot change: bad request, refused key,
/// forbidden, model not found, unprocessable. Rate limits (429), server errors and timeouts
/// are not in this list and keep their retries.
pub(crate) fn retry_cannot_help(status: Option<u16>) -> bool {
    matches!(status, Some(400 | 401 | 403 | 404 | 422))
}

/// The plain-words start of a failure whose prompt was refused as too big for the model's window.
pub const PROMPT_TOO_BIG: &str = "The prompt was too big for";

/// True when a failure reason says the prompt did not fit the model's window.
/// How many calls a failure reason reports (`Chain::failed` writes the count of a multi-attempt one).
pub fn attempts_made(reason: &str) -> usize {
    reason
        .split_once(" attempts failed:")
        .and_then(|(n, _)| n.trim().parse().ok())
        .unwrap_or(1)
}

pub fn is_prompt_too_big(reason: &str) -> bool {
    reason.contains(PROMPT_TOO_BIG)
}

/// One model a call may be sent to, with its worst-case plan.
#[derive(Clone)]
pub(crate) struct Step {
    pub(crate) model: String,
    pub(crate) plan: CallPlan,
}
pub(crate) struct AttemptInfo {
    pub(crate) cli_user: Option<String>,
    pub(crate) step: usize,
    pub(crate) attempt: usize,
    pub(crate) model: String,
    pub(crate) label: String,
}
pub(crate) struct Chain {
    pub(crate) cli: Option<cli_seats::health::CliOutcome>,
    /// An OpenRouter step was refused with HTTP 402.
    pub(crate) out_of_credits: bool,
    pub(crate) result: Result<(Completion, usize), String>,
    pub(crate) cost: Cost,
}
impl Chain {
    fn skipped(mut errors: Vec<String>, cost: Cost, cli: bool) -> Self {
        if cli {
            errors.clear();
        }
        errors.push(SKIPPED.to_owned());
        Self::failed(errors, cost)
    }
    fn failed(errors: Vec<String>, cost: Cost) -> Self {
        let reason = if errors.len() == 1 {
            errors[0].clone()
        } else {
            format!(
                "{} attempts failed:\n{}",
                errors.len(),
                errors
                    .iter()
                    .enumerate()
                    .map(|(i, e)| format!("{}. {e}", i + 1))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        };
        Self {
            result: Err(reason),
            cli: None,
            out_of_credits: false,
            cost,
        }
    }
}

/// `minimax/minimax-m4` is shown as `minimax-m4`.
pub fn short_model(id: &str) -> &str {
    id.trim_start_matches('~').rsplit('/').next().unwrap_or(id)
}

struct PendingMembers {
    idea: String,
    runs: Vec<MemberRun>,
    total: Micros,
}
struct MemberRun {
    index: usize,
    member: Member,
    plan: CallPlan,
    /// Held for a possible format repair, with the pricing needed to run one.
    repair: Option<CallPlan>,
}
struct PendingCombine {
    plan: CallPlan,
    user: String,
    /// `plan-a.prd = gpt (model)` lines: which member wrote which anonymised source.
    sources: Vec<String>,
    /// The question call to run first; only in an asking quote.
    ask: Option<asking::PendingAsk>,
    /// The decisions block `user` carries, once the questions are answered.
    decisions: Option<String>,
}

/// Why a Gemini writer does not attack when paid fallback is not allowed.
const WRITER_ONLY_ATTACK_SKIPPED: &str = "Writer-only CLI seat: its attack is a paid OpenRouter call and fallback is not allowed, so it is left out.";
/// How long a PRD is assumed to be when the later stages are bounded before it exists: the most
/// a writer is allowed to produce, so the estimate is a true upper bound.
const ESTIMATE_PRD_TOKENS: usize = openrouter::MAX_OUTPUT_TOKENS as usize;
/// Real markdown runs about four characters per token, so a PRD that fills a writer's output
/// allowance is about this many characters long, and the prompt counter (three characters per
/// token) counts it as ~1.33x that many tokens. The estimate stand-ins use the same size, so the
/// counting of a real stage for any PRD within the allowance cannot exceed the estimate.
const PRD_CHARS_PER_TOKEN: usize = 4;
/// Starts the line a failed ruling adds when its paid cover was dearer than the approved one.
pub(crate) const RULING_COVER_NOT_SENT: &str = "The paid cover for the ruling was not sent:";
/// Output ceiling for the combine: the leader writes analysis, master PRD and audit in one answer.
const COMBINE_MAX_OUTPUT_TOKENS: u64 = 128_000;
struct PendingBlow {
    idea: String,
    ultimate: String,
    attackers: Vec<AttackRun>,
    /// (index, nick, reason) of members that sit this round out: told to the screens once the
    /// round is approved, and kept in the findings file.
    sat_out: Vec<(usize, String, String)>,
    leader: CallPlan,
    /// The most the paid cover of a routed ruling was quoted at.
    ruling_cover: Micros,
    total: Micros,
}
struct AttackRun {
    index: usize,
    member: Member,
    plan: CallPlan,
}
struct PendingRetry {
    run: MemberRun,
    total: Micros,
}

/// Timing the engine can be told to change, for tests.
#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    /// The flat wait between attempts. A provider's `Retry-After` replaces it only when longer
    /// (capped at 60 s).
    pub retry_wait: Duration,
}
impl Default for Tuning {
    fn default() -> Self {
        Self {
            retry_wait: Duration::from_secs(5),
        }
    }
}

pub(crate) struct Shared {
    pub(crate) debate_prepare_cancel: Mutex<tokio_util::sync::CancellationToken>,
    run_cancel: Mutex<tokio_util::sync::CancellationToken>,
    pub(crate) seats: std::sync::RwLock<cli_seats::SeatState>,
    cli_health: Mutex<cli_seats::health::Cache>,
    run_folder: Mutex<Option<PathBuf>>,
    seat_baseline: Mutex<std::collections::BTreeMap<String, cli_seats::record::StageEstimate>>,
    estimating: std::sync::atomic::AtomicBool,
    /// The decisions the current Ultimate PRD was written from; later stages obey them.
    decisions: Mutex<Option<String>>,
    /// The last combine price requested was [`Cmd::PrepareCombineAsking`], so pricing it
    /// again (fit swap, seat recovery) keeps asking.
    ask_combine: std::sync::atomic::AtomicBool,
    seat_off: Mutex<std::collections::HashSet<String>>,
    /// Seats moved to OpenRouter for one stage; see [`SeatCommand::PayStage`].
    stage_paid: Mutex<std::collections::HashMap<String, Kind>>,
    seat_skip: Mutex<std::collections::HashSet<String>>,
    cli_overflowed: Mutex<std::collections::HashMap<String, usize>>,
    cli_permits: Mutex<
        std::collections::BTreeMap<cli_seats::CliKind, Arc<crate::cli_seats::calls::Limiter>>,
    >,
    tuning: Tuning,
    pub(crate) cfg: Config,
    http: reqwest::Client,
    pub(crate) ledger: SharedLedger,
    pub(crate) tx: UnboundedSender<Ev>,
    cwd: PathBuf,
    catalog: Mutex<Option<Catalog>>,
    /// The fallback model that actually wrote a member's PRD, by member index.
    used: Mutex<std::collections::HashMap<usize, String>>,
    /// A skip flag for each writer that is running, by member index.
    skips: Mutex<std::collections::HashMap<usize, watch::Sender<bool>>>,
    /// The code pack of the run in flight; none for Plan My Idea.
    code: Mutex<Option<Arc<CodeCtx>>>,
    /// Models swapped for ones that fit the pack: original id to replacement.
    swaps: Mutex<std::collections::HashMap<String, String>>,
    /// The swaps the last fit report proposed, applied when the screen says so.
    proposed: Mutex<Vec<(String, String)>>,
    /// One line per code-mode PRD the citation fixer touched or left alone, for the run notes.
    citations: Mutex<Vec<String>>,
    /// When each model last answered a call that carried the pack (its cache is likely warm).
    warm: Mutex<std::collections::HashMap<String, std::time::Instant>>,
    /// Why a reopened code run cannot go on (its saved pack is missing or changed).
    unusable: Mutex<Option<String>>,
    /// Models whose provider refused a prompt as too big for the window. Whatever Squad's
    /// estimate said, they never count as fitting again, so the fit screen offers a way out.
    overflowed: Mutex<std::collections::HashMap<String, u64>>,
}

/// Start the engine task. `cwd` is where `squad-prds/` is created.
pub fn spawn(
    cfg: Config,
    cwd: PathBuf,
    ledger: SharedLedger,
) -> Result<(UnboundedSender<Cmd>, UnboundedReceiver<Ev>), String> {
    spawn_tuned(cfg, cwd, ledger, Tuning::default())
}

pub fn spawn_tuned(
    cfg: Config,
    cwd: PathBuf,
    ledger: SharedLedger,
    tuning: Tuning,
) -> Result<(UnboundedSender<Cmd>, UnboundedReceiver<Ev>), String> {
    let (cmd_tx, mut cmd_rx) = unbounded_channel::<(Cmd, tokio_util::sync::CancellationToken)>();
    let (tx, rx) = unbounded_channel::<Ev>();
    let shared = make_shared(cfg, cwd, ledger, tuning, tx)?;
    let (ingress_tx, mut ingress_rx) = unbounded_channel::<Cmd>();
    let mut ingress_cancel = shared.run_cancel.lock().unwrap().clone();
    tokio::spawn(async move {
        let mut seats_cancel = tokio_util::sync::CancellationToken::new();
        while let Some(cmd) = ingress_rx.recv().await {
            if matches!(&cmd, Cmd::SeatsConfigure(_) | Cmd::SeatsReload) {
                if matches!(
                    &cmd,
                    Cmd::SeatsConfigure(cli_seats::walkthrough::Action::Back)
                ) {
                    seats_cancel.cancel();
                } else if seats_cancel.is_cancelled() {
                    seats_cancel = tokio_util::sync::CancellationToken::new();
                }
                if cmd_tx.send((cmd, seats_cancel.clone())).is_err() {
                    break;
                }
                continue;
            }
            if matches!(cmd, Cmd::Cancel | Cmd::Decline) {
                ingress_cancel.cancel();
                seats_cancel.cancel();
            } else if ingress_cancel.is_cancelled() {
                ingress_cancel = tokio_util::sync::CancellationToken::new();
            }
            // Each queued command keeps its epoch's token, including a Cancel
            // received before the engine starts that command's health checks.
            if cmd_tx.send((cmd, ingress_cancel.clone())).is_err() {
                break;
            }
        }
        ingress_cancel.cancel();
        seats_cancel.cancel();
    });
    let debate_tx = crate::debate::runner::spawn(shared.clone());
    tokio::spawn(async move {
        let mut idea = String::new();
        let mut pending: Option<PendingMembers> = None;
        let mut combine: Option<PendingCombine> = None;
        let mut retry: Option<PendingRetry> = None;
        let mut blow: Option<PendingBlow> = None;
        let mut ultimate: Option<String> = None;
        // An approved combine whose questions are being asked or answered.
        let mut asking: Option<asking::Asking> = None;
        // The stage whose fit check is waiting for the user's choice.
        let mut fit: Option<Kind> = None;
        let mut dir: Option<OutputDir> = None;
        let mut writers_started = false;
        let mut seats_draft: Option<cli_seats::walkthrough::Draft> = None;
        let mut plans: Vec<Option<String>> = Vec::new();
        // PRDs finish on their own tasks; this channel carries them back for combining.
        let (done_tx, mut done_rx) = unbounded_channel::<(usize, String)>();
        let (ult_tx, mut ult_rx) = unbounded_channel::<String>();
        let mut queued = std::collections::VecDeque::new();
        loop {
            tokio::select! {
                biased;
                Some(text) = ult_rx.recv() => ultimate = Some(text),
                Some((index, text)) = done_rx.recv() => {
                    if plans.len() <= index {
                        plans.resize(index + 1, None);
                    }
                    plans[index] = Some(text);
                }
                cmd = async { match queued.pop_front() { Some(cmd) => Some(cmd), None => cmd_rx.recv().await } } => {
                    let Some((cmd, cancel)) = cmd else { break };
                    let cmd = match cmd {
                        Cmd::SeatsConfigure(action) if action != cli_seats::walkthrough::Action::Save => {
                            shared.configure_seats(action, &mut seats_draft, &cancel).await;
                            continue;
                        }
                        Cmd::SeatsReload | Cmd::SeatsConfigure(_) => {
                            if shared.configure_seats(cli_seats::walkthrough::Action::Save, &mut seats_draft, &cancel).await {
                                // Only a successful save invalidates previous routing.
                                pending = None; combine = None; retry = None; blow = None;
                                shared.send_plan_rooms();
                            }
                            continue;
                        }
                        Cmd::Seat(cmd) => {
                            *shared.run_cancel.lock().unwrap() = cancel;
                            shared.handle_seat_command(cmd, &idea, writers_started, &mut pending, &mut retry, &mut fit, &mut cmd_rx, &mut queued).await;
                            continue;
                        }
                        cmd => cmd,
                    };
                    *shared.run_cancel.lock().unwrap() = cancel;
                    match cmd {
                        Cmd::Seat(_) | Cmd::SeatsConfigure(_) | Cmd::SeatsReload => continue,
                        Cmd::Submit(text) => {
                            shared.drop_asking(&mut asking).await;
                            shared.decide_on(None);
                            idea = text;
                            writers_started = false;
                            pending = None;
                            combine = None;
                            retry = None;
                            blow = None;
                            ultimate = None;
                            fit = None;
                            shared.forget_code();
                            shared.announce_members(&idea, &mut pending, &mut fit).await;
                        }
                        Cmd::SubmitCode(job) => {
                            shared.drop_asking(&mut asking).await;
                            shared.decide_on(None);
                            writers_started = false;
                            pending = None;
                            combine = None;
                            retry = None;
                            blow = None;
                            ultimate = None;
                            fit = None;
                            shared.forget_code();
                            let _ = shared.tx.send(Ev::Pricing(Kind::Members));
                            match shared.begin_code(job).await {
                                Ok(text) => {
                                    idea = text;
                                    shared.announce_members(&idea, &mut pending, &mut fit).await;
                                }
                                Err(message) => {
                                    let _ = shared.tx.send(Ev::Failed { kind: Kind::Members, message });
                                }
                            }
                        }
                        Cmd::FitSwap | Cmd::FitNoTests | Cmd::FitPaths(_) => {
                            let Some(kind) = fit else { continue };
                            let ok = match &cmd {
                                Cmd::FitSwap => shared.apply_swaps(),
                                Cmd::FitNoTests => shared.rebuild_pack(|o| o.include_tests = false).await.is_ok(),
                                Cmd::FitPaths(paths) => {
                                    let paths = paths.clone();
                                    shared.rebuild_pack(move |o| o.only = paths).await.is_ok()
                                }
                                _ => false,
                            };
                            if !ok {
                                let _ = shared.tx.send(Ev::Failed {
                                    kind,
                                    message: "That choice could not be applied: no listed model has a window big enough for the pack, or the pack could not be read again. Nothing was sent.".into(),
                                });
                                fit = None;
                                continue;
                            }
                            fit = None;
                            match kind {
                                Kind::Combine => {
                                    let finished = shared.finished(&plans);
                                    shared.announce_combine(&idea, finished, &mut combine, &mut fit).await;
                                }
                                Kind::Blow => {
                                    if let Some(text) = ultimate.clone() {
                                        let idea = shared.decided_idea(&idea);
                                        shared.announce_blow(&idea, &text, &mut blow, &mut fit).await;
                                    }
                                }
                                _ => shared.announce_members(&idea, &mut pending, &mut fit).await,
                            }
                        }
                        Cmd::Approve => {
                            if let Some(prepared) = pending.take() {
                                match shared.start_members(prepared, &mut dir, done_tx.clone()) {
                                    Ok(()) => {
                                        writers_started = true;
                                        plans = vec![None; shared.cfg.members.len()];
                                    }
                                    Err(message) => {
                                        let _ = shared.tx.send(Ev::Failed { kind: Kind::Members, message });
                                    }
                                }
                            } else if let Some(mut prepared) = combine.take()
                                && let Some(dir) = &dir
                            {
                                // Both calls of an asking combine are held together.
                                let held = prepared.plan.max_micros
                                    + prepared.ask.as_ref().map_or(0, |a| a.plan.max_micros);
                                let reserve = shared.ledger.lock().map_err(|_| money::Refusal::Storage).and_then(|mut l| {
                                    l.reserve(held, money::usd_up(shared.cfg.daily_max_usd))
                                });
                                match reserve {
                                    Ok(()) => {
                                        shared.approve_seat_estimate(Kind::Combine, &dir.path);
                                        match prepared.ask.take() {
                                            Some(call) => asking = Some(shared.start_ask(call, prepared, dir.clone())),
                                            None => shared.start_combine(prepared, dir.clone(), ult_tx.clone()),
                                        }
                                    }
                                    Err(refusal) => {
                                        let message = refusal.to_string();
                                        let _ = shared.tx.send(Ev::Failed { kind: Kind::Combine, message });
                                    }
                                }
                            } else if let Some(prepared) = blow.take()
                                && let Some(dir) = &dir
                            {
                                let reserve = shared.ledger.lock().map_err(|_| money::Refusal::Storage).and_then(|mut l| {
                                    l.reserve(prepared.total, money::usd_up(shared.cfg.daily_max_usd))
                                });
                                match reserve {
                                    Ok(()) => {
                                        shared.approve_seat_estimate(Kind::Blow, &dir.path);
                                        let (s, dir) = (shared.clone(), dir.clone());
                                        tokio::spawn(async move { s.run_blow(prepared, dir).await });
                                    }
                                    Err(refusal) => {
                                        let message = refusal.to_string();
                                        let _ = shared.tx.send(Ev::Failed { kind: Kind::Blow, message });
                                    }
                                }
                            } else if let Some(prepared) = retry.take()
                                && let Some(dir) = &dir
                            {
                                let index = prepared.run.index;
                                let reserve = shared.ledger.lock().map_err(|_| money::Refusal::Storage).and_then(|mut l| {
                                    l.reserve(prepared.total, money::usd_up(shared.cfg.daily_max_usd))
                                });
                                match reserve {
                                    Ok(()) => {
                                        shared.approve_seat_estimate(Kind::Retry(index), &dir.path);
                                        let s = shared.clone();
                                        let (dir, done) = (dir.clone(), done_tx.clone());
                                        let (system, user) = (shared.system_for(), shared.member_user(&idea));
                                        tokio::spawn(async move {
                                            s.run_member(prepared.run, system, user, dir, done, "Retry").await
                                        });
                                    }
                                    Err(refusal) => {
                                        let message = refusal.to_string();
                                        let _ = shared.tx.send(Ev::Failed { kind: Kind::Retry(index), message });
                                    }
                                }
                            }
                        }
                        Cmd::Estimate { blow: with_blow, swap } => {
                            let idea = shared.decided_idea(&idea);
                            shared.estimating.store(true, std::sync::atomic::Ordering::Relaxed);
                            let estimate = shared.estimate_rest(&idea, with_blow, swap).await;
                            shared.estimating.store(false, std::sync::atomic::Ordering::Relaxed);
                            match estimate {
                                Ok((combine, blow, swapped)) => {
                                    let typical = shared.typical_later(with_blow, combine + blow).await;
                                    let plan_counterfactual = shared.baseline_later(with_blow).await;
                                    let _ = shared.tx.send(Ev::Estimate { combine, blow, typical, plan_counterfactual, swapped });
                                }
                                Err(QuoteErr::Seat(problems)) => {
                                    let _ = shared.tx.send(Ev::SeatIssue { kind: Kind::Combine, problems });
                                }
                                Err(error) => {
                                    let message = match error { QuoteErr::Msg(m) => m, QuoteErr::Fit(r) => format!("A model's context window cannot hold the later stages (about {} tokens needed).", r.needed), QuoteErr::Seat(_) => unreachable!() };
                                    let _ = shared.tx.send(Ev::Failed { kind: Kind::Combine, message });
                                }
                            }
                        }
                        Cmd::Debate(command) => {
                            shared.prepare_debate(&command);
                            let _ = debate_tx.send(command);
                        }
                        Cmd::SkipMember(index) => {
                            if let Ok(skips) = shared.skips.lock()
                                && let Some(flag) = skips.get(&index)
                            {
                                let _ = flag.send(true);
                            }
                        }
                        Cmd::Decline | Cmd::Cancel => {
                            fit = None;
                            blow = None;
                            pending = None;
                            combine = None;
                            retry = None;
                            if let Some(spent) = shared.drop_asking(&mut asking).await {
                                // Stopped mid-call: end the question stage with what it cost.
                                if let Some(cost) = spent.filter(|c| c.micros > 0 || c.unknown) {
                                    let reason = "Cancelled.".into();
                                    let _ = shared.tx.send(Ev::Ask(AskEv::Skipped { reason, cost }));
                                }
                                let _ = shared.tx.send(Ev::Combine(CombineEv::Failed {
                                    reason: ASK_CANCELLED.into(),
                                    cost: Cost::default(),
                                }));
                            }
                        }
                        Cmd::Restore(run) => {
                            shared.drop_asking(&mut asking).await;
                            writers_started = true;
                            let run = *run;
                            idea = run.idea;
                            dir = Some(run.dir);
                            plans = run.plans;
                            plans.resize(shared.cfg.members.len(), None);
                            ultimate = run.ultimate;
                            (pending, combine, retry, blow) = (None, None, None, None);
                            fit = None;
                            shared.decide_on(dir.as_ref().and_then(OutputDir::read_decisions));
                            if let Some(d) = &dir {
                                shared.restore_code(&d.path);
                                *shared.run_folder.lock().unwrap() = Some(d.path.clone());
                            }
                        }
                        Cmd::PrepareBlow => {
                            shared.stage_paid.lock().unwrap().retain(|_, k| *k == Kind::Blow);
                            let Some(text) = ultimate.clone().filter(|_| dir.is_some()) else {
                                let _ = shared.tx.send(Ev::Failed {
                                    kind: Kind::Blow,
                                    message: "Blow it up needs the Ultimate PRD first.".into(),
                                });
                                continue;
                            };
                            if let Some(message) = shared.unusable_reason() {
                                let _ = shared.tx.send(Ev::Failed { kind: Kind::Blow, message });
                                continue;
                            }
                            (pending, combine, retry, blow) = (None, None, None, None);
                            shared.drop_asking(&mut asking).await;
                            let idea = shared.decided_idea(&idea);
                            shared.announce_blow(&idea, &text, &mut blow, &mut fit).await;
                        }
                        Cmd::PrepareRetry(index) => {
                            shared.drop_asking(&mut asking).await;
                            blow = None;
                            pending = None;
                            combine = None;
                            retry = None;
                            let kind = Kind::Retry(index);
                            let _ = shared.tx.send(Ev::Pricing(kind));
                            if let Some(message) = shared.unusable_reason() {
                                let _ = shared.tx.send(Ev::Failed { kind, message });
                                continue;
                            }
                            match shared.quote_retry(index, &idea, dir.is_some()).await {
                                Ok((quote, prepared)) => {
                                    retry = Some(prepared);
                                    let _ = shared.tx.send(Ev::Quote { kind, requires_price_approval: shared.seat_price_approval(kind), quote, skipped: vec![] });
                                }
                                Err(QuoteErr::Seat(problems)) => shared.quote_failed(kind, QuoteErr::Seat(problems), &mut fit),
                                Err(QuoteErr::Msg(message)) => shared.quote_failed(kind, QuoteErr::Msg(message), &mut fit),
                                Err(QuoteErr::Fit(report)) => {
                                    let message = format!(
                                        "{} cannot hold this code and the answer (about {} tokens needed), so nothing was sent. Price the members again to pick a model that fits.",
                                        report.too_small.first().map_or("That model", |r| r.model.as_str()),
                                        report.needed
                                    );
                                    let _ = shared.tx.send(Ev::Failed { kind, message });
                                }
                            }
                        }
                        Cmd::Decide(answers) => {
                            shared.decide(&mut asking, &answers, &idea, ult_tx.clone());
                        }
                        Cmd::PrepareCombine | Cmd::PrepareCombineAsking => {
                            shared.stage_paid.lock().unwrap().retain(|_, k| *k == Kind::Combine);
                            shared.drop_asking(&mut asking).await;
                            shared.ask_combine.store(
                                matches!(cmd, Cmd::PrepareCombineAsking),
                                std::sync::atomic::Ordering::Relaxed,
                            );
                            let finished = shared.finished(&plans);
                            if finished.len() < 2 {
                                let _ = shared.tx.send(Ev::Failed {
                                    kind: Kind::Combine,
                                    message: "Combine needs at least two finished PRDs.".into(),
                                });
                                continue;
                            }
                            pending = None;
                            retry = None;
                            blow = None;
                            shared.announce_combine(&idea, finished, &mut combine, &mut fit).await;
                        }
                    }
                }
                // After the commands: a queued Decline beats a call that just finished.
                chain = asking::finished(&mut asking) => {
                    shared.asked(&mut asking, chain, ult_tx.clone());
                }
            }
        }
        // The front end is gone: nothing may stay held for a combine that will not start.
        shared.drop_asking(&mut asking).await;
    });
    Ok((ingress_tx, rx))
}

fn make_shared(
    cfg: Config,
    cwd: PathBuf,
    ledger: SharedLedger,
    tuning: Tuning,
    tx: UnboundedSender<Ev>,
) -> Result<Arc<Shared>, String> {
    Ok(Arc::new(Shared {
        debate_prepare_cancel: Mutex::new(tokio_util::sync::CancellationToken::new()),
        run_cancel: Mutex::new(tokio_util::sync::CancellationToken::new()),
        cli_health: Mutex::new(cli_seats::health::Cache::default()),
        run_folder: Mutex::new(None),
        seat_baseline: Mutex::new(Default::default()),
        estimating: std::sync::atomic::AtomicBool::new(false),
        ask_combine: std::sync::atomic::AtomicBool::new(false),
        decisions: Mutex::new(None),
        seats: std::sync::RwLock::new(cli_seats::SeatState {
            router: cli_seats::SeatRouter {
                seats: cfg.seats.clone(),
                settings: cfg.cli.clone(),
            },
            settings: cfg.cli.clone(),
        }),
        seat_off: Mutex::new(Default::default()),
        stage_paid: Mutex::new(Default::default()),
        seat_skip: Mutex::new(Default::default()),
        cli_overflowed: Mutex::new(Default::default()),
        cli_permits: Mutex::new(
            cli_seats::CliKind::ALL
                .into_iter()
                .map(|k| {
                    (
                        k,
                        Arc::new(crate::cli_seats::calls::Limiter::new(
                            cli_seats::CliKind::resolved_concurrency(
                                cfg.cli.concurrency.get(&k).copied().unwrap_or(1),
                                k.rotating(),
                            ) as usize,
                        )),
                    )
                })
                .collect(),
        ),
        tuning,
        http: openrouter::http_client()?,
        cfg,
        ledger,
        tx,
        cwd,
        catalog: Mutex::new(None),
        used: Mutex::new(Default::default()),
        skips: Mutex::new(Default::default()),
        code: Mutex::new(None),
        swaps: Mutex::new(Default::default()),
        proposed: Mutex::new(Vec::new()),
        citations: Mutex::new(Vec::new()),
        warm: Mutex::new(Default::default()),
        unusable: Mutex::new(None),
        overflowed: Mutex::new(std::collections::HashMap::new()),
    }))
}

impl Shared {
    #[allow(clippy::too_many_arguments)]
    async fn reprice_seat(
        &self,
        kind: Kind,
        idea: &str,
        started: bool,
        pending: &mut Option<PendingMembers>,
        retry: &mut Option<PendingRetry>,
        fit: &mut Option<Kind>,
        queued: &mut std::collections::VecDeque<(Cmd, tokio_util::sync::CancellationToken)>,
    ) {
        match kind {
            Kind::Members => self.announce_members(idea, pending, fit).await,
            Kind::Retry(index) => match self.quote_retry(index, idea, started).await {
                Ok((quote, prepared)) => {
                    *retry = Some(prepared);
                    let _ = self.tx.send(Ev::Quote {
                        kind,
                        requires_price_approval: self.seat_price_approval(kind),
                        quote,
                        skipped: vec![],
                    });
                }
                Err(e) => self.quote_failed(kind, e, fit),
            },
            Kind::Combine => {
                let again = if self.ask_combine.load(std::sync::atomic::Ordering::Relaxed) {
                    Cmd::PrepareCombineAsking
                } else {
                    Cmd::PrepareCombine
                };
                queued.push_back((again, self.run_cancel.lock().unwrap().clone()))
            }
            Kind::Blow => {
                queued.push_back((Cmd::PrepareBlow, self.run_cancel.lock().unwrap().clone()))
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    async fn handle_seat_command(
        &self,
        cmd: SeatCommand,
        idea: &str,
        started: bool,
        pending: &mut Option<PendingMembers>,
        retry: &mut Option<PendingRetry>,
        fit: &mut Option<Kind>,
        cmd_rx: &mut UnboundedReceiver<(Cmd, tokio_util::sync::CancellationToken)>,
        queued: &mut std::collections::VecDeque<(Cmd, tokio_util::sync::CancellationToken)>,
    ) {
        let shared = self;
        let seat_skip_command = matches!(&cmd, SeatCommand::Skip { .. });
        match cmd {
            SeatCommand::UseOpenRouter { kind, seat } | SeatCommand::Skip { kind, seat } => {
                let skip = seat_skip_command;
                if skip {
                    if kind != Kind::Members
                        || started
                        || !shared
                            .cfg
                            .members
                            .iter()
                            .any(|m| cli_seats::member_seat(&m.nick) == seat)
                    {
                        let _ = shared.tx.send(Ev::Failed {kind,message:"Leave this seat out is available only for members before writers start. Next: use OpenRouter, check again, or Back.".into()});
                        return;
                    }
                    shared.seat_skip.lock().unwrap().insert(seat);
                } else {
                    shared.seat_off.lock().unwrap().insert(seat);
                }
                *pending = None;
                *retry = None;
                shared
                    .reprice_seat(kind, idea, started, pending, retry, fit, queued)
                    .await
            }
            SeatCommand::PayStage { kind, seat } => {
                shared.stage_paid.lock().unwrap().insert(seat, kind);
                *pending = None;
                *retry = None;
                shared
                    .reprice_seat(kind, idea, started, pending, retry, fit, queued)
                    .await
            }
            SeatCommand::FewerWriters => {
                if !started {
                    {
                        let active: Vec<_> = shared
                            .cfg
                            .members
                            .iter()
                            .filter(|m| !shared.writer_skipped(m))
                            .map(|m| cli_seats::member_seat(&m.nick))
                            .collect();
                        if active.len() > 2 {
                            shared
                                .seat_skip
                                .lock()
                                .unwrap()
                                .insert(active.last().unwrap().clone());
                        }
                    }
                    *pending = None;
                    shared.announce_members(idea, pending, fit).await;
                }
            }
            SeatCommand::Recheck { kind } => {
                shared.cli_health.lock().unwrap().clear();
                if shared.seats.read().unwrap().settings.off {
                    let _ = shared.tx.send(Ev::Failed {
                        kind,
                        message: "CLI seats are off. Next: Back.".into(),
                    });
                    return;
                }
                shared
                    .reprice_seat(kind, idea, started, pending, retry, fit, queued)
                    .await
            }
            SeatCommand::Reload => match shared.reload_seats() {
                Ok(()) => {
                    shared.send_plan_rooms();
                    shared.announce_members(idea, pending, fit).await
                }
                Err(message) => {
                    let _ = shared.tx.send(Ev::Failed {
                        kind: Kind::Members,
                        message,
                    });
                }
            },
            SeatCommand::Pin { kind, cli, path } => {
                let settings = shared.seats.read().unwrap().settings.clone();
                let result = cli_seats::detect::confirm(
                    cli,
                    &path,
                    &shared.cwd,
                    &settings,
                    &shared.seat_env(),
                )
                .await;
                let result = match result {
                    Ok(pin) => shared.persist_pin(cli, &pin),
                    Err(e) => Err(e.to_string()),
                };
                match result {
                    Ok(()) => {
                        shared
                            .reprice_seat(kind, idea, started, pending, retry, fit, queued)
                            .await
                    }
                    Err(message) => {
                        let _ = shared.tx.send(Ev::Failed { kind, message });
                    }
                }
            }
            SeatCommand::Prove { kind, cli, seat } => {
                let settings = shared.seats.read().unwrap().settings.clone();
                let cancel = tokio_util::sync::CancellationToken::new();
                let env = shared.seat_env();
                let work = async {
                    let pin = settings.pins.get(&cli).ok_or_else(|| {
                        cli_seats::workspace::Error::new(
                            cli_seats::health::CliOutcome::Unconfirmed,
                            "Confirm the CLI path first",
                        )
                    })?;
                    cli_seats::prove::complete(cli, pin, &env, &settings, &cancel).await
                };
                tokio::pin!(work);
                let proof = loop {
                    tokio::select! {
                        biased;
                        command = cmd_rx.recv() => match command {
                            Some((Cmd::Cancel, _)) | None => {
                                cancel.cancel();
                                let _ = work.await;
                                break Err(cli_seats::workspace::Error::new(cli_seats::health::CliOutcome::Cancelled, "Proof cancelled; nothing saved"));
                            }
                            Some(other) => queued.push_back(other),
                        },
                        result = &mut work => break result,
                    }
                };
                let result = proof.and_then(|proof| {
                    shared
                        .persist_seat_lines(&[(
                            format!("SQUAD_CLI_{}_PROVEN", cli.env_name()),
                            proof.binding(),
                        )])
                        .map_err(|e| {
                            cli_seats::workspace::Error::new(
                                cli_seats::health::CliOutcome::LocalFailure,
                                e,
                            )
                        })
                });
                match result {
                    Ok(()) => {
                        shared
                            .reprice_seat(kind, idea, started, pending, retry, fit, queued)
                            .await
                    }
                    Err(detail) => {
                        let model = shared
                            .cfg
                            .members
                            .iter()
                            .find(|m| cli_seats::member_seat(&m.nick) == seat)
                            .map(|m| m.model.as_str())
                            .unwrap_or_default();
                        let mut p =
                            shared.seat_problem(&seat, model, cli, detail.outcome, detail.message);
                        p.proof = true;
                        let _ = shared.tx.send(Ev::SeatIssue {
                            kind,
                            problems: vec![p],
                        });
                    }
                }
            }
        }
    }

    /// Reset code context only for an admitted, currently enabled debate route.
    /// An in-run OpenRouter choice continues to apply to every later stage.
    fn prepare_debate(&self, command: &crate::debate::runner::DebateCmd) {
        use crate::debate::{runner::DebateCmd, seats};
        let routed = match command {
            DebateCmd::Prepare(_, _) => seats::enabled(self, false),
            DebateCmd::PrepareSummary(_, _) => seats::enabled(self, true),
            _ => false,
        };
        if matches!(command, DebateCmd::Stop | DebateCmd::Decline)
            && (seats::enabled(self, false) || seats::enabled(self, true))
        {
            self.debate_prepare_cancel.lock().unwrap().cancel();
        }
        if routed {
            let off = self.seat_off.lock().unwrap().clone();
            let skip = self.seat_skip.lock().unwrap().clone();
            let overflow = self.cli_overflowed.lock().unwrap().clone();
            self.forget_code();
            *self.seat_off.lock().unwrap() = off;
            *self.seat_skip.lock().unwrap() = skip;
            *self.cli_overflowed.lock().unwrap() = overflow;
            self.debate_prepare_cancel.lock().unwrap().cancel();
            *self.debate_prepare_cancel.lock().unwrap() =
                tokio_util::sync::CancellationToken::new();
        }
    }

    /// Forget the code pack of an earlier run (a new idea, or a reopened plan).
    fn forget_code(&self) {
        *self.run_folder.lock().unwrap() = None;
        self.seat_baseline.lock().unwrap().clear();
        self.seat_skip.lock().unwrap().clear();
        self.seat_off.lock().unwrap().clear();
        self.stage_paid.lock().unwrap().clear();
        self.cli_overflowed.lock().unwrap().clear();
        if let Ok(mut c) = self.code.lock() {
            *c = None;
        }
        if let Ok(mut c) = self.citations.lock() {
            c.clear();
        }
        if let Ok(mut s) = self.swaps.lock() {
            s.clear();
        }
        if let Ok(mut p) = self.proposed.lock() {
            p.clear();
        }
        if let Ok(mut u) = self.unusable.lock() {
            *u = None;
        }
        if let Ok(mut o) = self.overflowed.lock() {
            o.clear();
        }
    }
    fn unusable_reason(&self) -> Option<String> {
        self.unusable.lock().ok().and_then(|u| u.clone())
    }

    /// Read the repository into a pack and make it this run's code context. Returns the one
    /// line that stands for the request in the prompts.
    async fn begin_code(&self, job: CodeJob) -> Result<String, String> {
        if job.mode == Mode::Feature && job.feature.trim().is_empty() {
            return Err("Describe the feature first. Nothing was sent.".into());
        }
        if job.mode == Mode::Design {
            return self.begin_design(job).await;
        }
        let (repo, opts) = (job.repo.clone(), job.opts.clone());
        let pack = tokio::task::spawn_blocking(move || codepack::build(&repo, &opts))
            .await
            .map_err(|_| "Squad could not read the repository.".to_owned())??;
        let idea = match job.mode {
            Mode::Feature => job.feature.trim().to_owned(),
            _ => format!("Code review of the repository `{}`", pack.name),
        };
        self.install(job, pack, idea.clone(), None);
        Ok(idea)
    }

    /// Design Review: take the screenshots of the page in `job.feature` and, when `job.repo`
    /// is set, read that repository too. The evidence index (plus the code) becomes the pack.
    async fn begin_design(&self, job: CodeJob) -> Result<String, String> {
        let url = design::validate_url(&job.feature)?;
        let (shoot, chrome) = (url.clone(), self.cfg.chrome.clone());
        let evidence =
            tokio::task::spawn_blocking(move || design::evidence_for(&shoot, chrome.as_deref()))
                .await
                .map_err(|_| "Squad could not take the screenshots.".to_owned())??;
        let code = if job.repo.as_os_str().is_empty() {
            None
        } else {
            let (repo, opts) = (job.repo.clone(), job.opts.clone());
            Some(
                tokio::task::spawn_blocking(move || codepack::build(&repo, &opts))
                    .await
                    .map_err(|_| "Squad could not read the repository.".to_owned())??,
            )
        };
        let root = if code.is_some() {
            job.repo.clone()
        } else {
            PathBuf::from(&url)
        };
        let pack = Pack::from_saved(
            &design::site_name(&url),
            &root,
            design::pack_text(&evidence, code.as_ref()),
        );
        let idea = format!("Design review of {url}");
        self.install(job, pack, idea.clone(), Some(evidence));
        Ok(idea)
    }

    fn install(&self, job: CodeJob, pack: Pack, idea: String, evidence: Option<Evidence>) {
        let info = PackInfo {
            mode: job.mode,
            name: pack.name.clone(),
            repo: pack.root.clone(),
            files: pack.files.len(),
            skipped: pack.skipped.len(),
            lines: pack.lines(),
            tokens: pack.tokens,
            est_tokens: pack.est_tokens,
            size: pack.text_size(),
            only_file: pack.only_file().map(str::to_owned),
            bytes: pack.bytes,
            hash: pack.hash.clone(),
        };
        let images = Arc::new(
            evidence
                .as_ref()
                .map(Evidence::data_urls)
                .unwrap_or_default(),
        );
        let image_tokens = evidence.as_ref().map_or(0, Evidence::tokens);
        let ctx = CodeCtx {
            tokens: pack.tokens + image_tokens,
            est_tokens: pack.est_tokens + image_tokens,
            chars: pack.chars(),
            text: Arc::clone(&pack.text),
            pack: Arc::new(pack),
            job,
            idea,
            evidence: evidence.map(Arc::new),
            images,
        };
        if let Ok(mut c) = self.code.lock() {
            *c = Some(Arc::new(ctx));
        }
        let _ = self.tx.send(Ev::Pack(info));
    }

    /// Read the pack again with a changed option (the fit check's "leave out tests" and "limit paths").
    async fn rebuild_pack(
        &self,
        change: impl FnOnce(&mut PackOptions) + Send + 'static,
    ) -> Result<(), String> {
        let ctx = self.ctx().ok_or("There is no code pack to read again.")?;
        if ctx.job.mode == Mode::Design {
            return Err(
                "A design review's screenshots cannot be trimmed; pick another model or cancel."
                    .into(),
            );
        }
        let mut job = ctx.job.clone();
        change(&mut job.opts);
        let (repo, opts) = (job.repo.clone(), job.opts.clone());
        let pack = tokio::task::spawn_blocking(move || codepack::build(&repo, &opts))
            .await
            .map_err(|_| "Squad could not read the repository.".to_owned())??;
        self.install(job, pack, ctx.idea.clone(), None);
        Ok(())
    }

    /// Reopen a saved code run: its `code-pack.md`, checked against the hash `run.json` kept.
    fn restore_code(&self, folder: &std::path::Path) {
        self.forget_code();
        let Some(info) = crate::files::read_code_info(folder) else {
            return;
        };
        let mode = Mode::from_key(&info.mode);
        if !mode.is_code() {
            return;
        }
        let text = std::fs::read_to_string(folder.join("code-pack.md")).ok();
        let Some(text) = text.filter(|t| codepack::sha_hex(t) == info.pack_sha256) else {
            if let Ok(mut u) = self.unusable.lock() {
                *u = Some("This run's saved code pack (code-pack.md) is missing or was changed, so the models would not be reading the same code. Nothing was sent.".into());
            }
            return;
        };
        let repo = PathBuf::from(&info.repo);
        let pack = Pack::from_saved(&info.name, &repo, text);
        let idea = std::fs::read_to_string(folder.join("idea.txt"))
            .map(|t| t.trim().to_owned())
            .unwrap_or_default();
        let job = CodeJob {
            mode,
            repo,
            opts: PackOptions::default(),
            feature: if mode == Mode::Feature {
                idea.clone()
            } else {
                String::new()
            },
            context: None,
        };
        let evidence = if mode == Mode::Design {
            let Some(found) = Evidence::load(folder) else {
                if let Ok(mut u) = self.unusable.lock() {
                    *u = Some("This run's screenshots (design-evidence/) are missing, so the models would not be looking at the same page. Nothing was sent.".into());
                }
                return;
            };
            Some(found)
        } else {
            None
        };
        self.install(job, pack, idea, evidence);
    }

    /// The finished writer PRDs, labelled `nick (model)`.
    fn finished(&self, plans: &[Option<String>]) -> Vec<(String, String)> {
        plans
            .iter()
            .zip(&self.cfg.members)
            .enumerate()
            .filter_map(|(index, (plan, m))| {
                // The model that actually wrote the PRD, which differs after a fallback.
                let model = self
                    .used
                    .lock()
                    .ok()
                    .and_then(|u| u.get(&index).cloned())
                    .unwrap_or_else(|| m.model.clone());
                plan.clone()
                    .map(|text| (format!("{} ({model})", m.nick), text))
            })
            .collect()
    }

    /// Say what went wrong with a quote: a message, or the fit check's choices.
    fn quote_failed(&self, kind: Kind, error: QuoteErr, fit: &mut Option<Kind>) {
        if self.run_cancel.lock().unwrap().is_cancelled() {
            let _ = self.tx.send(Ev::PricingCancelled(kind));
            return;
        }
        match error {
            QuoteErr::Seat(problems) => {
                if problems
                    .iter()
                    .any(|p| p.outcome == cli_seats::health::CliOutcome::TooBig)
                {
                    *fit = Some(kind);
                }
                let _ = self.tx.send(Ev::SeatIssue { kind, problems });
            }
            QuoteErr::Msg(message) => {
                let _ = self.tx.send(Ev::Failed { kind, message });
            }
            QuoteErr::Fit(report) => {
                *fit = Some(kind);
                let _ = self.tx.send(Ev::Fit(*report));
            }
        }
    }
    async fn announce_members(
        &self,
        idea: &str,
        pending: &mut Option<PendingMembers>,
        fit: &mut Option<Kind>,
    ) {
        let _ = self.tx.send(Ev::Pricing(Kind::Members));
        match self.quote_members(idea).await {
            Ok((quote, skipped, prepared)) => {
                *pending = Some(prepared);
                let _ = self.tx.send(Ev::Quote {
                    kind: Kind::Members,
                    requires_price_approval: self.seat_price_approval(Kind::Members),
                    quote,
                    skipped,
                });
            }
            Err(error) => self.quote_failed(Kind::Members, error, fit),
        }
    }
    async fn announce_combine(
        &self,
        idea: &str,
        finished: Vec<(String, String)>,
        combine: &mut Option<PendingCombine>,
        fit: &mut Option<Kind>,
    ) {
        let _ = self.tx.send(Ev::Pricing(Kind::Combine));
        let asking = self.mode() == Mode::Plan
            && self.ask_combine.load(std::sync::atomic::Ordering::Relaxed);
        match self.quote_combine_with(idea, finished, false, asking).await {
            Ok((quote, prepared)) => {
                *combine = Some(prepared);
                let _ = self.tx.send(Ev::Quote {
                    kind: Kind::Combine,
                    requires_price_approval: self.seat_price_approval(Kind::Combine),
                    quote,
                    skipped: vec![],
                });
            }
            Err(error) => self.quote_failed(Kind::Combine, error, fit),
        }
    }
    async fn announce_blow(
        &self,
        idea: &str,
        ultimate: &str,
        blow: &mut Option<PendingBlow>,
        fit: &mut Option<Kind>,
    ) {
        let _ = self.tx.send(Ev::Pricing(Kind::Blow));
        match self.quote_blow(idea, ultimate, false).await {
            Ok((quote, skipped, prepared)) => {
                *blow = Some(prepared);
                let _ = self.tx.send(Ev::Quote {
                    kind: Kind::Blow,
                    requires_price_approval: self.seat_price_approval(Kind::Blow),
                    quote,
                    skipped,
                });
            }
            Err(error) => self.quote_failed(Kind::Blow, error, fit),
        }
    }

    /// True when `model` refused a pack at least as big as the current one. A smaller pack
    /// (after trimming) gets a fresh chance.
    pub(crate) fn overflowed(&self, model: &str) -> bool {
        let now = self.pack_window(model);
        self.overflowed
            .lock()
            .is_ok_and(|o| o.get(model).is_some_and(|at| now >= *at))
    }

    pub(crate) fn ctx(&self) -> Option<Arc<CodeCtx>> {
        self.code.lock().ok().and_then(|c| c.clone())
    }
    /// In code modes, write each bare `file.ext:line` citation with its full path when the pack has
    /// exactly one such file. Counts go to the run notes under `who`.
    pub(crate) fn qualify(&self, who: &str, text: String) -> String {
        let Some(ctx) = self.ctx() else {
            return text;
        };
        let q = ctx.pack.qualify_citations(&text);
        if let Ok(mut notes) = self.citations.lock() {
            record_citation(&mut notes, who, q.rewritten, &q.ambiguous);
        }
        q.text
    }
    fn citation_notes(&self) -> String {
        let notes = self
            .citations
            .lock()
            .map(|n| n.join("\n"))
            .unwrap_or_default();
        if notes.is_empty() {
            String::new()
        } else {
            format!("## Citation fixer\n\n{notes}\n")
        }
    }
    pub(crate) fn mode(&self) -> Mode {
        self.ctx().map_or(Mode::Plan, |c| c.job.mode)
    }
    /// The model to call in place of `model`: itself, unless the fit check swapped it.
    pub(crate) fn swapped(&self, model: &str) -> String {
        self.swaps
            .lock()
            .ok()
            .and_then(|s| s.get(model).cloned())
            .unwrap_or_else(|| model.to_owned())
    }
    fn leader_model(&self) -> String {
        self.swapped(&self.cfg.leader)
    }
    fn system_for(&self) -> String {
        prompts::system_message_for(self.mode())
    }
    fn reviewer_system_for(&self) -> String {
        prompts::reviewer_system_for(self.mode())
    }
    fn member_user(&self, idea: &str) -> String {
        let ctx = self.ctx();
        prompts::member_user_message_for(
            self.mode(),
            idea,
            ctx.as_ref().and_then(|c| c.job.context.as_deref()),
        )
    }
    fn leader_user(&self, idea: &str, plans: &[&str]) -> String {
        let ctx = self.ctx();
        prompts::leader_user_message_for(
            self.mode(),
            idea,
            plans,
            ctx.as_ref().and_then(|c| c.job.context.as_deref()),
        )
    }

    /// A call plan for `rest_chars` of prompt that also carries the code pack, when this run
    /// has one: the pack is priced in, bounded at its cache-write rate, and sent as the
    /// cached first block.
    pub(crate) fn plan_with(
        &self,
        info: &ModelInfo,
        rest_chars: usize,
        cap: u64,
        effort: &'static str,
    ) -> Result<CallPlan, String> {
        let ctx = self.ctx();
        let pack_tokens = ctx.as_ref().map_or(0, |c| c.tokens);
        let pack_est = ctx.as_ref().map_or(0, |c| c.est_tokens);
        let pack_chars = ctx.as_ref().map_or(0, |c| c.chars);
        let mut plan = money::plan_call_for_pack(
            info,
            rest_chars,
            pack_tokens,
            pack_est,
            pack_chars,
            cap,
            effort,
        )?;
        if let Some(ctx) = &ctx
            && !ctx.images.is_empty()
        {
            // Screenshots ride with every call: the catalogue's per-image price goes into the
            // worst case (their tokens are already in the pack's bound).
            plan.max_micros += money::image_micros(info, ctx.images.len());
            plan.images = Some(ctx.images.clone());
        }
        plan.prefix = ctx.map(|c| c.text.clone());
        Ok(plan)
    }
    fn plan_member(&self, info: &ModelInfo, rest_chars: usize) -> Result<CallPlan, String> {
        self.plan_with(
            info,
            rest_chars,
            openrouter::MAX_OUTPUT_TOKENS,
            money::MEMBER_EFFORT,
        )
    }
    fn plan_leader(&self, info: &ModelInfo, rest_chars: usize) -> Result<CallPlan, String> {
        self.plan_with(
            info,
            rest_chars,
            openrouter::MAX_OUTPUT_TOKENS,
            money::LEADER_EFFORT,
        )
    }

    /// Tokens a code-mode call needs: the pack, the prompt and room to answer.
    fn needed_tokens(&self, model: &str, rest_chars: usize, out: u64) -> u64 {
        money::input_tokens(rest_chars) + self.pack_window(model) + out
    }
    /// The pack's tokens in `model`'s window, by that model's tokenizer family.
    fn pack_window(&self, model: &str) -> u64 {
        self.ctx().map_or(0, |c| {
            money::pack_window_tokens(model, c.tokens, c.est_tokens, c.chars)
        })
    }
    /// The most prompt characters a call to `info` may carry: what is left of its window after
    /// the pack, the reserve for an answer and the safety margin. None when nothing is left.
    fn bound_rest(&self, info: &ModelInfo, rest_chars: usize, stage_min: u64) -> Option<usize> {
        let pack = self.pack_window(&info.id);
        let room = info.context_length.checked_sub(
            1024.max(info.context_length / 20) + pack + allowance(info, stage_min) + 64,
        )?;
        (room > 0).then(|| rest_chars.min(room as usize * 3))
    }
    /// The highest price of a call whose real prompt is only known to be at most `rest_chars`:
    /// a shorter prompt leaves more room for the answer, which can cost more than the input it
    /// replaces, and a long-prompt price tier raises the rates on the way. The returned plan is
    /// for pricing, never for sending.
    fn dearest_plan(
        &self,
        info: &ModelInfo,
        rest_chars: usize,
        cap: u64,
        effort: &'static str,
    ) -> Result<CallPlan, String> {
        let window = self.pack_window(&info.id);
        let billed = if money::is_anthropic(&info.id) {
            window
        } else {
            self.ctx().map_or(0, |c| c.tokens)
        };
        self.dearest_of(info, rest_chars, cap, (window, billed), |turn| {
            self.plan_with(info, turn, cap, effort)
        })
    }
    /// The rule behind [`Self::dearest_plan`]: `price` at `rest_chars` and at every shorter length
    /// where the cost can turn, keeping the dearest. `window` and `billed` are the pack's tokens.
    fn dearest_of(
        &self,
        info: &ModelInfo,
        rest_chars: usize,
        cap: u64,
        (window, billed): (u64, u64),
        price: impl Fn(usize) -> Result<CallPlan, String>,
    ) -> Result<CallPlan, String> {
        let mut worst = price(rest_chars)?;
        let answer = cap.min(info.max_completion.unwrap_or(openrouter::MAX_OUTPUT_TOKENS));
        // The inverse of `money::input_tokens`: the shortest prompt of that many tokens.
        let chars = |tokens: u64| tokens.saturating_sub(64) as usize * 3;
        // The longest prompt that still leaves the whole answer room.
        let room = info
            .context_length
            .saturating_sub(window + 1024.max(info.context_length / 20) + answer);
        let mut turns = vec![chars(room) + 2];
        for tier in &info.overrides {
            let at = tier.min_prompt_tokens.saturating_sub(billed);
            turns.push(chars(at));
            turns.push(chars(at.saturating_sub(1)) + 2);
        }
        for turn in turns {
            if turn < rest_chars {
                let plan = price(turn)?;
                if plan.max_micros > worst.max_micros {
                    worst = plan;
                }
            }
        }
        Ok(worst)
    }
    /// True when `info`'s context window holds the pack, the prompt and an answer.
    pub(crate) fn fits(&self, info: &ModelInfo, rest_chars: usize, stage_min: u64) -> bool {
        self.ctx().is_none()
            || (!self.overflowed(&info.id)
                && self.sees_images(info)
                && info.context_length
                    >= self.needed_tokens(&info.id, rest_chars, allowance(info, stage_min))
                        + 1024.max(info.context_length / 20))
    }
    /// True when this run sends no screenshots, or `info` takes images.
    fn sees_images(&self, info: &ModelInfo) -> bool {
        info.vision || self.ctx().is_none_or(|c| c.images.is_empty())
    }
    /// What the fit screen shows for `info`: its window, or 0 when it cannot take the screenshots.
    fn fit_context(&self, info: &ModelInfo) -> u64 {
        if self.sees_images(info) {
            info.context_length
        } else {
            0
        }
    }
    /// A model that fits in place of a too-small one: a listed fallback first, else the
    /// cheapest paid model whose window holds the pack.
    fn pick_fit(
        &self,
        catalog: &Catalog,
        rest_chars: usize,
        stage_min: u64,
        avoid: &[String],
    ) -> Option<String> {
        // A replacement must be able to write the whole stage; only the model already in place
        // gets the lower allowance (see `fits`).
        let usable = |info: &ModelInfo| {
            !avoid.contains(&info.id)
                && info.max_completion.is_none_or(|m| m >= stage_min)
                && self.fits(info, rest_chars, stage_min)
        };
        self.cfg
            .fallback_models
            .iter()
            .find(|m| catalog.priced(m).is_ok_and(usable))
            .cloned()
            .or_else(|| {
                catalog
                    .0
                    .values()
                    .filter(|i| !i.is_free() && usable(i))
                    .min_by(|a, b| {
                        let rank = |i: &ModelInfo| {
                            let r = i.rates_for(self.needed_tokens(
                                &i.id,
                                rest_chars,
                                allowance(i, stage_min),
                            ));
                            r.prompt + r.output_rate()
                        };
                        rank(a).total_cmp(&rank(b))
                    })
                    .map(|i| i.id.clone())
            })
    }
    /// The fit report for `rows`, with the swap each would get. Remembers the swaps.
    fn fit_report(
        &self,
        kind: Kind,
        catalog: &Catalog,
        rows: Vec<FitRow>,
        rest_chars: usize,
    ) -> FitReport {
        let stage_min = if kind == Kind::Members {
            MEMBER_FIT_OUTPUT_TOKENS
        } else {
            FIT_OUTPUT_TOKENS
        };
        let mut swap_to: Vec<(String, String)> = Vec::new();
        let mut avoid: Vec<String> = Vec::new();
        let mut complete = true;
        for row in &rows {
            if swap_to.iter().any(|(from, _)| *from == row.model) {
                continue;
            }
            match self.pick_fit(catalog, rest_chars, stage_min, &avoid) {
                Some(to) => {
                    avoid.push(to.clone());
                    swap_to.push((row.model.clone(), to));
                }
                None => complete = false,
            }
        }
        if !complete {
            swap_to.clear();
        }
        if let Ok(mut p) = self.proposed.lock() {
            *p = swap_to.clone();
        }
        let ctx = self.ctx();
        let needed = rows
            .iter()
            .map(|r| {
                let out = catalog
                    .priced(&r.model)
                    .map_or(stage_min, |i| allowance(i, stage_min));
                self.needed_tokens(&r.model, rest_chars, out)
            })
            .max()
            .unwrap_or_default();
        let pack_tokens = rows
            .iter()
            .map(|r| self.pack_window(&r.model))
            .max()
            .filter(|_| ctx.is_some())
            .unwrap_or_else(|| ctx.as_ref().map_or(0, |c| c.pack.est_tokens));
        FitReport {
            kind,
            too_small: rows,
            needed,
            pack_tokens,
            swap_to,
            can_trim: kind == Kind::Members && self.mode() != Mode::Design,
            has_tests: ctx.as_ref().is_some_and(|c| {
                c.job.opts.include_tests && c.pack.count(codepack::Class::Test) > 0
            }),
            tests_cut: ctx.as_ref().map_or(0, |c| c.pack.tests_cut_by_size()),
        }
    }
    /// Put the proposed swaps into effect.
    fn apply_swaps(&self) -> bool {
        let proposed = self.proposed.lock().map(|p| p.clone()).unwrap_or_default();
        if proposed.is_empty() {
            return false;
        }
        if let Ok(mut swaps) = self.swaps.lock() {
            swaps.extend(proposed);
        }
        true
    }

    /// Lines for the price screen about the pack and what caching changes. `calls` are the
    /// models that each read the pack once in the priced step, with the worst case of that call.
    fn cache_notes(
        &self,
        calls: &[(&ModelInfo, Micros, u64)],
        base: Micros,
        rest_chars: usize,
    ) -> Vec<String> {
        let ctx = self.ctx();
        let mut notes = Vec::new();
        if let Some(ctx) = &ctx {
            notes.push(format!(
            "{}: {} files, {} lines, about {} tokens at most ({}); read by {} call{} in this step, sent first so it can be cached.",
            if ctx.job.mode == Mode::Design {
                "Evidence pack"
            } else {
                "Code pack"
            },
            ctx.pack.files.len(),
            ctx.pack.lines(),
            codepack::fmt_tokens(ctx.pack.tokens),
            if matches!(ctx.job.mode, Mode::Review | Mode::Feature) {
                "the repo screen shows the likely size, which is smaller; the price uses this upper bound"
            } else {
                "the likely size is smaller; the price uses this upper bound"
            },
            calls.len(),
            if calls.len() == 1 { "" } else { "s" },
        ));
            if !ctx.images.is_empty() {
                notes.push(format!(
                "Screenshots: {} images go with every call. The worst case adds each model's listed price per image, and counts up to {} prompt tokens per image.",
                ctx.images.len(),
                money::IMAGE_TOKENS_WORST
            ));
            }
        }
        let warm = self.warm.lock().map(|w| w.clone()).unwrap_or_default();
        let mut seen: Vec<&str> = Vec::new();
        let mut typical = 0.0_f64;
        for (info, worst, out) in calls {
            let hot = seen.contains(&info.id.as_str())
                || warm
                    .get(&info.id)
                    .is_some_and(|t| t.elapsed() < info.cache_lifetime());
            seen.push(&info.id);
            let one = money::usd_up(money::typical_call_usd(
                info,
                money::input_tokens(rest_chars),
                ctx.as_ref().map_or(0, |c| c.pack.tokens),
                hot,
                *out,
            ));
            // Display only: a call never typically costs more than its own worst case.
            typical += one.min(*worst) as f64;
        }
        let typical = (typical as u64).min(base);
        notes.push(format!(
            "Typical cost: about {} (most runs land near this; the worst case above is the most it can cost).",
            money::fmt_usd(typical)
        ));
        notes
    }
    fn send_notes(&self, notes: Vec<String>) {
        if !self.estimating.load(std::sync::atomic::Ordering::Relaxed) && !notes.is_empty() {
            let _ = self.tx.send(Ev::QuoteNote(notes));
        }
    }

    pub(crate) async fn catalog(&self) -> Result<Catalog, String> {
        if let Some(catalog) = self.catalog.lock().map_err(|_| "internal error")?.clone() {
            return Ok(catalog);
        }
        let catalog = openrouter::fetch_catalog(&self.http, &self.cfg).await?;
        *self.catalog.lock().map_err(|_| "internal error")? = Some(catalog.clone());
        Ok(catalog)
    }

    pub(crate) fn cap(&self) -> Micros {
        money::usd_up(self.cfg.daily_max_usd)
    }

    async fn quote_members(
        &self,
        idea: &str,
    ) -> Result<(Quote, Vec<(String, String)>, PendingMembers), QuoteErr> {
        let system = self.system_for();
        let user = self.member_user(idea);
        // Size needs no seat, so a too-big request is refused without waiting for one.
        let mut too_big = self.oversized_writers(&system, &user).await;
        if !too_big.is_empty() {
            let fits = self.leaving_tests_out_fits(&system, &user, &too_big);
            let _ = self.tx.send(Ev::LeaveTestsOut(fits));
            self.send_run_rooms(&system, &user);
            if self.seats.read().unwrap().settings.refused_sizes.is_some() {
                let others = self.other_seat_problems(&system, &user, &too_big).await;
                too_big.extend(others);
            }
            return Err(QuoteErr::Seat(too_big));
        }
        // Validate every routed seat before catalogue/window errors can hide one.
        let mut seat_plans = std::collections::HashMap::new();
        let mut problems = Vec::new();
        for (index, member) in self.cfg.members.iter().enumerate() {
            let seat = cli_seats::member_seat(&member.nick);
            if self.seat_kind(&seat).is_none() || self.writer_skipped(member) {
                continue;
            }
            match self
                .plan_seat(&seat, &self.swapped(&member.model), None, &system, &user)
                .await
            {
                Ok(plan) => {
                    seat_plans.insert(index, plan);
                }
                Err(QuoteErr::Seat(mut issues)) => problems.append(&mut issues),
                Err(other) => return Err(other),
            }
        }
        if !problems.is_empty() {
            return Err(QuoteErr::Seat(problems));
        }
        let catalog = self.catalog().await?;
        let chars = system.chars().count() + user.chars().count();
        if let Some(kind) = self.leader_seat_kind() {
            let count = self
                .cfg
                .members
                .iter()
                .filter(|m| !self.writer_skipped(m))
                .count();
            let sample = "x".repeat(cli_seats::plan::expected_writer_chars(self.mode()));
            let plans = vec![sample.as_str(); count];
            let user = self.leader_user(idea, &plans);
            let size = self.seat_size(kind, &system, &user, COMBINE_MAX_OUTPUT_TOKENS);
            let estimate = size.est_tokens;
            if !cli_seats::plan::combine_fits(
                kind,
                size.est_tokens - cli_seats::plan::answer_reserve(kind, COMBINE_MAX_OUTPUT_TOKENS),
                size.bytes,
                size.limit_tokens,
                size.cap_bytes,
            ) {
                let price = catalog
                    .priced(&self.leader_model())
                    .ok()
                    .and_then(|info| {
                        self.plan_with(
                            info,
                            system.chars().count() + user.chars().count(),
                            COMBINE_MAX_OUTPUT_TOKENS,
                            money::LEADER_EFFORT,
                        )
                        .ok()
                    })
                    .map(|p| money::fmt_usd(p.max_micros))
                    .unwrap_or_else(|| {
                        "unavailable until a priced Squad Leader model is selected".into()
                    });
                let options = SeatProblem::capacity_options(count);
                let menu = options
                    .iter()
                    .enumerate()
                    .map(|(i, o)| format!("{}. {o}", i + 1))
                    .collect::<Vec<_>>()
                    .join("; ");
                let mut problem = self.seat_problem("leader", &self.leader_model(), kind, cli_seats::health::CliOutcome::TooBig,
                    format!("Before writers: the expected combine for {count} writers needs about {estimate} tokens including a Squad Leader answer; the CLI cap is {}. OpenRouter Squad Leader upper bound: {price}. Choose {menu}. The actual combine is checked again after writing.", size.limit_tokens));
                problem.leader_capacity_writers = Some(count);
                return Err(QuoteErr::Seat(vec![problem]));
            }
        }
        let repair_plan = self.repair_plan(&catalog);
        let mut routed = std::collections::HashMap::new();
        let mut cli_lines = Vec::new();
        let mut baseline_typical = Some(0u64);
        let mut cli_typical = Some(0u64);
        let mut openrouter_typical = 0u64;
        let mut baseline_seen = Vec::new();
        let mut openrouter_seen = Vec::new();
        let warm = self.warm.lock().unwrap().clone();
        for (index, member) in self.cfg.members.iter().enumerate() {
            let seat = cli_seats::member_seat(&member.nick);
            if self.writer_skipped(member) {
                continue;
            }
            let is_cli = self.seat_kind(&seat).is_some();
            let model = self.swapped(&member.model);
            let info = catalog.priced(&model).ok();
            if let Some((info, plan)) =
                info.and_then(|i| self.plan_member(i, chars).ok().map(|p| (i, p)))
            {
                let hot = baseline_seen.contains(&model)
                    || warm
                        .get(&model)
                        .is_some_and(|t| t.elapsed() < info.cache_lifetime());
                baseline_seen.push(model.clone());
                let typical = money::usd_up(money::typical_call_usd(
                    info,
                    money::input_tokens(chars),
                    self.ctx().map_or(0, |c| c.tokens),
                    hot,
                    money::TYPICAL_WRITER_OUT,
                ))
                .min(plan.max_micros);
                baseline_typical = baseline_typical.map(|n| n.saturating_add(typical));
                if is_cli {
                    cli_typical = cli_typical.map(|n| n.saturating_add(typical));
                }
                if !is_cli {
                    let actual_hot = openrouter_seen.contains(&model)
                        || warm
                            .get(&model)
                            .is_some_and(|t| t.elapsed() < info.cache_lifetime());
                    openrouter_seen.push(model.clone());
                    let actual = money::usd_up(money::typical_call_usd(
                        info,
                        money::input_tokens(chars),
                        self.ctx().map_or(0, |c| c.tokens),
                        actual_hot,
                        money::TYPICAL_WRITER_OUT,
                    ))
                    .min(plan.max_micros);
                    openrouter_typical = openrouter_typical.saturating_add(actual);
                }
            } else if is_cli {
                baseline_typical = None;
                cli_typical = None;
            }
            if is_cli {
                let (plan, line) = seat_plans.remove(&index).expect("validated routed seat");
                if let Some(line) = line {
                    cli_lines.push(line);
                }
                routed.insert(index, plan);
            }
        }
        // Code modes: every writer reads the whole pack, so a model whose window is too small
        // is a choice for the user, never a silent skip.
        if self.ctx().is_some() {
            let rows: Vec<FitRow> = self
                .cfg
                .members
                .iter()
                .filter_map(|m| {
                    if self.seat_kind(&cli_seats::member_seat(&m.nick)).is_some()
                        || self.writer_skipped(m)
                    {
                        return None;
                    }
                    let model = self.swapped(&m.model);
                    let info = catalog.priced(&model).ok()?;
                    (!self.fits(info, chars, MEMBER_FIT_OUTPUT_TOKENS)).then(|| FitRow {
                        who: m.nick.clone(),
                        model,
                        context: self.fit_context(info),
                    })
                })
                .collect();
            if !rows.is_empty() {
                return Err(QuoteErr::Fit(Box::new(self.fit_report(
                    Kind::Members,
                    &catalog,
                    rows,
                    chars,
                ))));
            }
        }
        let mut runs = Vec::new();
        let mut skipped = Vec::new();
        let mut quote = Quote {
            title: format!(
                "{} written at the same time",
                count_phrase(self.cfg.members.len())
            ),
            ..Quote::default()
        };
        let mut readers: Vec<(&ModelInfo, Micros, u64)> = Vec::new();
        for (index, member) in self.cfg.members.iter().enumerate() {
            if self.writer_skipped(member) {
                skipped.push((member.nick.clone(), "Left out by you".into()));
                continue;
            }
            let mut member = member.clone();
            member.model = self.swapped(&member.model);
            let planned = routed.remove(&index).map(Ok).unwrap_or_else(|| {
                catalog
                    .priced(&member.model)
                    .and_then(|info| self.plan_member(info, chars))
            });
            if let (Ok(plan), Ok(info)) = (&planned, catalog.priced(&member.model)) {
                readers.push((info, plan.max_micros, money::TYPICAL_WRITER_OUT));
            }
            match planned {
                Ok(plan) => {
                    if plan.cli.is_none() {
                        quote.lines.push(QuoteLine {
                            label: member.nick.clone(),
                            model: member.model.clone(),
                            micros: plan.max_micros,
                        });
                    }
                    let repair = repair_plan.clone();
                    if let Some(plan) = &repair {
                        quote.contingent.push(QuoteLine {
                            label: format!("{} format repair", member.nick),
                            model: self.cfg.format_model.clone(),
                            micros: plan.max_micros,
                        });
                    }
                    runs.push(MemberRun {
                        index,
                        member: member.clone(),
                        plan,
                        repair,
                    });
                }
                Err(reason) => {
                    let _ = self.tx.send(Ev::Member(
                        index,
                        MemberEv::Failed {
                            reason: reason.clone(),
                            cost: Cost::default(),
                        },
                    ));
                    skipped.push((member.nick.clone(), reason));
                }
            }
        }
        if runs.is_empty() {
            return Err(format!(
                "None of the members can be priced, so nothing was sent. {}",
                skipped.first().map(|(_, r)| r.as_str()).unwrap_or_default()
            )
            .into());
        }
        if !skipped.is_empty() {
            let why = if skipped
                .iter()
                .all(|(_, r)| r.contains("not in OpenRouter's model list"))
            {
                "not in OpenRouter's model list"
            } else {
                "see below"
            };
            let who: Vec<&str> = skipped.iter().map(|(n, _)| n.as_str()).collect();
            quote.title = format!(
                "{} written at the same time · {} skipped: {why}",
                count_phrase(runs.len()),
                who.join(", ")
            );
        }
        quote.extra = self.extra_line(
            &catalog,
            &runs.iter().map(|r| r.plan.clone()).collect::<Vec<_>>(),
            chars,
            true,
            true,
            0,
        );
        for run in &runs {
            self.add_seat_fallback(
                &mut quote,
                &catalog,
                &run.plan,
                &run.member.model,
                chars,
                false,
            )?;
        }
        self.baseline_notes(
            Kind::Members,
            cli_lines,
            baseline_typical,
            openrouter_typical,
            cli_typical,
        )
        .await;
        let total = quote.base_total();
        self.plan_repair_note();
        let mut notes =
            self.cache_notes(&readers, quote.lines.iter().map(|l| l.micros).sum(), chars);
        notes.extend(
            self.ctx()
                .and_then(|ctx| ctx.pack.not_read(&ctx.job.opts.only)),
        );
        self.send_notes(notes);
        Ok((
            quote,
            skipped,
            PendingMembers {
                idea: idea.to_owned(),
                runs,
                total,
            },
        ))
    }

    /// The extra worst case approved up front: two more tries of each model and, when
    /// `fallbacks`, three tries on every fallback model. Each such attempt is still held
    /// against the daily cap one by one, as it happens.
    fn extra_line(
        &self,
        catalog: &Catalog,
        plans: &[CallPlan],
        chars: usize,
        fallbacks: bool,
        repairs: bool,
        // How many of `plans` retry only their own model.
        own_only: usize,
    ) -> Option<QuoteLine> {
        let mut micros: Micros = plans.iter().map(|p| p.max_micros * 2).sum();
        let mut names = Vec::new();
        if fallbacks {
            // The format-repair chain a writer may walk: two more tries of the repair model and
            // up to ATTEMPTS tries on each distinct fallback, all with the large repair prompt.
            // Its first try is the contingent line.
            if let Some(repair) = self.repair_plan(catalog).filter(|_| repairs) {
                micros += plans.len() as u64 * repair.max_micros * (ATTEMPTS as u64 - 1);
                let repair_chars =
                    openrouter::MAX_OUTPUT_TOKENS as usize * PRD_CHARS_PER_TOKEN + 4000;
                let mut seen = vec![self.cfg.format_model.clone()];
                for model in &self.cfg.fallback_models {
                    if seen.contains(model) {
                        continue;
                    }
                    seen.push(model.clone());
                    if let Ok(info) = catalog.priced(model)
                        && let Some(each) = self.repair_micros(info, repair_chars)
                    {
                        micros += each * ATTEMPTS as u64 * plans.len() as u64;
                    }
                }
            }
            let users = plans
                .iter()
                .filter(|p| p.cli.is_none())
                .count()
                .saturating_sub(own_only);
            let up_front = self.estimating.load(std::sync::atomic::Ordering::Relaxed);
            for model in &self.cfg.fallback_models {
                if users == 0 {
                    break;
                }
                if let Ok(plan) = catalog.priced(model).and_then(|info| {
                    if up_front {
                        let chars = self
                            .bound_rest(info, chars, MEMBER_FIT_OUTPUT_TOKENS)
                            .unwrap_or(chars);
                        self.dearest_plan(
                            info,
                            chars,
                            openrouter::MAX_OUTPUT_TOKENS,
                            money::MEMBER_EFFORT,
                        )
                    } else {
                        self.plan_member(info, chars)
                    }
                }) {
                    micros += plan.max_micros * ATTEMPTS as u64 * users as u64;
                    names.push(short_model(model).to_owned());
                }
            }
        }
        let mut label = if fallbacks {
            format!("If a model fails: up to {ATTEMPTS} tries")
        } else {
            format!("If the Squad Leader fails: up to {ATTEMPTS} tries, same model")
        };
        match names.as_slice() {
            [] => {}
            [one] => label.push_str(&format!(
                ", then the fallback model {one} (also up to {ATTEMPTS} tries)"
            )),
            many => {
                label.push_str(", then the fallback models");
                for (i, name) in many.iter().enumerate() {
                    label.push_str(&format!("{} {name}", if i == 0 { "" } else { ", then" }));
                }
                label.push_str(&format!(" (each also up to {ATTEMPTS} tries)"));
            }
        }
        (micros > 0).then_some(QuoteLine {
            label,
            model: String::new(),
            micros,
        })
    }

    /// The dearest a format repair on a fallback `info` can cost for any prompt up to `chars`.
    /// It is planned on the real PRD when it is sent, and a shorter one leaves more room for
    /// the answer. A repair carries no code pack.
    fn repair_micros(&self, info: &ModelInfo, chars: usize) -> Option<Micros> {
        // The longest prompt the window can hold at all, with the least answer room.
        let room = info
            .context_length
            .saturating_sub(1024.max(info.context_length / 20) + 1024 + 64);
        let chars = chars.min(room as usize * 3);
        self.dearest_of(info, chars, openrouter::MAX_OUTPUT_TOKENS, (0, 0), |turn| {
            money::plan_call(info, turn)
        })
        .ok()
        .map(|plan| plan.max_micros)
    }

    /// Worst case for a repair: a PRD that fills the whole output allowance, read back in.
    /// None when the repair may not be paid for.
    fn repair_plan(&self, catalog: &Catalog) -> Option<CallPlan> {
        if !self.paid_repair_allowed() {
            return None;
        }
        let repair_chars = openrouter::MAX_OUTPUT_TOKENS as usize * PRD_CHARS_PER_TOKEN + 4000;
        catalog
            .priced(&self.cfg.format_model)
            .ok()
            .and_then(|info| money::plan_call(info, repair_chars).ok())
    }

    /// Price calling one failed member again. Sends nothing.
    async fn quote_retry(
        &self,
        index: usize,
        idea: &str,
        started: bool,
    ) -> Result<(Quote, PendingRetry), QuoteErr> {
        if !started {
            return Err("There is nothing to retry yet.".into());
        }
        let mut member = self
            .cfg
            .members
            .get(index)
            .cloned()
            .ok_or("That member does not exist.")?;
        member.model = self.swapped(&member.model);
        let catalog = self.catalog().await?;
        let system = self.system_for();
        let user = self.member_user(idea);
        let chars = system.chars().count() + user.chars().count();
        let seat = cli_seats::member_seat(&member.nick);
        let routed = self.seat_kind(&seat).is_some();
        let info = catalog.priced(&member.model).ok();
        let (plan, line) = self
            .plan_seat(&seat, &member.model, info, &system, &user)
            .await?;
        if !routed && info.is_some_and(|info| !self.fits(info, chars, MEMBER_FIT_OUTPUT_TOKENS)) {
            let rows = vec![FitRow {
                who: member.nick.clone(),
                model: member.model.clone(),
                context: info.map_or(0, |i| i.context_length),
            }];
            return Err(QuoteErr::Fit(Box::new(self.fit_report(
                Kind::Members,
                &catalog,
                rows,
                chars,
            ))));
        }
        let repair = self.repair_plan(&catalog);
        let mut quote = Quote {
            title: format!("Call {} again", member.nick),
            lines: if routed {
                vec![]
            } else {
                vec![QuoteLine {
                    label: member.nick.clone(),
                    model: member.model.clone(),
                    micros: plan.max_micros,
                }]
            },
            contingent: vec![],
            extra: None,
        };
        if let Some(repair) = &repair {
            quote.contingent.push(QuoteLine {
                label: format!("{} format repair", member.nick),
                model: self.cfg.format_model.clone(),
                micros: repair.max_micros,
            });
        }
        quote.extra = self.extra_line(&catalog, std::slice::from_ref(&plan), chars, true, true, 0);
        self.add_seat_fallback(&mut quote, &catalog, &plan, &member.model, chars, false)?;
        let typical = info.map(|i| {
            money::usd_up(money::typical_call_usd(
                i,
                money::input_tokens(chars),
                self.ctx().map_or(0, |c| c.tokens),
                self.warm
                    .lock()
                    .unwrap()
                    .get(&i.id)
                    .is_some_and(|t| t.elapsed() < i.cache_lifetime()),
                money::TYPICAL_WRITER_OUT,
            ))
        });
        self.baseline_notes(
            Kind::Retry(index),
            line.into_iter().collect(),
            typical,
            if routed {
                0
            } else {
                typical.unwrap_or(plan.max_micros)
            },
            typical,
        )
        .await;
        self.plan_repair_note();
        let total = quote.base_total();
        Ok((
            quote,
            PendingRetry {
                run: MemberRun {
                    index,
                    member,
                    plan,
                    repair,
                },
                total,
            },
        ))
    }

    fn start_members(
        self: &Arc<Self>,
        prepared: PendingMembers,
        dir: &mut Option<OutputDir>,
        done: UnboundedSender<(usize, String)>,
    ) -> Result<(), String> {
        let cap = self.cap();
        {
            let mut ledger = self
                .ledger
                .lock()
                .map_err(|_| "internal error".to_owned())?;
            ledger
                .reserve(prepared.total, cap)
                .map_err(|e| e.to_string())?;
        }
        let slug = match self.ctx() {
            Some(ctx) if matches!(ctx.job.mode, Mode::Review | Mode::Design) => format!(
                "{}-{}",
                prompts::slug_max(&ctx.pack.name, 30),
                ctx.job.mode.final_suffix()
            ),
            Some(_) => format!("{}-newfeature", prompts::slug_max(&prepared.idea, 40)),
            None => prompts::slug(&prepared.idea),
        };
        let folder = OutputDir::create(&self.cwd, &slug).map_err(|_| {
            // Nothing was sent, so the hold is returned.
            if let Ok(mut l) = self.ledger.lock() {
                l.settle(prepared.total, 0);
            }
            "Squad cannot create the squad-prds folder here. Nothing was sent.".to_owned()
        })?;
        let records: Vec<_> = prepared
            .runs
            .iter()
            .filter_map(|run| {
                run.plan
                    .cli
                    .as_ref()
                    .map(|call| cli_seats::record::seat_record(call, None))
            })
            .collect();
        if !records.is_empty() {
            let record = serde_json::to_string_pretty(&records).map_err(|e| e.to_string())?;
            if let Err(error) =
                crate::config::write_private(&folder.path.join("cli-seats.json"), &record)
            {
                if let Ok(mut ledger) = self.ledger.lock() {
                    ledger.settle(prepared.total, 0);
                }
                return Err(format!(
                    "Cannot save CLI seat record: {error}. Nothing was sent. Next: retry or Back."
                ));
            }
        }
        *self.run_folder.lock().unwrap() = Some(folder.path.clone());
        if !records.is_empty() || self.seat_kind("leader").is_some() {
            crate::files::update_cli_record(&folder.path, |record| {
                record.seats = records;
            });
        }
        self.approve_seat_estimate(Kind::Members, &folder.path);
        // The idea as typed, so a saved plan can be opened later with its exact words.
        let _ = std::fs::write(folder.idea_file(), format!("{}\n", prepared.idea.trim()));
        if let Some(ctx) = self.ctx() {
            // The pack every call of this run reads, with its hash, so the run can be reproduced.
            let pack = Arc::clone(&ctx.pack);
            let (text_file, hash_file, skipped_file) = (
                folder.pack_file(),
                folder.pack_hash_file(),
                folder.pack_skipped_file(),
            );
            // Written before the run starts, so a saved run can always be reopened against its pack.
            let _ = std::fs::write(text_file, pack.text.as_bytes());
            let _ = std::fs::write(hash_file, format!("{}  code-pack.md\n", pack.hash));
            let _ = std::fs::write(skipped_file, pack.skipped_report());
            if let Some(evidence) = &ctx.evidence {
                // The screenshots every call looked at, next to the PRDs.
                let _ = evidence.save(&folder.path);
            }
        }
        let _ = self.tx.send(Ev::Started {
            folder: folder.path.clone(),
        });
        *dir = Some(folder.clone());
        if let Ok(mut c) = self.citations.lock() {
            c.clear();
        }
        let system = self.system_for();
        let user = self.member_user(&prepared.idea);
        for run in prepared.runs {
            let shared = self.clone();
            let (system, user, folder, done) =
                (system.clone(), user.clone(), folder.clone(), done.clone());
            tokio::spawn(async move {
                shared
                    .run_member(run, system, user, folder, done, "Writing the PRD")
                    .await
            });
        }
        Ok(())
    }

    /// Settle one call's hold: the reported cost, else (when billing is unknown) the bound.
    fn settle(&self, held: Micros, result: &Result<Completion, CallError>) -> Cost {
        let (actual, unknown) = match result {
            Ok(c) => match money::actual_micros(c.usage.as_ref()) {
                Some(a) => (a, false),
                None => (held, held > 0),
            },
            Err(e) => match (&e.sent, money::actual_micros(e.usage.as_ref())) {
                (Sent::No | Sent::Refused, _) => (0, false),
                (Sent::Unknown, Some(a)) => (a, false),
                (Sent::Unknown, None) => (held, held > 0),
            },
        };
        if let Ok(mut ledger) = self.ledger.lock() {
            ledger.settle(held, actual);
        }
        Cost {
            micros: actual,
            unknown,
        }
    }

    /// One call. With `dispatched`, the flag is set just before the HTTP request is first polled.
    async fn call_flagged(
        &self,
        plan: &CallPlan,
        system: Option<String>,
        user: String,
        dispatched: Option<&Arc<std::sync::atomic::AtomicBool>>,
        nonce: Option<&str>,
        on_delta: impl FnMut(Delta),
    ) -> Result<Completion, CallError> {
        let flag = dispatched
            .cloned()
            .unwrap_or_else(|| Arc::new(std::sync::atomic::AtomicBool::new(false)));
        let framing = Arc::new(std::sync::atomic::AtomicU8::new(0));
        let turn = cli_seats::record::Turn::new(
            self.run_folder.lock().unwrap().clone(),
            plan,
            flag.clone(),
            framing.clone(),
        );
        if let Some(call) = &plan.cli {
            let size = self.seat_size_for(
                call.kind,
                system.as_deref().unwrap_or_default(),
                &user,
                plan.max_tokens,
                plan.cli_attack.as_deref(),
                plan.prefix.is_some(),
            );
            let overflow = self
                .cli_overflowed
                .lock()
                .unwrap()
                .get(&call.seat)
                .is_some_and(|at| size.bytes >= *at);
            if size.bytes > size.cap_bytes || size.est_tokens > size.limit_tokens || overflow {
                let result = Err(CallError {
                    cli: Some(cli_seats::health::CliOutcome::TooBig),
                    message: format!(
                        "{} Nothing was sent. Next: use priced OpenRouter or Back.",
                        self.size_words(
                            call.kind,
                            &size,
                            system.as_deref().unwrap_or_default(),
                            &user,
                            plan.prefix.is_some(),
                        )
                    ),
                    sent: Sent::No,
                    usage: None,
                    status: None,
                    retry_after: None,
                });
                turn.finish(&result);
                return result;
            }
            let settings = self.seats.read().unwrap().settings.clone();
            let env = self.seat_env();
            #[cfg(test)]
            let env = if settings.fake {
                settings.fake_env.clone()
            } else {
                env
            };
            let permit = self.cli_permits.lock().unwrap()[&call.kind].clone();
            let result = cli_seats::run::call_tracked(
                call,
                plan.prefix.as_deref().map(String::as_str),
                system.as_deref().unwrap_or_default(),
                &user,
                plan.max_tokens,
                &settings,
                &env,
                permit,
                &self.cfg.api_key,
                nonce,
                Some(flag),
                Some(framing),
                Some(turn),
                plan.cli_attack.as_deref(),
                on_delta,
            )
            .await;
            if result.is_err() {
                self.cli_health.lock().unwrap().remove(&call.kind);
            }
            return result;
        }
        let request = plan.request(system, user);
        let total = Duration::from_millis(openrouter::entry_generation_timeout_ms(plan.max_tokens));
        // The supervisor survives cancellation of the waiter and explicitly saves the turn.
        let stop = tokio_util::sync::CancellationToken::new();
        let _cancel = stop.clone().drop_guard();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let http = self.http.clone();
        let cfg = self.cfg.clone();
        let mut task = tokio::spawn(async move {
            let result = tokio::select! {
                result = openrouter::stream_chat_flagged(&http, &cfg, &request, total, Some(flag.as_ref()), |delta| { let _ = tx.send(delta); }) => result,
                () = stop.cancelled() => Err(CallError {
                    cli: None, message: "cancelled".into(),
                    sent: if flag.load(std::sync::atomic::Ordering::SeqCst) { Sent::Unknown } else { Sent::No },
                    usage: None, status: None, retry_after: None,
                }),
            };
            turn.finish(&result);
            result
        });
        let mut on_delta = on_delta;
        let result = loop {
            tokio::select! {
                Some(delta) = rx.recv() => on_delta(delta),
                result = &mut task => {
                    while let Ok(delta) = rx.try_recv() { on_delta(delta); }
                    break result.unwrap_or_else(|_| Err(CallError { cli: None, message: "OpenRouter supervisor failed".into(), sent: Sent::Unknown, usage: None, status: None, retry_after: None }));
                }
            }
        };
        if plan.prefix.is_some()
            && result.is_ok()
            && let Ok(mut warm) = self.warm.lock()
        {
            warm.insert(plan.model.clone(), std::time::Instant::now());
        }
        result
    }

    /// The steps a call walks through: its own model, then each fallback that is listed and priced.
    pub(crate) async fn fallback_steps(&self, chars: usize) -> Vec<Step> {
        self.fallback_steps_for(chars, false).await
    }

    /// [`Self::fallback_steps`]; with `packed`, calls that carry the code pack, and fallbacks
    /// whose window cannot hold it are left out.
    async fn fallback_steps_for(&self, chars: usize, packed: bool) -> Vec<Step> {
        let Ok(catalog) = self.catalog().await else {
            return Vec::new();
        };
        self.cfg
            .fallback_models
            .iter()
            .filter_map(|model| {
                let info = catalog.priced(model).ok()?;
                let plan = if packed {
                    if !self.fits(info, chars, MEMBER_FIT_OUTPUT_TOKENS) {
                        return None;
                    }
                    self.plan_member(info, chars).ok()?
                } else {
                    money::plan_call(info, chars).ok()?
                };
                Some(Step {
                    model: model.clone(),
                    plan,
                })
            })
            .collect()
    }

    /// Walk `steps`: up to 3 attempts on each model, a flat wait between attempts, the next
    /// model after three failures. Every attempt is held against the daily cap before it is
    /// sent and settled at its real cost (its worst case when unknown). The first attempt of
    /// the first step is already held (`prepaid`). Stops, with the reason, if the cap would be passed.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn run_chain(
        &self,
        steps: &[Step],
        system: Option<String>,
        user: String,
        prepaid: bool,
        base_label: &str,
        on_delta: impl FnMut(Delta),
        on_attempt: impl Fn(AttemptInfo),
        on_wait: impl Fn(String),
    ) -> Chain {
        self.run_chain_skippable(
            steps, system, user, prepaid, base_label, on_delta, on_attempt, on_wait, None,
        )
        .await
    }

    /// `run_chain` that a skip flag can stop. A skipped call that already went out is counted at
    /// its worst case (flagged unknown, as for any call whose bill never came back); every hold
    /// not yet used is released.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn run_chain_skippable(
        &self,
        steps: &[Step],
        system: Option<String>,
        user: String,
        prepaid: bool,
        base_label: &str,
        mut on_delta: impl FnMut(Delta),
        on_attempt: impl Fn(AttemptInfo),
        on_wait: impl Fn(String),
        mut skip: Option<watch::Receiver<bool>>,
    ) -> Chain {
        // A fallback that is the model already tried is not a fallback: drop it.
        let keep = distinct_models(steps.iter().map(|s| s.model.as_str()));
        // The winning index handed back is the step's place in the caller's list, not the kept one.
        let origin: Vec<usize> = keep
            .iter()
            .enumerate()
            .filter(|(_, keep)| **keep)
            .map(|(i, _)| i)
            .collect();
        let steps: Vec<Step> = steps
            .iter()
            .zip(keep)
            .filter(|(_, keep)| *keep)
            .map(|(s, _)| s.clone())
            .collect();
        let steps = steps.as_slice();
        let mut cost = Cost::default();
        let mut errors: Vec<String> = Vec::new();
        let mut cli_error = None;
        let mut out_of_credits = false;
        let fallbacks = steps.len().saturating_sub(1);
        let mut paid_fallback_counted = false;
        for (si, step) in steps.iter().enumerate() {
            for attempt in 1..=ATTEMPTS {
                if !(prepaid && si == 0 && attempt == 1) {
                    let reserved = self
                        .ledger
                        .lock()
                        .map_err(|_| money::Refusal::Storage)
                        .and_then(|mut l| l.reserve(step.plan.max_micros, self.cap()));
                    if let Err(refusal) = reserved {
                        errors.push(format!("Retrying stopped. {refusal}"));
                        let mut chain = Chain::failed(errors, cost);
                        chain.cli = cli_error;
                        chain.out_of_credits = out_of_credits;
                        return chain;
                    }
                }
                let label = match (si, attempt) {
                    (0, 1) => base_label.to_owned(),
                    (0, n) => format!("{base_label} · attempt {n} of {ATTEMPTS}"),
                    (k, n) => format!(
                        "Fallback {k} of {fallbacks}: {}, attempt {n} of {ATTEMPTS}",
                        step.model
                    ),
                };
                let nonce = step
                    .plan
                    .cli
                    .as_ref()
                    .map(|_| format!("{:016x}", rand::random::<u64>()));
                on_attempt(AttemptInfo {
                    cli_user: nonce.as_deref().map(|n| {
                        cli_seats::run::user_text_for(&user, n, step.plan.cli_attack.as_deref())
                    }),
                    step: si,
                    attempt,
                    model: step.model.clone(),
                    label,
                });
                if let Some(rx) = &skip
                    && *rx.borrow()
                {
                    self.release(step.plan.max_micros);
                    return Chain::skipped(errors, cost, step.plan.cli.is_some());
                }
                let dispatched = Arc::new(std::sync::atomic::AtomicBool::new(false));
                let call = self.call_flagged(
                    &step.plan,
                    system.clone(),
                    user.clone(),
                    Some(&dispatched),
                    nonce.as_deref(),
                    &mut on_delta,
                );
                let result = match skip.as_mut() {
                    Some(rx) => tokio::select! {
                        r = call => r,
                        () = skipped(rx) => Err(CallError {
                            cli: None,
                            message: SKIPPED.to_owned(),
                            // Never polled: nothing left the machine, so it costs nothing.
                            sent: if dispatched.load(std::sync::atomic::Ordering::SeqCst) {
                                Sent::Unknown
                            } else {
                                Sent::No
                            },
                            usage: None,
                            status: None,
                            retry_after: None,
                        }),
                    },
                    None => call.await,
                };
                if si > 0
                    && steps[0].plan.cli.is_some()
                    && dispatched.load(std::sync::atomic::Ordering::SeqCst)
                    && !paid_fallback_counted
                {
                    paid_fallback_counted = true;
                    if let Some(folder) = self.run_folder.lock().unwrap().as_ref() {
                        crate::files::update_cli_record(folder, |r| r.seat_fallbacks += 1);
                    }
                }
                let was_skipped = result.as_ref().is_err_and(|e| e.message == SKIPPED);
                let spent = self.settle(step.plan.max_micros, &result);
                cost.micros += spent.micros;
                cost.unknown |= spent.unknown;
                if was_skipped {
                    cost.unknown |= spent.micros > 0;
                    return Chain::skipped(errors, cost, step.plan.cli.is_some());
                }
                let error = match result {
                    Ok(completion) => {
                        return Chain {
                            result: Ok((completion, origin[si])),
                            cli: None,
                            out_of_credits,
                            cost,
                        };
                    }
                    Err(error) => error,
                };
                if error.cli.is_some() {
                    cli_error = error.cli.clone();
                }
                out_of_credits |= step.plan.cli.is_none() && error.status == Some(402);
                if error.cli == Some(cli_seats::health::CliOutcome::Overflow)
                    && let Some(call) = &step.plan.cli
                {
                    self.cli_overflowed.lock().unwrap().insert(
                        call.seat.clone(),
                        // The same size the check before a call compares against.
                        Self::suffix_chars(call.kind)
                            + cli_seats::run::body_bytes_for(
                                step.plan.prefix.as_deref().map(String::as_str),
                                system.as_deref().unwrap_or_default(),
                                &user,
                                step.plan.cli_attack.as_deref(),
                            ),
                    );
                }
                let mut message = self.cfg.api_key.redact(&error.message);
                let too_big = openrouter::is_context_overflow(&message);
                if too_big {
                    let at = self.pack_window(&step.model);
                    if let Ok(mut o) = self.overflowed.lock() {
                        let slot = o.entry(step.model.clone()).or_insert(at);
                        *slot = (*slot).min(at);
                    }
                    message = format!(
                        "{PROMPT_TOO_BIG} {}'s window. Trying again cannot help. ({})",
                        step.model,
                        crate::plain::ellipsize(&message, 200)
                    );
                }
                errors.push(if step.plan.cli.is_some() {
                    message.clone()
                } else {
                    format!("{} attempt {attempt}: {message}", step.model)
                });
                let lead = match error.status {
                    Some(status) => format!("OpenRouter returned HTTP {status}: {message}"),
                    None => message.clone(),
                };
                if too_big
                    || (error.cli == Some(cli_seats::health::CliOutcome::Timeout)
                        && step.plan.cli.as_ref().is_some_and(|c| {
                            matches!(
                                c.kind,
                                cli_seats::CliKind::Gemini | cli_seats::CliKind::Antigravity
                            )
                        }))
                    || retry_cannot_help(error.status)
                    || error.cli.as_ref().is_some_and(|o| {
                        step.plan
                            .cli
                            .as_ref()
                            .is_some_and(|c| !cli_seats::health::retryable_for(c.kind, o))
                    })
                {
                    if let Some(next) = steps.get(si + 1) {
                        let detail = crate::plain::ellipsize(&message, 140);
                        if let (Some(call), Some(outcome)) = (&step.plan.cli, &error.cli) {
                            let who = cli_seats::seat_display_name(&call.seat);
                            on_wait(format!(
                                "{who} on {}: {}. {} takes over on OpenRouter (up to 3 tries, upper bound {}).",
                                call.kind.bin_name(),
                                outcome.label(),
                                next.model,
                                money::fmt_usd(
                                    next.plan.max_micros.saturating_mul(ATTEMPTS as u64)
                                )
                            ));
                        } else {
                            on_wait(format!(
                                "{} rejected the request (HTTP {}: {detail}), which retrying will not fix, so the fallback model takes over: {}",
                                step.model,
                                error.status.unwrap_or(0),
                                next.model
                            ));
                        }
                    }
                    break;
                }
                if attempt < ATTEMPTS {
                    let wait = error
                        .retry_after
                        .filter(|r| *r > self.tuning.retry_wait)
                        .unwrap_or(self.tuning.retry_wait);
                    let hint = match steps.get(si + 1) {
                        Some(next) if si == 0 => {
                            format!(" · falls back to {} after {ATTEMPTS} failures", next.model)
                        }
                        Some(next) => {
                            format!(" · next fallback {} after {ATTEMPTS} failures", next.model)
                        }
                        None if si > 0 => " · no fallbacks left after this".to_owned(),
                        None => String::new(),
                    };
                    let deadline = tokio::time::Instant::now() + wait;
                    loop {
                        let left = deadline.saturating_duration_since(tokio::time::Instant::now());
                        if left.is_zero() {
                            break;
                        }
                        on_wait(format!(
                            "{lead}: retrying in {} s, attempt {} of {ATTEMPTS}{hint}",
                            left.as_secs_f64().ceil() as u64,
                            attempt + 1
                        ));
                        let nap = tokio::time::sleep(left.min(Duration::from_secs(1)));
                        match skip.as_mut() {
                            Some(rx) => tokio::select! {
                                () = nap => {}
                                () = skipped(rx) => {
                                    return Chain::skipped(errors, cost, step.plan.cli.is_some());
                                }
                            },
                            None => nap.await,
                        }
                    }
                } else if let Some(next) = steps.get(si + 1) {
                    on_wait(format!(
                        "{lead}: {ATTEMPTS} attempts failed, switching to fallback {} of {fallbacks}: {}",
                        si + 1,
                        next.model
                    ));
                }
            }
        }
        let mut chain = Chain::failed(errors, cost);
        chain.cli = cli_error;
        chain.out_of_credits = out_of_credits;
        chain
    }

    async fn run_member(
        self: Arc<Self>,
        run: MemberRun,
        system: String,
        user: String,
        folder: OutputDir,
        done: UnboundedSender<(usize, String)>,
        label: &str,
    ) {
        let index = run.index;
        let (flag, skip) = watch::channel(false);
        if let Ok(mut skips) = self.skips.lock() {
            skips.insert(index, flag);
        }
        self.clone()
            .run_member_inner(run, system, user, folder, done, label, skip)
            .await;
        if let Ok(mut skips) = self.skips.lock() {
            skips.remove(&index);
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn run_member_inner(
        self: Arc<Self>,
        run: MemberRun,
        system: String,
        user: String,
        folder: OutputDir,
        done: UnboundedSender<(usize, String)>,
        label: &str,
        skip: watch::Receiver<bool>,
    ) {
        let index = run.index;
        let send = |ev: MemberEv| {
            let _ = self.tx.send(Ev::Member(index, ev));
        };
        send(MemberEv::Running);
        let repair_hold = run.repair.as_ref().map_or(0, |plan| plan.max_micros);
        let chars = system.chars().count() + user.chars().count();
        let mut steps = vec![Step {
            model: run.plan.model.clone(),
            plan: run.plan.clone(),
        }];
        if run.plan.cli.is_none() {
            steps.extend(self.fallback_steps_for(chars, true).await);
        } else if let Ok(catalog) = self.catalog().await {
            match self.seat_paid_steps(&catalog, &run.plan, &run.member.model, chars) {
                Ok(paid) => steps.extend(paid),
                Err(reason) => {
                    self.release(repair_hold);
                    send(MemberEv::Failed {
                        reason,
                        cost: Cost::default(),
                    });
                    return;
                }
            }
        }
        let chain = self
            .run_chain_skippable(
                &steps,
                Some(system.clone()),
                user.clone(),
                true,
                label,
                |delta| {
                    send_delta(
                        &delta,
                        |t| send(MemberEv::Text(t)),
                        |t| send(MemberEv::Think(t)),
                    );
                },
                |info| {
                    if info.step > 0 && info.attempt == 1 {
                        send(MemberEv::Fallback(short_model(&info.model).to_owned()));
                    }
                    send(MemberEv::Prompt {
                        label: info.label,
                        model: info.model,
                        system: Some(system.clone()),
                        user: info.cli_user.unwrap_or_else(|| user.clone()),
                    });
                },
                |note| send(MemberEv::Retrying(note)),
                Some(skip.clone()),
            )
            .await;
        let mut cost = chain.cost;
        let (completion, via) = match chain.result {
            Ok((completion, step)) => {
                // Remember which model really wrote this PRD, so Blow it up attacks with that one.
                if let Ok(mut used) = self.used.lock() {
                    if step > 0 {
                        used.insert(index, steps[step].model.clone());
                    } else {
                        used.remove(&index);
                    }
                }
                (
                    completion,
                    (step > 0).then(|| short_model(&steps[step].model).to_owned()),
                )
            }
            Err(reason) => {
                // The repair hold was never needed.
                self.release(repair_hold);
                send(MemberEv::Failed {
                    reason: reason.clone(),
                    cost,
                });
                if reason != SKIPPED
                    && let Some(call) = &run.plan.cli
                {
                    let mut p = self.seat_problem(
                        &call.seat,
                        &run.member.model,
                        call.kind,
                        chain
                            .cli
                            .unwrap_or(cli_seats::health::CliOutcome::Failed(-1)),
                        reason,
                    );
                    p.out_of_credits = chain.out_of_credits;
                    let _ = self.tx.send(Ev::SeatIssue {
                        kind: Kind::Retry(index),
                        problems: vec![p],
                    });
                }
                return;
            }
        };
        let mut text = self.qualify(&run.member.nick, completion.text.trim().to_owned());
        let mut warning = completion
            .truncated()
            .then(|| "The model hit its output limit, so this PRD may be cut off.".to_owned());
        let path = folder.member_file(&run.member.nick, via.as_deref());
        // The PRD lands now: save it before any repair.
        if folder.save(&path, &text).is_err() {
            warning = Some("Squad could not save this PRD to disk.".into());
        } else {
            let _ = self.tx.send(Ev::Saved {
                index,
                path: path.clone(),
            });
        }
        let mode = self.mode();
        let missing = prompts::missing_sections_for(mode, &text);
        if missing.is_empty() {
            self.release(repair_hold);
        } else {
            let message = prompts::format_repair_message_for(mode, &text);
            // The leader's plan first; OpenRouter only when its repair was priced and held.
            let mut repair_steps: Vec<Step> =
                self.plan_repair_step(&message).await.into_iter().collect();
            if let Some(plan) = run.repair {
                if !repair_steps.is_empty() {
                    // A paid step after the plan call takes its own hold when it is sent.
                    self.release(repair_hold);
                }
                repair_steps.push(Step {
                    model: self.cfg.format_model.clone(),
                    plan,
                });
                repair_steps.extend(self.fallback_steps(message.chars().count()).await);
            }
            if repair_steps.is_empty() {
                warning = Some(join_warning(
                    warning,
                    format!(
                        "Missing sections {}; format repair was unavailable.",
                        list(&missing)
                    ),
                ));
            } else {
                send(MemberEv::Repairing);
                let chain = self
                    .run_chain_skippable(
                        &repair_steps,
                        None,
                        message.clone(),
                        true,
                        "Format repair",
                        |delta| {
                            send_delta(
                                &delta,
                                |t| send(MemberEv::Text(t)),
                                |t| send(MemberEv::Think(t)),
                            );
                        },
                        |info| {
                            send(MemberEv::Prompt {
                                label: info.label,
                                model: info.model,
                                system: None,
                                user: info.cli_user.unwrap_or_else(|| message.clone()),
                            });
                        },
                        |note| send(MemberEv::Retrying(note)),
                        Some(skip.clone()),
                    )
                    .await;
                cost.micros += chain.cost.micros;
                cost.unknown |= chain.cost.unknown;
                match chain.result {
                    Ok((repaired, _)) => {
                        let repaired_text =
                            self.qualify(&run.member.nick, repaired.text.trim().to_owned());
                        if repaired.truncated()
                            || !prompts::repair_keeps_content(&text, &repaired_text)
                        {
                            warning = Some(join_warning(
                                warning,
                                format!(
                                    "Missing sections {}. The format repair would have shortened the PRD, so the original was kept.",
                                    list(&missing)
                                ),
                            ));
                        } else {
                            text = repaired_text;
                            if folder.save(&path, &text).is_err() {
                                warning = Some(join_warning(
                                    warning,
                                    "Squad could not save the repaired PRD.".into(),
                                ));
                            }
                            let still = prompts::missing_sections_for(mode, &text);
                            if !still.is_empty() {
                                warning = Some(join_warning(
                                    warning,
                                    format!(
                                        "Still missing sections {} after one repair.",
                                        list(&still)
                                    ),
                                ));
                            }
                        }
                    }
                    Err(reason) => {
                        warning = Some(join_warning(
                            warning,
                            format!(
                                "Missing sections {}. Format repair failed ({reason}); the original was kept.",
                                list(&missing)
                            ),
                        ));
                    }
                }
            }
        }
        let _ = done.send((index, text.clone()));
        send(MemberEv::Done {
            text,
            warning,
            cost,
        });
    }

    pub(crate) fn release(&self, held: Micros) {
        if held > 0
            && let Ok(mut ledger) = self.ledger.lock()
        {
            ledger.settle(held, 0);
        }
    }

    /// An upper bound for the stages after the writers, before any PRD exists: each writer's
    /// PRD is assumed to be [`ESTIMATE_PRD_TOKENS`] long, and so is the Ultimate PRD. Nothing is
    /// sent, and no pending quote changes. A real stage is priced again from the real text.
    async fn estimate_rest(
        &self,
        idea: &str,
        with_blow: bool,
        swap: bool,
    ) -> Result<(Micros, Micros, Vec<(String, String)>), QuoteErr> {
        // The estimate prices a proposed swap, it never puts one into effect: the session's
        // swaps and the proposal are put back whatever happens, and the real stage swaps (or
        // asks) from the real PRDs.
        let swaps = self.swaps.lock().map(|s| s.clone()).unwrap_or_default();
        let proposed = self.proposed.lock().map(|p| p.clone()).unwrap_or_default();
        let result = self.estimate_inner(idea, with_blow, swap).await;
        let restore = || {
            if let Ok(mut s) = self.swaps.lock() {
                *s = swaps.clone();
            }
            if let Ok(mut p) = self.proposed.lock() {
                *p = proposed.clone();
            }
        };
        restore();
        let (mut combine, mut blow, swapped) = result?;
        if !swapped.is_empty() {
            // The real stage may not need the swap, so the bound is the worse of the two.
            if let Ok((q, _)) = self.quote_combine(idea, self.stand_ins(), true).await {
                combine = combine.max(q.total());
            }
            if with_blow
                && let Ok((q, _, _)) = self.quote_blow(idea, &self.stand_in_ultimate(), true).await
            {
                blow = blow.max(q.total());
            }
            restore();
        }
        Ok((combine, blow, swapped))
    }

    /// Typical cost of the combine and (with `blow`) Blow it up, for display only. The members
    /// have all read the pack already, so their caches are warm; the leader's is when it is a
    /// member too. Capped at `worst`.
    async fn typical_later(&self, with_blow: bool, worst: Micros) -> Micros {
        if self.seat_kind("leader").is_some()
            || self
                .cfg
                .members
                .iter()
                .any(|m| self.seat_kind(&cli_seats::member_seat(&m.nick)).is_some())
        {
            return self
                .later_cost(with_blow, false)
                .await
                .unwrap_or(worst)
                .min(worst);
        }
        let Ok(catalog) = self.catalog().await else {
            return worst;
        };
        let pack = self.ctx().map_or(0, |c| c.pack.tokens);
        let n = self
            .cfg
            .members
            .iter()
            .filter(|m| !self.writer_skipped(m))
            .count() as u64;
        let leader_model = self.leader_model();
        let Ok(leader) = catalog.priced(&leader_model) else {
            return worst;
        };
        let member_infos: Vec<&ModelInfo> = self
            .cfg
            .members
            .iter()
            .filter(|m| !self.writer_skipped(m))
            .filter_map(|m| catalog.priced(&self.swapped(&m.model)).ok())
            .collect();
        let leader_hot = member_infos.iter().any(|i| i.id == leader.id);
        let prompt = money::TYPICAL_PROMPT_TOKENS;
        let prd = money::TYPICAL_PRD_TOKENS;
        let mut usd = money::typical_call_usd(
            leader,
            prompt + n * prd,
            pack,
            leader_hot,
            money::TYPICAL_COMBINE_OUT,
        );
        if with_blow {
            for info in &member_infos {
                usd += money::typical_call_usd(
                    info,
                    prompt + money::TYPICAL_ULTIMATE_TOKENS,
                    pack,
                    true,
                    money::TYPICAL_ATTACK_OUT,
                );
            }
            usd += money::typical_call_usd(
                leader,
                prompt + money::TYPICAL_ULTIMATE_TOKENS + n * money::TYPICAL_ATTACK_OUT,
                pack,
                true,
                money::TYPICAL_RULING_OUT,
            );
        }
        money::usd_up(usd).min(worst)
    }

    /// A PRD of the calibrated expected size, for gating a plan seat before the PRD exists.
    fn expected_prd(&self) -> String {
        "x".repeat(cli_seats::plan::expected_writer_chars(self.mode()))
    }

    fn stand_ins(&self) -> Vec<(String, String)> {
        let text = "x".repeat(ESTIMATE_PRD_TOKENS * PRD_CHARS_PER_TOKEN);
        self.cfg
            .members
            .iter()
            .filter(|m| !self.writer_skipped(m))
            .map(|m| (format!("{} ({})", m.nick, m.model), text.clone()))
            .collect()
    }
    fn stand_in_ultimate(&self) -> String {
        "x".repeat(COMBINE_MAX_OUTPUT_TOKENS as usize * PRD_CHARS_PER_TOKEN)
    }

    async fn estimate_inner(
        &self,
        idea: &str,
        with_blow: bool,
        swap: bool,
    ) -> Result<(Micros, Micros, Vec<(String, String)>), QuoteErr> {
        let text = "x".repeat(ESTIMATE_PRD_TOKENS * PRD_CHARS_PER_TOKEN);
        let finished: Vec<(String, String)> = self
            .cfg
            .members
            .iter()
            .filter(|m| !self.writer_skipped(m))
            .map(|m| (format!("{} ({})", m.nick, m.model), text.clone()))
            .collect();
        let mut swapped: Vec<(String, String)> = Vec::new();
        let mut combine = None;
        for _ in 0..3 {
            match self.quote_combine(idea, finished.clone(), !swap).await {
                Ok((q, _)) => {
                    combine = Some(q.total());
                    break;
                }
                Err(QuoteErr::Fit(report)) if swap && !report.swap_to.is_empty() => {
                    swapped.extend(report.swap_to.clone());
                    if !self.apply_swaps() {
                        return Err(QuoteErr::Fit(report));
                    }
                }
                Err(e) => return Err(e),
            }
        }
        let combine = combine.ok_or_else(|| {
            QuoteErr::Msg(
                "A model's context window cannot hold the later stages even after swapping."
                    .to_owned(),
            )
        })?;
        let mut blow = 0;
        let mut blow_done = false;
        if with_blow {
            // The Ultimate PRD can be as long as the combine's whole output.
            let ultimate = "x".repeat(COMBINE_MAX_OUTPUT_TOKENS as usize * PRD_CHARS_PER_TOKEN);
            for _ in 0..3 {
                match self.quote_blow(idea, &ultimate, !swap).await {
                    Ok((q, _, _)) => {
                        blow = q.total();
                        blow_done = true;
                        break;
                    }
                    Err(QuoteErr::Fit(report)) if swap && !report.swap_to.is_empty() => {
                        swapped.extend(report.swap_to.clone());
                        if !self.apply_swaps() {
                            return Err(QuoteErr::Fit(report));
                        }
                    }
                    Err(e) => return Err(e),
                }
            }
            if !blow_done {
                return Err(QuoteErr::Msg(
                    "A model's context window cannot hold the later stages even after swapping."
                        .to_owned(),
                ));
            }
        }
        Ok((combine, blow, swapped))
    }

    /// With `bound`, the prompt of a call is clamped to what the model's window admits (a
    /// call that cannot fit is never sent, so it costs nothing beyond that), for the up-front
    /// upper bound; the real quotes pass `false` and ask for a fit choice instead.
    async fn quote_combine(
        &self,
        idea: &str,
        finished: Vec<(String, String)>,
        bound: bool,
    ) -> Result<(Quote, PendingCombine), QuoteErr> {
        self.quote_combine_with(idea, finished, bound, false).await
    }

    /// [`Self::quote_combine`]; with `asking` the quote also covers the question call, and the
    /// combine is priced with room for the decisions it may bring. A question call that cannot
    /// be planned leaves a plain combine quote and a note.
    async fn quote_combine_with(
        &self,
        idea: &str,
        finished: Vec<(String, String)>,
        bound: bool,
        asking: bool,
    ) -> Result<(Quote, PendingCombine), QuoteErr> {
        self.require_writer_only_openrouter("leader", &self.leader_model())?;
        if matches!(
            self.seat_kind("leader"),
            Some(cli_seats::CliKind::Gemini | cli_seats::CliKind::Antigravity)
        ) {
            self.send_notes(vec![self.writer_only_policy().into()]);
        }
        if self
            .seat_kind("leader")
            .is_some_and(|k| self.member_only(k))
        {
            self.send_notes(vec![cli_seats::codex::STAGE_POLICY.into()]);
        }
        let catalog = self.catalog().await?;
        let leader_model = self.leader_model();
        let info = if self.leader_seat_kind().is_some() {
            catalog.priced(&leader_model).ok()
        } else {
            Some(catalog.priced(&leader_model)?)
        };
        // An up-front estimate has no PRDs yet, only ceiling-sized stand-ins.
        let up_front = bound || self.estimating.load(std::sync::atomic::Ordering::Relaxed);
        let writers = finished.len();
        let mut order: Vec<usize> = (0..finished.len()).collect();
        order.shuffle(&mut rand::rng());
        let plans: Vec<&str> = order.iter().map(|i| finished[*i].1.as_str()).collect();
        let sources = order
            .iter()
            .enumerate()
            .map(|(k, i)| format!("{} = {}", prompts::plan_label(k), finished[*i].0))
            .collect();
        let user = self.leader_user(idea, &plans);
        let system = self.system_for();
        let mut rest = user.chars().count() + system.chars().count();
        let ask = if asking {
            self.plan_ask(&catalog, info, &leader_model, idea, &plans, &system, &user)
                .await
                .ok()
        } else {
            None
        };
        let no_questions = (asking && ask.is_none()).then(|| {
            "The Squad Leader cannot ask you questions this time, so this price covers the combine only.".to_owned()
        });
        let ask_rest = ask.as_ref().map_or(0, |a| a.chars());
        if ask.is_some() {
            rest += crate::ask::BLOCK_CAP_CHARS;
        }
        if self.leader_seat_kind().is_some() {
            // The seat's size cap must also hold the answers that do not exist yet.
            let sized = if up_front {
                // Gate on the size the terminal gates on before the writers; the real
                // prompt is checked again when the PRDs exist. A paid fallback stays
                // priced on the ceiling.
                let sample = self.expected_prd();
                self.leader_user(idea, &vec![sample.as_str(); writers])
            } else {
                match ask {
                    Some(_) => asking::with_decision_room(&user),
                    None => user.clone(),
                }
            };
            if up_front && let Some(info) = info {
                // With a swap asked for, a paid cover that cannot hold the stage is a fit
                // choice now, not an error after the writers are paid for.
                if !bound && self.paid_cover() && !self.fits(info, rest, FIT_OUTPUT_TOKENS) {
                    let rows = vec![FitRow {
                        who: "Squad Leader".into(),
                        model: leader_model.clone(),
                        context: self.fit_context(info),
                    }];
                    return Err(QuoteErr::Fit(Box::new(self.fit_report(
                        Kind::Combine,
                        &catalog,
                        rows,
                        rest,
                    ))));
                }
                rest = self
                    .bound_rest(info, rest, FIT_OUTPUT_TOKENS)
                    .unwrap_or(rest);
            }
            let (mut plan, _) = self
                .plan_seat("leader", &leader_model, info, &system, &sized)
                .await?;
            plan.max_tokens = COMBINE_MAX_OUTPUT_TOKENS;
            let mut quote = Quote {
                title: "Combine into the Ultimate PRD".into(),
                ..Quote::default()
            };
            // Answers still to come make this prompt a ceiling too.
            self.add_seat_fallback(
                &mut quote,
                &catalog,
                &plan,
                &leader_model,
                rest,
                up_front || ask.is_some(),
            )?;
            let mut entries = Vec::new();
            if let Some(a) = &ask {
                entries.push(("ask", &*leader_model, &a.plan, TYPICAL_ASK_OUT, ask_rest));
                // Plan-billed calls have no price lines, but the front ends know a price
                // covers the questions by the "Your questions" line.
                for (label, call) in [(crate::ask::QUOTE_LABEL, &a.plan), ("Squad Leader", &plan)] {
                    quote.lines.push(QuoteLine {
                        label: label.into(),
                        model: call
                            .cli
                            .as_ref()
                            .map(|c| format!("{} plan", c.kind.bin_name()))
                            .unwrap_or_default(),
                        micros: call.max_micros,
                    });
                }
            }
            entries.push((
                "leader",
                &leader_model,
                &plan,
                money::TYPICAL_COMBINE_OUT,
                rest,
            ));
            self.stage_baseline(Kind::Combine, &catalog, &entries).await;
            self.send_notes(no_questions.into_iter().collect());
            return Ok((
                quote,
                PendingCombine {
                    plan,
                    user,
                    sources,
                    ask,
                    decisions: None,
                },
            ));
        }
        let info = info.ok_or_else(|| {
            format!("{leader_model} is not in OpenRouter's model list, so its price is unknown and no call was made.")
        })?;
        if bound {
            rest = self
                .bound_rest(info, rest, FIT_OUTPUT_TOKENS)
                .ok_or_else(|| {
                    format!("{leader_model} has no room for a combine prompt, so nothing was sent.")
                })?;
        }
        if !self.fits(info, rest, FIT_OUTPUT_TOKENS) {
            let rows = vec![FitRow {
                who: "Squad Leader".into(),
                model: leader_model.clone(),
                context: self.fit_context(info),
            }];
            return Err(QuoteErr::Fit(Box::new(self.fit_report(
                Kind::Combine,
                &catalog,
                rows,
                rest,
            ))));
        }
        let plan = if up_front {
            self.dearest_plan(info, rest, COMBINE_MAX_OUTPUT_TOKENS, money::LEADER_EFFORT)?
        } else {
            self.plan_with(info, rest, COMBINE_MAX_OUTPUT_TOKENS, money::LEADER_EFFORT)?
        };
        let mut entries = Vec::new();
        let mut readers = Vec::new();
        let mut lines = Vec::new();
        let mut calls = Vec::new();
        if let Some(a) = &ask {
            entries.push(("ask", &*leader_model, &a.plan, TYPICAL_ASK_OUT, ask_rest));
            readers.push((info, a.plan.max_micros, TYPICAL_ASK_OUT));
            lines.push(QuoteLine {
                label: crate::ask::QUOTE_LABEL.into(),
                model: leader_model.clone(),
                micros: a.plan.max_micros,
            });
            calls.push(a.plan.clone());
        }
        entries.push((
            "leader",
            &leader_model,
            &plan,
            money::TYPICAL_COMBINE_OUT,
            rest,
        ));
        readers.push((info, plan.max_micros, money::TYPICAL_COMBINE_OUT));
        lines.push(QuoteLine {
            label: "Squad Leader".into(),
            model: leader_model.clone(),
            micros: plan.max_micros,
        });
        calls.push(plan.clone());
        self.stage_baseline(Kind::Combine, &catalog, &entries).await;
        self.send_notes(self.cache_notes(&readers, lines.iter().map(|l| l.micros).sum(), rest));
        self.send_notes(no_questions.into_iter().collect());
        let mut quote = Quote {
            title: "Combine into the Ultimate PRD".into(),
            lines,
            contingent: vec![],
            extra: None,
        };
        quote.extra = self.extra_line(&catalog, &calls, 0, false, false, 0);
        Ok((
            quote,
            PendingCombine {
                plan,
                user,
                sources,
                ask,
                decisions: None,
            },
        ))
    }

    async fn run_combine(
        self: Arc<Self>,
        prepared: PendingCombine,
        folder: OutputDir,
        _idea: String,
        ultimate: UnboundedSender<String>,
    ) {
        let send = |ev: CombineEv| {
            let _ = self.tx.send(Ev::Combine(ev));
        };
        send(CombineEv::Running);
        let system = self.system_for();
        let step = Step {
            model: prepared.plan.model.clone(),
            plan: prepared.plan.clone(),
        };
        let mut steps = vec![step];
        if let Ok(catalog) = self.catalog().await {
            match self.seat_paid_steps(
                &catalog,
                &prepared.plan,
                &self.leader_model(),
                system.chars().count() + prepared.user.chars().count(),
            ) {
                Ok(paid) => steps.extend(paid),
                Err(reason) => {
                    self.release(prepared.plan.max_micros);
                    send(CombineEv::Failed {
                        reason,
                        cost: Cost::default(),
                    });
                    return;
                }
            }
        }
        let chain = self
            .run_chain(
                &steps,
                Some(system.clone()),
                prepared.user.clone(),
                true,
                "Combining into the Ultimate PRD",
                |delta| {
                    send_delta(
                        &delta,
                        |t| send(CombineEv::Text(t)),
                        |t| send(CombineEv::Think(t)),
                    );
                },
                |info| {
                    send(CombineEv::Prompt {
                        label: info.label,
                        model: info.model,
                        system: Some(system.clone()),
                        user: info.cli_user.unwrap_or_else(|| prepared.user.clone()),
                    });
                },
                |note| send(CombineEv::Retrying(note)),
            )
            .await;
        let cost = chain.cost;
        match chain.result {
            Ok((completion, _)) => {
                let parts = prompts::parse_combine(&completion.text);
                let text = self.qualify("Ultimate PRD", parts.prd);
                let mut warning = completion.truncated().then(|| {
                    "The leader hit its output limit, so this PRD may be cut off.".to_owned()
                });
                let cites = self.citation_notes();
                let mut cites_left = (!cites.is_empty()).then_some(cites);
                if let Some(analysis) = parts.analysis {
                    let analysis = match cites_left.take() {
                        Some(c) => format!("{analysis}\n\n{c}"),
                        None => analysis,
                    };
                    let head = format!(
                        "# Combine analysis\n\nSources (the leader saw only the file names):\n{}\n\n",
                        prepared
                            .sources
                            .iter()
                            .map(|s| format!("- {s}"))
                            .collect::<Vec<_>>()
                            .join("\n")
                    );
                    if folder
                        .save(&folder.combine_analysis_file(), &(head + &analysis))
                        .is_err()
                    {
                        warning = Some(join_warning(
                            warning,
                            "Squad could not save the leader's analysis.".into(),
                        ));
                    }
                }
                let audit = match (parts.audit, cites_left.take()) {
                    (Some(a), Some(c)) => Some(format!("{a}\n\n{c}")),
                    (None, Some(c)) => Some(c),
                    (a, None) => a,
                };
                if let Some(audit) = audit
                    && folder.save(&folder.combine_audit_file(), &audit).is_err()
                {
                    warning = Some(join_warning(
                        warning,
                        "Squad could not save the leader's audit.".into(),
                    ));
                }
                let path = folder.ultimate_file();
                // The decisions file only ever describes the Ultimate PRD on disk.
                if folder.save(&path, &text).is_err() {
                    warning = Some(join_warning(
                        warning,
                        "Squad could not save the Ultimate PRD.".into(),
                    ));
                } else {
                    let file = folder.decisions_file();
                    match &prepared.decisions {
                        Some(block) if folder.save(&file, block).is_err() => {
                            // Older answers must not pass for these.
                            let _ = std::fs::remove_file(&file);
                            warning = Some(join_warning(
                                warning,
                                "Squad could not save your decisions, so a reopened run will not know your answers.".into(),
                            ));
                        }
                        Some(_) => {}
                        None => {
                            let _ = std::fs::remove_file(&file);
                        }
                    }
                }
                if self.mode().is_code() {
                    // The final file of a code run exists from the first Ultimate on.
                    let _ = folder.save(&folder.final_file(), &text);
                }
                self.decide_on(prepared.decisions.clone());
                let _ = ultimate.send(text.clone());
                send(CombineEv::Done {
                    text,
                    warning,
                    cost,
                    path,
                });
            }
            Err(reason) => {
                self.failed_seat(
                    &prepared.plan,
                    Kind::Combine,
                    (chain.cli, chain.out_of_credits),
                    &reason,
                );
                send(CombineEv::Failed { reason, cost });
            }
        }
    }
}

/// One reviewer in the round: the letter the leader sees, who it really was, what it said.
struct Reviewer {
    letter: char,
    nick: String,
    model: String,
    /// The findings whose quote is in the PRD: all the leader sees.
    text: String,
    kept_count: usize,
    /// (ID, title, reason) of the findings thrown away.
    dropped: Vec<(String, String, String)>,
}

impl Shared {
    /// Price Blow it up: every member's attack, and the leader's ruling and rewrite.
    async fn quote_blow(
        &self,
        idea: &str,
        ultimate: &str,
        bound: bool,
    ) -> Result<(Quote, Vec<(String, String)>, PendingBlow), QuoteErr> {
        self.require_writer_only_openrouter("leader", &self.leader_model())?;
        let catalog = self.catalog().await?;
        let system = self.system_for();
        let user = prompts::attack_user_message_for(self.mode(), idea, ultimate);
        // Antigravity attacks on its plan, so only its leader seat needs the note.
        // Up-front estimates use stand-in texts: they must not report anyone as sitting out.
        let estimate = bound || self.estimating.load(std::sync::atomic::Ordering::Relaxed);
        // Plan seats are gated on this: the real Ultimate PRD when it exists, else the
        // expected size. Paid calls and fallbacks are priced on `ultimate`.
        let seat_ultimate = if estimate {
            self.expected_prd()
        } else {
            ultimate.to_owned()
        };
        let seat_user = prompts::attack_user_message_for(self.mode(), idea, &seat_ultimate);
        let skip_paid = self.seats.read().unwrap().settings.skip_paid_attackers;
        let mut writer_only = Vec::new();
        let mut attacker_chars = Vec::new();
        if matches!(
            self.seat_kind("leader"),
            Some(cli_seats::CliKind::Gemini | cli_seats::CliKind::Antigravity)
        ) || self.cfg.members.iter().any(|m| {
            self.seat_kind(&cli_seats::member_seat(&m.nick))
                .is_some_and(cli_seats::writer_only)
        }) {
            self.send_notes(vec![self.writer_only_policy().into()]);
        }
        if self
            .seat_kind("leader")
            .is_some_and(|k| self.member_only(k))
        {
            self.send_notes(vec![cli_seats::codex::STAGE_POLICY.into()]);
        }
        let chars = self.reviewer_system_for().chars().count() + user.chars().count();
        let mut quote = Quote {
            title: "Blow it up: the members attack the Ultimate PRD, then the leader rules and rewrites"
                .into(),
            ..Quote::default()
        };
        let (mut attackers, mut skipped) = (Vec::new(), Vec::new());
        let mut unfit: Vec<FitRow> = Vec::new();
        let mut sat_out = Vec::new();
        for (index, member) in self.cfg.members.iter().enumerate() {
            if self.writer_skipped(member) {
                continue;
            }
            // A member whose PRD came from a fallback attacks with that same working model.
            let mut member = member.clone();
            member.model = self.swapped(&member.model);
            if let Some(model) = self.used.lock().ok().and_then(|u| u.get(&index).cloned()) {
                // The fallback that wrote the PRD may itself be too small: a fit swap applies to it too.
                member.model = self.swapped(&model);
            }
            let seat = cli_seats::member_seat(&member.nick);
            if let Err(refusal) = self.require_writer_only_openrouter(&seat, &member.model) {
                let QuoteErr::Seat(problems) = refusal else {
                    return Err(refusal);
                };
                if !skip_paid {
                    return Err(QuoteErr::Seat(problems));
                }
                // Its attack would be a paid call nobody allowed: the others go on.
                writer_only.extend(problems);
                let reason = WRITER_ONLY_ATTACK_SKIPPED.to_owned();
                sat_out.push((index, member.nick.clone(), reason.clone()));
                skipped.push((member.nick.clone(), reason));
                if estimate {
                    // An up-front estimate reports no skips, so the quote is told here.
                    let _ = self.tx.send(Ev::QuoteNote(vec![format!(
                        "{}: {WRITER_ONLY_ATTACK_SKIPPED} Pass allow_openrouter_fallback: true to include it.",
                        member.nick
                    )]));
                }
                continue;
            }
            if let Some(kind) = self.attack_seat_kind(&seat) {
                let info = catalog.priced(&member.model).ok();
                // What the paid cover is priced on.
                let mut cover = chars;
                if estimate && let Some(info) = info {
                    if !bound
                        && self.paid_cover()
                        && !self.fits(info, chars, MEMBER_FIT_OUTPUT_TOKENS)
                    {
                        unfit.push(FitRow {
                            who: format!("{} attack", member.nick),
                            model: member.model.clone(),
                            context: self.fit_context(info),
                        });
                        continue;
                    }
                    cover = self
                        .bound_rest(info, chars, MEMBER_FIT_OUTPUT_TOKENS)
                        .unwrap_or(chars);
                }
                let system = self.reviewer_system_for();
                let attack = prompts::cli_attack(self.mode(), idea, &seat_ultimate);
                let mut planned = self
                    .plan_seat_for(
                        &seat,
                        &member.model,
                        info,
                        &system,
                        &seat_user,
                        Some(Arc::new(attack.clone())),
                    )
                    .await;
                // An estimate only has stand-in texts, and the real PRD may be shorter and fit.
                // So it counts this attacker whenever even the shortest PRD would fit.
                if estimate
                    && kind == cli_seats::CliKind::Antigravity
                    && matches!(&planned, Err(QuoteErr::Seat(p))
                        if p.iter().all(|p| p.outcome == cli_seats::health::CliOutcome::TooBig))
                {
                    let shortest = self
                        .plan_seat_for(
                            &seat,
                            &member.model,
                            info,
                            &system,
                            &prompts::attack_user_message_for(self.mode(), idea, ""),
                            Some(Arc::new(prompts::cli_attack(self.mode(), idea, ""))),
                        )
                        .await;
                    if shortest.is_ok() {
                        planned = shortest;
                        let _ = self.tx.send(Ev::QuoteNote(vec![format!(
                            "{}: Antigravity sits out the attack if the real PRD is too large for its seat.",
                            member.nick
                        )]));
                    }
                }
                match planned {
                    Ok((plan, _)) => {
                        attacker_chars.push(cover);
                        attackers.push(AttackRun {
                            index,
                            member,
                            plan,
                        });
                    }
                    // Too large for the agy seat: it sits out rather than asking for money.
                    Err(QuoteErr::Seat(problems))
                        if kind == cli_seats::CliKind::Antigravity
                            && problems
                                .iter()
                                .all(|p| p.outcome == cli_seats::health::CliOutcome::TooBig) =>
                    {
                        let size = self.seat_size_for(
                            kind,
                            &system,
                            &seat_user,
                            openrouter::MAX_OUTPUT_TOKENS,
                            Some(&attack),
                            true,
                        );
                        let reason = format!(
                            "Antigravity sits out this attack: the prompt is too large for its seat ({}). Nothing was sent to it and it costs nothing.",
                            too_big_why(&size)
                        );
                        sat_out.push((index, member.nick.clone(), reason.clone()));
                        skipped.push((member.nick.clone(), reason));
                    }
                    Err(error) => return Err(error),
                }
                continue;
            }
            let mut chars = chars;
            // A seat moved here for this stage keeps the answer room its cover was quoted with.
            let reserve = if self.moved(&seat) {
                MEMBER_FIT_OUTPUT_TOKENS
            } else {
                FIT_OUTPUT_TOKENS
            };
            if bound && let Ok(info) = catalog.priced(&member.model) {
                // Too small to ever hold the prompt: that call is never sent.
                let Some(clamped) = self.bound_rest(info, chars, reserve) else {
                    continue;
                };
                chars = clamped;
            }
            if let Ok(info) = catalog.priced(&member.model)
                && !self.fits(info, chars, reserve)
            {
                unfit.push(FitRow {
                    who: format!("{} attack", member.nick),
                    model: member.model.clone(),
                    context: self.fit_context(info),
                });
                continue;
            }
            match catalog.priced(&member.model).and_then(|info| {
                if estimate {
                    self.dearest_plan(
                        info,
                        chars,
                        openrouter::MAX_OUTPUT_TOKENS,
                        money::MEMBER_EFFORT,
                    )
                } else {
                    self.plan_member(info, chars)
                }
            }) {
                Ok(plan) => {
                    quote.lines.push(QuoteLine {
                        label: format!("{} attack", member.nick),
                        model: member.model.clone(),
                        micros: plan.max_micros,
                    });
                    attacker_chars.push(chars);
                    attackers.push(AttackRun {
                        index,
                        member: member.clone(),
                        plan,
                    });
                }
                Err(reason) => {
                    let _ = self.tx.send(Ev::Attack(
                        index,
                        MemberEv::Failed {
                            reason: reason.clone(),
                            cost: Cost::default(),
                        },
                    ));
                    skipped.push((member.nick.clone(), reason));
                }
            }
        }
        // The leader reads every reviewer's list, each cut to a fixed size, so this is a bound.
        // The mode's real ruling prompt with no findings in it, then room for each list.
        let frame = prompts::ruling_user_message_for(self.mode(), idea, ultimate, &[])
            .chars()
            .count();
        // Never under the room this price always left for the frame.
        let known = idea.chars().count() + ultimate.chars().count();
        let leader_chars = system.chars().count()
            + frame.max(known + 1500)
            + (attackers.len() + unfit.len()) * (prompts::DEFECT_CAP_CHARS + 80);
        let leader_model = self.leader_model();
        let routed_leader = self.leader_seat_kind().is_some();
        let routed_plan = if routed_leader {
            // Findings do not exist yet: check known input now, then the whole
            // actual ruling prompt immediately before dispatch.
            let user = prompts::ruling_user_message_for(self.mode(), idea, &seat_ultimate, &[]);
            Some(
                self.plan_seat("leader", &leader_model, None, &system, &user)
                    .await?
                    .0,
            )
        } else {
            None
        };
        let leader_info = if routed_leader {
            catalog.priced(&leader_model).ok()
        } else {
            Some(catalog.priced(&leader_model)?)
        };
        let leader_chars = if bound && !routed_leader {
            let leader_info = leader_info.ok_or_else(|| {
                format!("{leader_model} is not in OpenRouter's model list, so its price is unknown and no call was made.")
            })?;
            self.bound_rest(leader_info, leader_chars, FIT_OUTPUT_TOKENS)
                .ok_or_else(|| {
                    format!("{leader_model} has no room for a ruling prompt, so nothing was sent.")
                })?
        } else {
            leader_chars
        };
        if !routed_leader
            && leader_info.is_some_and(|i| !self.fits(i, leader_chars, FIT_OUTPUT_TOKENS))
        {
            let leader_info = leader_info.unwrap();
            unfit.push(FitRow {
                who: "Squad Leader".into(),
                model: leader_model.clone(),
                context: self.fit_context(leader_info),
            });
        }
        if routed_leader
            && estimate
            && !bound
            && self.paid_cover()
            && let Some(info) = leader_info
            && !self.fits(info, leader_chars, FIT_OUTPUT_TOKENS)
        {
            unfit.push(FitRow {
                who: "Squad Leader".into(),
                model: leader_model.clone(),
                context: self.fit_context(info),
            });
        }
        if !unfit.is_empty() {
            return Err(QuoteErr::Fit(Box::new(self.fit_report(
                Kind::Blow,
                &catalog,
                unfit,
                chars.max(leader_chars),
            ))));
        }
        // The paid cover for a routed ruling is sized like a paid ruling.
        let leader_chars = match leader_info {
            Some(info) if routed_leader && estimate => self
                .bound_rest(info, leader_chars, FIT_OUTPUT_TOKENS)
                .unwrap_or(leader_chars),
            _ => leader_chars,
        };
        if attackers.len() < 2 {
            if !writer_only.is_empty() {
                return Err(QuoteErr::Seat(writer_only));
            }
            return Err(std::iter::once(
                "Blow it up needs at least two members that can be priced, so nothing was sent.",
            )
            .chain(sat_out.iter().map(|(_, _, why)| why.as_str()))
            .collect::<Vec<_>>()
            .join(" ")
            .into());
        }
        let leader = match routed_plan {
            Some(p) => p,
            None => {
                let info = leader_info.ok_or_else(|| {
                    format!("{leader_model} is not in OpenRouter's model list, so its price is unknown and no call was made.")
                })?;
                if estimate {
                    self.dearest_plan(
                        info,
                        leader_chars,
                        openrouter::MAX_OUTPUT_TOKENS,
                        money::LEADER_EFFORT,
                    )?
                } else {
                    self.plan_leader(info, leader_chars)?
                }
            }
        };
        {
            let mut readers: Vec<(&ModelInfo, Micros, u64)> = attackers
                .iter()
                .filter_map(|a| {
                    Some((
                        catalog.priced(&a.member.model).ok()?,
                        a.plan.max_micros,
                        money::TYPICAL_ATTACK_OUT,
                    ))
                })
                .collect();
            if let Some(info) = leader_info {
                readers.push((info, leader.max_micros, money::TYPICAL_RULING_OUT));
            }
            let base =
                attackers.iter().map(|a| a.plan.max_micros).sum::<Micros>() + leader.max_micros;
            self.send_notes(self.cache_notes(&readers, base, chars.max(leader_chars)));
        }
        if leader.cli.is_none() {
            quote.lines.push(QuoteLine {
                label: "Squad Leader ruling + v2".into(),
                model: leader_model.clone(),
                micros: leader.max_micros,
            });
        }
        let own_only = attackers
            .iter()
            .filter(|a| self.moved(&cli_seats::member_seat(&a.member.nick)))
            .count();
        quote.extra = self.extra_line(
            &catalog,
            &attackers.iter().map(|a| a.plan.clone()).collect::<Vec<_>>(),
            chars,
            true,
            false,
            own_only,
        );
        if leader.cli.is_none() {
            // The leader's ruling is tried up to ATTEMPTS times, each holding its full ceiling.
            let leader_retries = leader.max_micros * (ATTEMPTS as u64 - 1);
            quote.extra = Some(match quote.extra.take() {
                Some(mut line) => {
                    line.micros += leader_retries;
                    line.label
                        .push_str("; the Squad Leader's ruling may also retry");
                    line
                }
                None => QuoteLine {
                    label: "If the Squad Leader fails: up to 3 tries, same model".into(),
                    model: String::new(),
                    micros: leader_retries,
                },
            });
        }
        for (a, chars) in attackers.iter().zip(attacker_chars) {
            self.add_seat_fallback(
                &mut quote,
                &catalog,
                &a.plan,
                &a.member.model,
                chars,
                estimate,
            )?;
        }
        let before = quote.extra.as_ref().map_or(0, |line| line.micros);
        // The ruling prompt is only known once the attacks are in: always a ceiling.
        self.add_seat_fallback(
            &mut quote,
            &catalog,
            &leader,
            &leader_model,
            leader_chars,
            true,
        )?;
        let ruling_cover = quote.extra.as_ref().map_or(0, |line| line.micros) - before;
        let mut entries: Vec<_> = attackers
            .iter()
            .map(|a| {
                (
                    a.member.nick.as_str(),
                    a.member.model.as_str(),
                    &a.plan,
                    money::TYPICAL_ATTACK_OUT,
                    chars,
                )
            })
            .collect();
        entries.push((
            "leader",
            &leader_model,
            &leader,
            money::TYPICAL_RULING_OUT,
            leader_chars,
        ));
        self.stage_baseline(Kind::Blow, &catalog, &entries).await;
        let total = quote.base_total();
        Ok((
            quote,
            skipped,
            PendingBlow {
                idea: idea.to_owned(),
                ultimate: ultimate.to_owned(),
                attackers,
                sat_out,
                leader,
                ruling_cover,
                total,
            },
        ))
    }

    /// One member reads the Ultimate PRD and lists its defects. Like writing a PRD, a failed
    /// call is tried 3 times and then on each fallback model.
    async fn run_attack(
        self: Arc<Self>,
        run: AttackRun,
        system: String,
        user: String,
    ) -> (AttackRun, Result<String, String>) {
        let index = run.index;
        let send = |ev: MemberEv| {
            let _ = self.tx.send(Ev::Attack(index, ev));
        };
        send(MemberEv::Running);
        let chars = system.chars().count() + user.chars().count();
        let mut steps = vec![Step {
            model: run.plan.model.clone(),
            plan: run.plan.clone(),
        }];
        if run.plan.cli.is_none() {
            // A seat moved here for this stage may use only its own model, as quoted.
            if !self.moved(&cli_seats::member_seat(&run.member.nick)) {
                steps.extend(self.fallback_steps_for(chars, true).await);
            }
        } else if let Ok(catalog) = self.catalog().await {
            match self.seat_paid_steps(&catalog, &run.plan, &run.member.model, chars) {
                Ok(paid) => steps.extend(paid),
                Err(reason) => {
                    self.release(run.plan.max_micros);
                    return (run, Err(reason));
                }
            }
        }
        let chain = self
            .run_chain(
                &steps,
                Some(system.clone()),
                user.clone(),
                true,
                "Attack on the Ultimate PRD",
                |delta| {
                    send_delta(
                        &delta,
                        |t| send(MemberEv::Text(t)),
                        |t| send(MemberEv::Think(t)),
                    );
                },
                |info| {
                    send(MemberEv::Prompt {
                        label: info.label,
                        model: info.model,
                        system: Some(system.clone()),
                        user: info.cli_user.unwrap_or_else(|| user.clone()),
                    });
                },
                |note| send(MemberEv::Retrying(note)),
            )
            .await;
        let cost = chain.cost;
        let outcome = match chain.result {
            Ok((completion, _)) => {
                let text = completion.text.trim().to_owned();
                let warning = completion.truncated().then(|| {
                    "The model hit its output limit, so this list may be cut off.".to_owned()
                });
                send(MemberEv::Done {
                    text: text.clone(),
                    warning,
                    cost,
                });
                Ok(text)
            }
            Err(reason) => {
                send(MemberEv::Failed {
                    reason: reason.clone(),
                    cost,
                });
                Err(reason)
            }
        };
        (run, outcome)
    }

    async fn run_blow(self: Arc<Self>, prepared: PendingBlow, folder: OutputDir) {
        let PendingBlow {
            idea,
            ultimate,
            attackers,
            sat_out,
            leader,
            ruling_cover,
            ..
        } = prepared;
        let mode = self.mode();
        let system = self.system_for();
        let user = prompts::attack_user_message_for(mode, &idea, &ultimate);
        let reviewer_system = self.reviewer_system_for();
        let ctx = self.ctx();
        for (index, _, reason) in &sat_out {
            let _ = self
                .tx
                .send(Ev::Attack(*index, MemberEv::SatOut(reason.clone())));
        }
        let handles: Vec<_> = attackers
            .into_iter()
            .map(|run| {
                let (s, system, user) = (self.clone(), reviewer_system.clone(), user.clone());
                tokio::spawn(async move { s.run_attack(run, system, user).await })
            })
            .collect();
        let mut answered: Vec<(String, String, String)> = Vec::new();
        let mut unanswered: Vec<(String, String)> = Vec::new();
        for handle in handles {
            if let Ok((run, outcome)) = handle.await {
                match outcome {
                    Ok(text) => answered.push((run.member.nick, run.member.model, text)),
                    Err(reason) => unanswered.push((run.member.nick, reason)),
                }
            }
        }
        // Letters go to the answers in a random order, so a letter says nothing about who wrote it.
        answered.shuffle(&mut rand::rng());
        let reviewers: Vec<Reviewer> = answered
            .into_iter()
            .enumerate()
            .map(|(i, (nick, model, text))| {
                let letter = prompts::reviewer_letter(i);
                let checked = prompts::check_findings_with(
                    letter,
                    &text,
                    &ultimate,
                    ctx.as_ref().map(|c| c.pack.as_ref()),
                );
                Reviewer {
                    letter,
                    nick,
                    model,
                    text: checked.kept,
                    kept_count: checked.kept_count,
                    dropped: checked.dropped,
                }
            })
            .collect();
        let send = |ev: RuleEv| {
            let _ = self.tx.send(Ev::Rule(ev));
        };
        let save_findings =
            |outcome: &str, rulings: Option<&str>, raw: Option<&str>, patched: &str| {
                let text = findings_text(
                    &idea,
                    &reviewers,
                    (&unanswered, &sat_out),
                    outcome,
                    rulings,
                    raw,
                    patched,
                );
                let path = folder.blow_file();
                let record_path = crate::files::sat_out_record(&path);
                // An earlier round's record must not outlive a failed save of this one's.
                let _ = std::fs::remove_file(&record_path);
                let saved = folder.save(&path, &text).is_ok();
                let record: std::collections::BTreeMap<&str, &str> = sat_out
                    .iter()
                    .map(|(_, nick, reason)| (nick.as_str(), reason.as_str()))
                    .collect();
                if let Ok(json) = serde_json::to_string(&record) {
                    let _ = folder.save(&record_path, &json);
                }
                Findings {
                    text,
                    path: saved.then_some(path),
                }
            };
        if reviewers.len() < 2 {
            self.release(leader.max_micros);
            let reason = format!(
                "Only {} member(s) answered the attack; the leader needs at least 2. The ruling was not sent.",
                reviewers.len()
            );
            let findings = save_findings(&reason, None, None, "");
            send(RuleEv::Failed {
                reason,
                cost: Cost::default(),
                findings: Some(findings),
            });
            return;
        }
        if reviewers.iter().all(|r| r.kept_count == 0) {
            self.release(leader.max_micros);
            let reason = "No finding survived the quote check (its quote in the PRD, and the code pack where it applies), so all were dropped. The ruling was not sent.".to_owned();
            let findings = save_findings(&reason, None, None, "");
            send(RuleEv::Failed {
                reason,
                cost: Cost::default(),
                findings: Some(findings),
            });
            return;
        }
        let defects: Vec<String> = reviewers
            .iter()
            .map(|r| prompts::cap_defects(&r.text))
            .collect();
        let refs: Vec<&str> = defects.iter().map(String::as_str).collect();
        let user = prompts::ruling_user_message_for(mode, &idea, &ultimate, &refs);
        send(RuleEv::Running);
        let mut steps = vec![Step {
            model: leader.model.clone(),
            plan: leader.clone(),
        }];
        // Said only if the ruling then fails: why no paid cover followed.
        let mut unsent = None;
        if let Ok(catalog) = self.catalog().await {
            match self.seat_paid_steps(
                &catalog,
                &leader,
                &self.leader_model(),
                system.chars().count() + user.chars().count(),
            ) {
                Ok(paid) => {
                    // The approved price (and the caller's limit) covers this much; a dearer
                    // cover is never sent.
                    let cost: Micros = paid
                        .iter()
                        .map(|s| s.plan.max_micros * ATTEMPTS as u64)
                        .sum();
                    if cost <= ruling_cover {
                        steps.extend(paid);
                    } else {
                        unsent = Some(format!(
                            "{RULING_COVER_NOT_SENT} it now prices at up to {}, more than the {} approved.",
                            money::fmt_usd(cost),
                            money::fmt_usd(ruling_cover)
                        ));
                    }
                }
                Err(reason) => {
                    self.release(leader.max_micros);
                    send(RuleEv::Failed {
                        reason,
                        cost: Cost::default(),
                        findings: None,
                    });
                    return;
                }
            }
        }
        let chain = self
            .run_chain(
                &steps,
                Some(system.clone()),
                user.clone(),
                true,
                "Ruling and rewrite",
                |delta| {
                    send_delta(
                        &delta,
                        |t| send(RuleEv::Text(t)),
                        |t| send(RuleEv::Think(t)),
                    );
                },
                |info| {
                    send(RuleEv::Prompt {
                        label: info.label,
                        model: info.model,
                        system: Some(system.clone()),
                        user: info.cli_user.unwrap_or_else(|| user.clone()),
                    });
                },
                |note| send(RuleEv::Retrying(note)),
            )
            .await;
        let cost = chain.cost;
        let completion = match chain.result {
            Ok((completion, _)) => completion,
            Err(reason) => {
                // The recovery screens show the seat's problem, so the note must be in it.
                let reason = match unsent {
                    Some(note) => format!(
                        "{reason}\n{note}\nNext: price Blow it up again to approve the new cover."
                    ),
                    None => reason,
                };
                self.failed_seat(
                    &leader,
                    Kind::Blow,
                    (chain.cli, chain.out_of_credits),
                    &reason,
                );
                let findings = save_findings(
                    &format!("The leader's call failed ({reason}). Ultimate v1 stays."),
                    None,
                    None,
                    "",
                );
                send(RuleEv::Failed {
                    reason,
                    cost,
                    findings: Some(findings),
                });
                return;
            }
        };
        let answer = completion.text.trim().to_owned();
        let mut warning = None;
        let mut rulings_text = String::new();
        let mut v2: Option<(String, PathBuf)> = None;
        let mut kept_v1: Option<String> = None;
        let mut patched = String::new();
        match prompts::parse_ruling_for(mode, &ultimate, &answer) {
            Err(why) => kept_v1 = Some(why),
            Ok((rulings, changed)) => {
                let ids: Vec<String> = reviewers
                    .iter()
                    .flat_map(|r| prompts::defect_ids(r.letter, &r.text))
                    .collect();
                let unruled = prompts::unruled_ids(&rulings, &ids);
                if !unruled.is_empty() {
                    let names: Vec<&str> = unruled.iter().map(|s| s.as_str()).collect();
                    warning = Some(format!(
                        "The rulings do not mention {} defect(s): {}.",
                        names.len(),
                        names.join(", ")
                    ));
                }
                rulings_text = rulings;
                if completion.truncated() {
                    kept_v1 =
                        Some("The leader hit its output limit, so v2 may be cut off.".to_owned());
                } else {
                    let mut spliced = prompts::splice_sections_for(mode, &ultimate, &changed);
                    patched = patch_report(&spliced);
                    if mode.is_code() {
                        spliced.text = self.qualify("Ultimate v2", spliced.text);
                        if let Ok(n) = self.citations.lock()
                            && let Some(last) = n.last()
                        {
                            patched.push_str(&format!("{last}\n"));
                        }
                    }
                    if spliced.replaced.is_empty() {
                        kept_v1 = Some("No changed section could be applied to v1.".to_owned());
                    } else if let Err(why) = prompts::guard_v2_for(mode, &ultimate, &spliced.text) {
                        kept_v1 = Some(why);
                    } else {
                        let path = folder.ultimate_v2_file();
                        if folder.save(&path, &spliced.text).is_ok() {
                            if mode.is_code() {
                                // The final file always holds the newest accepted version.
                                let _ = folder.save(&folder.final_file(), &spliced.text);
                            }
                            v2 = Some((spliced.text, path));
                        } else {
                            kept_v1 = Some("Squad could not save v2 to disk.".to_owned());
                        }
                    }
                }
            }
        }
        let outcome = match (&v2, &kept_v1) {
            (Some((_, path)), _) => format!(
                "Ultimate v2 saved as {}. v1 was not touched.",
                path.file_name().and_then(|n| n.to_str()).unwrap_or("v2")
            ),
            (None, Some(why)) => format!("Ultimate v1 stays the Ultimate PRD. {why}"),
            (None, None) => String::new(),
        };
        let findings = save_findings(
            &outcome,
            (!rulings_text.is_empty()).then_some(rulings_text.as_str()),
            rulings_text.is_empty().then_some(answer.as_str()),
            &patched,
        );
        send(RuleEv::Done {
            rulings: rulings_text,
            v2,
            kept_v1,
            warning,
            cost,
            findings,
        });
    }
}

fn patch_report(spliced: &prompts::Spliced) -> String {
    let mut text = String::new();
    for (n, before, after) in &spliced.replaced {
        text.push_str(&format!(
            "- Section {n} replaced: {before} words before, {after} after.\n"
        ));
    }
    for why in &spliced.skipped {
        text.push_str(&format!("- {why}\n"));
    }
    text
}

/// Which of the sizes in [`SeatSize`] kept a prompt from being sent.
fn too_big_why(size: &seats::SeatSize) -> String {
    if size.est_tokens > size.limit_tokens {
        format!(
            "about {} prompt tokens, limit {}",
            size.est_tokens, size.limit_tokens
        )
    } else if size.bytes > size.cap_bytes {
        format!("{} bytes, byte limit {}", size.bytes, size.cap_bytes)
    } else {
        "it is as large as a prompt that already overflowed it".to_owned()
    }
}

/// The members with no findings: (nick, reason) unanswered, (index, nick, reason) sat out.
type Absent<'a> = (&'a [(String, String)], &'a [(usize, String, String)]);

/// `<idea>-blow-it-up.md`: every reviewer's defects, then the leader's rulings.
fn findings_text(
    idea: &str,
    reviewers: &[Reviewer],
    (unanswered, sat_out): Absent,
    outcome: &str,
    rulings: Option<&str>,
    raw: Option<&str>,
    patched: &str,
) -> String {
    let first = idea
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim();
    let mut text = format!(
        "# Blow it up: {first}\n\n{outcome}\n\n## Findings that quote the PRD, by reviewer\n"
    );
    for r in reviewers {
        text.push_str(&format!(
            "\n### Reviewer {} ({}, {})\n\nFinding IDs are {}-D1, {}-D2, and so on.\n\n{}\n",
            r.letter,
            r.nick,
            r.model,
            r.letter,
            r.letter,
            r.text.trim()
        ));
    }
    text.push_str("\n## Dropped: quote not found in the PRD\n");
    for r in reviewers {
        text.push_str(&format!("\n### Reviewer {} ({})\n\n", r.letter, r.nick));
        if r.dropped.is_empty() {
            text.push_str("Nothing dropped.\n");
        }
        for (id, title, reason) in &r.dropped {
            text.push_str(&format!("- {id} {title}: {reason}\n"));
        }
    }
    for (nick, reason) in unanswered {
        text.push_str(&format!("\n### {nick}: did not answer\n\n{reason}\n"));
    }
    for (_, nick, reason) in sat_out {
        text.push_str(&format!("\n### {nick}: sat out\n\n{reason}\n"));
    }
    if let Some(rulings) = rulings {
        text.push_str(&format!(
            "{}\n{}\n",
            crate::files::LEADER_RULINGS,
            rulings.trim()
        ));
        if !patched.is_empty() {
            text.push_str(&format!("\n## Sections replaced in v1\n\n{patched}"));
        }
    } else if let Some(raw) = raw {
        text.push_str(&format!(
            "{}\n{}\n",
            crate::files::LEADER_UNREAD,
            raw.trim()
        ));
    }
    text
}

/// Pass on whichever halves of a network read have text in them.
pub(crate) fn send_delta(delta: &Delta, text: impl FnOnce(String), think: impl FnOnce(String)) {
    if !delta.reasoning.is_empty() {
        think(delta.reasoning.clone());
    }
    if !delta.text.is_empty() {
        text(delta.text.clone());
    }
}

/// "Four PRDs", "Six PRDs", "One PRD": the real member count in words.
fn count_phrase(n: usize) -> String {
    const WORDS: [&str; 13] = [
        "Zero", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten",
        "Eleven", "Twelve",
    ];
    let word = WORDS
        .get(n)
        .map_or_else(|| n.to_string(), |w| (*w).to_owned());
    format!("{word} {}", if n == 1 { "PRD" } else { "PRDs" })
}

fn list(numbers: &[usize]) -> String {
    numbers
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}
fn join_warning(existing: Option<String>, more: String) -> String {
    match existing {
        Some(text) => format!("{text} {more}"),
        None => more,
    }
}

/// For each model in a chain, whether it is the first of its name: a repeat is not a fallback.
fn distinct_models<'a>(models: impl Iterator<Item = &'a str>) -> Vec<bool> {
    let mut seen = std::collections::HashSet::new();
    models.map(|m| seen.insert(m)).collect()
}

/// One citation-fixer line per PRD: a retry replaces its earlier note instead of adding another.
fn record_citation(notes: &mut Vec<String>, who: &str, rewritten: usize, ambiguous: &[String]) {
    let prefix = format!("- {who}:");
    notes.retain(|n| !n.starts_with(&prefix));
    notes.push(format!(
        "- {who}: {rewritten} citation(s) given a full path, {} ambiguous left as written{}",
        ambiguous.len(),
        if ambiguous.is_empty() {
            String::new()
        } else {
            format!(" ({})", ambiguous.join(", "))
        }
    ));
}

#[cfg(test)]
mod citation_note_tests {
    use super::record_citation;

    #[test]
    fn a_retry_replaces_its_note_and_a_new_run_starts_clean() {
        let mut notes = Vec::new();
        record_citation(&mut notes, "Ada", 1, &[]);
        record_citation(&mut notes, "Bob", 0, &["x.rs".to_owned()]);
        record_citation(&mut notes, "Ada", 3, &[]);
        assert_eq!(notes.len(), 2);
        assert!(notes[1].starts_with("- Ada: 3 "));
        // The writers stage and forget_code clear the list; the second run has only its own lines.
        notes.clear();
        record_citation(&mut notes, "Ada", 2, &[]);
        assert_eq!(notes.len(), 1);
        assert!(notes[0].contains("2 citation(s)"));
    }
}

#[cfg(test)]
mod fit_and_chain_tests {
    use super::*;

    fn model(max_completion: Option<u64>) -> ModelInfo {
        ModelInfo {
            id: "v/m".into(),
            context_length: 200_000,
            max_completion,
            prompt: 0.000_001,
            completion: 0.000_004,
            reasoning: None,
            request: 0.0,
            supports_reasoning: false,
            cache_read: None,
            cache_write: None,
            cache_write_1h: None,
            overrides: Vec::new(),
            vision: false,
            image: 0.0,
        }
    }

    #[test]
    fn the_answer_allowance_is_the_stage_minimum_unless_the_model_caps_lower() {
        assert_eq!(allowance(&model(Some(64_000)), FIT_OUTPUT_TOKENS), 32_000);
        assert_eq!(allowance(&model(None), FIT_OUTPUT_TOKENS), 32_000);
        assert_eq!(allowance(&model(Some(8_000)), FIT_OUTPUT_TOKENS), 8_000);
        assert_eq!(
            allowance(&model(Some(64_000)), MEMBER_FIT_OUTPUT_TOKENS),
            16_000
        );
        const { assert!(MEMBER_FIT_OUTPUT_TOKENS < FIT_OUTPUT_TOKENS) };
    }

    #[test]
    fn a_fallback_equal_to_an_earlier_model_is_dropped() {
        let keep = distinct_models(["a", "b", "a", "c", "b"].into_iter());
        assert_eq!(keep, [true, true, false, true, false]);
    }
}

#[cfg(test)]
mod retry_policy_tests {
    use super::retry_cannot_help;

    #[test]
    fn client_errors_that_cannot_change_are_not_retried() {
        for status in [400, 401, 403, 404, 422] {
            assert!(retry_cannot_help(Some(status)), "{status}");
        }
    }

    #[test]
    fn rate_limits_server_errors_timeouts_and_unknowns_keep_their_retries() {
        for status in [402, 408, 429, 500, 502, 503, 529] {
            assert!(!retry_cannot_help(Some(status)), "{status}");
        }
        assert!(!retry_cannot_help(None), "a dropped connection is retried");
    }
}
