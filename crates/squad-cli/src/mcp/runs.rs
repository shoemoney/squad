//! A run in flight: its state, its progress log, and the tasks that drive the engine through the
//! phases (writers, combine, Blow it up; or the debate turns, ruling and summary).
use super::types::FitChoice;
use crate::{
    cli_seats::{FailurePolicy, health::CliOutcome},
    config::Config,
    debate::{
        rules::{self, Side, Turn},
        runner::{DebateCmd, DebateEv, Decision, SummaryJob, TurnEv},
    },
    engine::{self, Cmd, CombineEv, Ev, Kind, MemberEv, PackInfo, RuleEv, SeatCommand},
    files,
    modes::Mode,
    money::{self, Cost, Micros, SharedLedger},
};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::{
    mpsc::{UnboundedReceiver, UnboundedSender},
    watch,
};

pub fn usd(micros: Micros) -> f64 {
    micros as f64 / 1e6
}

pub fn now() -> String {
    chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Running,
    Completed,
    Failed,
    Cancelled,
}
impl Status {
    pub fn word(self) -> &'static str {
        match self {
            Status::Running => "running",
            Status::Completed => "completed",
            Status::Failed => "failed",
            Status::Cancelled => "cancelled",
        }
    }
}

#[derive(Clone, Debug)]
pub struct LogLine {
    pub n: usize,
    pub at: String,
    pub phase: String,
    pub message: String,
}

#[derive(Clone, Debug)]
pub struct Lane {
    pub nick: String,
    pub model: String,
    pub state: String,
    /// Why a skipped model was left out.
    pub reason: Option<String>,
}

impl Lane {
    fn json(&self) -> Value {
        let mut lane = json!({"nick": self.nick, "model": self.model, "state": self.state});
        if let Some(reason) = &self.reason {
            lane["reason"] = json!(reason);
        }
        lane
    }
}

struct Inner {
    status: Status,
    phase: String,
    log: Vec<LogLine>,
    writers: Vec<Lane>,
    attackers: Vec<Lane>,
    turns: (usize, usize),
    spent: Micros,
    folder: Option<PathBuf>,
    result: Option<Value>,
    error: Option<String>,
    warnings: Vec<String>,
    /// Words of the live answer since the last progress line.
    words: usize,
    mid_word: bool,
    finished: Option<String>,
}

/// One MCP run, shared by the task that drives it and every status, result and cancel call.
pub struct RunHandle {
    pub id: String,
    pub tool: &'static str,
    pub started: String,
    pub max_micros: Option<Micros>,
    pub worst_micros: Micros,
    inner: Mutex<Inner>,
    tick: watch::Sender<u64>,
    cancel: watch::Sender<bool>,
}

impl std::fmt::Debug for RunHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RunHandle({})", self.id)
    }
}

impl RunHandle {
    pub fn new(
        id: String,
        tool: &'static str,
        max_micros: Option<Micros>,
        worst_micros: Micros,
        writers: Vec<Lane>,
    ) -> Arc<Self> {
        Arc::new(Self {
            id,
            tool,
            started: now(),
            max_micros,
            worst_micros,
            inner: Mutex::new(Inner {
                status: Status::Running,
                phase: "starting".into(),
                log: Vec::new(),
                writers,
                attackers: Vec::new(),
                turns: (0, 0),
                spent: 0,
                folder: None,
                result: None,
                error: None,
                warnings: Vec::new(),
                words: 0,
                mid_word: false,
                finished: None,
            }),
            tick: watch::channel(0).0,
            cancel: watch::channel(false).0,
        })
    }
    /// Change the run and wake whoever is waiting on it.
    fn with<T>(&self, f: impl FnOnce(&mut Inner) -> T) -> T {
        let out = self.quietly(f);
        self.tick.send_modify(|n| *n += 1);
        out
    }
    /// Read the run (or count live words) without waking anyone: a waiter reads it in its loop,
    /// so a read that woke waiters would keep them spinning.
    fn quietly<T>(&self, f: impl FnOnce(&mut Inner) -> T) -> T {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        f(&mut guard)
    }
    /// Count the words of the leader's live answer, so a long stage is seen to move.
    fn heard(&self, text: &str) {
        self.quietly(|i| {
            for c in text.chars() {
                let letter = !c.is_whitespace();
                i.words += usize::from(letter && !i.mid_word);
                i.mid_word = letter;
            }
        });
    }
    pub fn progress_count(&self) -> usize {
        self.quietly(|i| i.log.len())
    }
    pub fn note(&self, phase: &str, message: impl Into<String>) {
        let message = message.into();
        self.with(|i| {
            i.phase = phase.to_owned();
            (i.words, i.mid_word) = (0, false);
            let n = i.log.len() + 1;
            i.log.push(LogLine {
                n,
                at: now(),
                phase: phase.to_owned(),
                message,
            });
        });
    }
    fn warn(&self, text: impl Into<String>) {
        let text = text.into();
        self.with(|i| {
            if !i.warnings.contains(&text) {
                i.warnings.push(text);
            }
        });
    }
    fn lane(&self, attack: bool, index: usize, state: &str) {
        self.with(|i| {
            let lanes = if attack {
                &mut i.attackers
            } else {
                &mut i.writers
            };
            if let Some(lane) = lanes.get_mut(index) {
                lane.state = state.to_owned();
            }
        });
    }
    /// An attacker that was left out: not a failure, and the reason stays with its lane.
    fn skip_attacker(&self, index: usize, reason: &str) {
        self.with(|i| {
            if let Some(lane) = i.attackers.get_mut(index) {
                lane.state = "skipped".into();
                lane.reason = Some(reason.to_owned());
            }
        });
    }
    fn add_spent(&self, micros: Micros) {
        self.with(|i| i.spent += micros);
    }
    pub fn spent(&self) -> Micros {
        self.quietly(|i| i.spent)
    }
    fn set_folder(&self, folder: PathBuf) {
        self.with(|i| i.folder = Some(folder));
    }
    pub fn status(&self) -> Status {
        self.quietly(|i| i.status)
    }
    pub fn is_terminal(&self) -> bool {
        self.status() != Status::Running
    }
    pub fn finish(&self, status: Status, result: Value, error: Option<String>) {
        self.with(|i| {
            i.status = status;
            i.result = Some(result);
            i.error = error;
            i.finished = Some(now());
            (i.words, i.mid_word) = (0, false);
            i.phase = status.word().to_owned();
        });
    }
    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.tick.subscribe()
    }
    pub fn cancel_rx(&self) -> watch::Receiver<bool> {
        self.cancel.subscribe()
    }
    pub fn request_cancel(&self) {
        let _ = self.cancel.send(true);
    }
    pub fn cancel_requested(&self) -> bool {
        *self.cancel.borrow()
    }
    /// Log lines after the first `seen`, and whether the run is over.
    pub fn log_since(&self, seen: usize) -> (Vec<LogLine>, bool) {
        self.quietly(|i| {
            (
                i.log.iter().skip(seen).cloned().collect(),
                i.status != Status::Running,
            )
        })
    }
    pub fn result_value(&self) -> Option<Value> {
        self.quietly(|i| i.result.clone())
    }
    fn attacker_lanes(&self) -> Vec<Value> {
        self.quietly(|i| i.attackers.iter().map(Lane::json).collect())
    }
    pub fn status_json(&self, max_micros_note: bool) -> Value {
        let _ = max_micros_note;
        let requested = self.cancel_requested();
        self.quietly(|i| {
            // From the moment a cancel is accepted until the drain ends, never report "running".
            let cancelling = requested && i.status == Status::Running;
            let tail: Vec<Value> = i
                .log
                .iter()
                .rev()
                // The last few lines: every line also goes out as a progress notification.
                .take(6)
                .rev()
                .map(|l| json!({"n": l.n, "at": l.at, "phase": l.phase, "message": l.message}))
                .collect();
            let next = if i.status == Status::Running {
                "Call squad_run_status again with this runId and wait_seconds (240 in Claude Code; 50 where the client cuts calls after a minute, as Codex does by default). It answers as soon as the run ends. (recommended)".to_owned()
            } else {
                format!("Call squad_run_result with run_id \"{}\". (recommended)", self.id)
            };
            let mut status = json!({
                "runId": self.id,
                "tool": self.tool,
                "status": if cancelling { "cancelling" } else { i.status.word() },
                "phase": if cancelling { "cancelling" } else { i.phase.as_str() },
                "startedAt": self.started,
                "finishedAt": i.finished,
                "writers": i.writers.iter().map(Lane::json).collect::<Vec<_>>(),
                "attackers": i.attackers.iter().map(Lane::json).collect::<Vec<_>>(),
                "debateTurns": {"done": i.turns.0, "of": i.turns.1},
                "spentUsd": usd(i.spent),
                "maxUsd": self.max_micros.map(usd),
                "worstCaseUsd": usd(self.worst_micros),
                "folder": i.folder.as_ref().map(|p| p.display().to_string()),
                "warnings": i.warnings,
                "error": i.error,
                "recentProgress": tail,
                "progressCount": i.log.len(),
                "next": next,
            });
            if i.status == Status::Running && i.words > 0 {
                status["live"] = json!(format!(
                    "The Squad Leader has written about {} words so far.",
                    i.words
                ));
            }
            status
        })
    }
}

/// One engine and its channels.
pub struct Session {
    pub cmd: UnboundedSender<Cmd>,
    pub ev: UnboundedReceiver<Ev>,
    /// The longest silence before the engine counts as stopped; see [`idle_limit`].
    idle: Duration,
}
pub enum Wait {
    Got(Ev),
    Cancelled,
    Closed,
}
/// The longest an engine may go without a single event (a streaming call sends many; the
/// engine's own idle limit is five minutes) before the run is failed.
const RECV_IDLE: Duration = Duration::from_secs(600);
/// Added to a plan seat's time limit for its start, checks and clean-up.
const SEAT_MARGIN: Duration = Duration::from_secs(120);

/// A plan seat can print nothing until its whole answer is done, so with seats on the engine may
/// be silent for as long as one seat is allowed to run.
fn idle_limit(cfg: &Config) -> Duration {
    if cfg.cli.off || cfg.seats.is_empty() {
        RECV_IDLE
    } else {
        RECV_IDLE.max(cfg.cli.timeout + SEAT_MARGIN)
    }
}

impl Session {
    pub fn spawn(
        cfg: Config,
        cwd: PathBuf,
        ledger: SharedLedger,
        tuning: engine::Tuning,
    ) -> Result<Self, String> {
        let idle = idle_limit(&cfg);
        let (cmd, ev) = engine::spawn_tuned(cfg, cwd, ledger, tuning)?;
        Ok(Self { cmd, ev, idle })
    }
    pub fn send(&self, cmd: Cmd) {
        let _ = self.cmd.send(cmd);
    }
    pub fn debate(&self, cmd: DebateCmd) {
        let _ = self.cmd.send(Cmd::Debate(cmd));
    }
    /// The next event; the debate engine's stamped events are unwrapped.
    pub async fn recv(&mut self, cancel: &mut watch::Receiver<bool>) -> Wait {
        if *cancel.borrow() {
            return Wait::Cancelled;
        }
        tokio::select! {
            ev = tokio::time::timeout(self.idle, self.ev.recv()) => match ev {
                Ok(Some(Ev::Debate(DebateEv::For(_, inner)))) => Wait::Got(Ev::Debate(*inner)),
                Ok(Some(ev)) => Wait::Got(ev),
                // No event for longer than anything running may stay silent: the engine is
                // stuck, so free the slot.
                Ok(None) | Err(_) => Wait::Closed,
            },
            _ = cancel.wait_for(|c| *c) => Wait::Cancelled,
        }
    }
    /// The next event, for the quoting stage (no cancel; a long silence is an error).
    pub async fn next(&mut self) -> Result<Ev, String> {
        match tokio::time::timeout(Duration::from_secs(180), self.ev.recv()).await {
            Ok(Some(Ev::Debate(DebateEv::For(_, inner)))) => Ok(Ev::Debate(*inner)),
            Ok(Some(ev)) => Ok(ev),
            Ok(None) => Err("The engine stopped unexpectedly.".to_owned()),
            Err(_) => Err("Timed out waiting for the engine while pricing.".to_owned()),
        }
    }
}

pub enum Stop {
    Cancelled,
    Failed(String),
}
impl From<String> for Stop {
    fn from(message: String) -> Self {
        Stop::Failed(message)
    }
}

/// What a plan or review run needs after it was priced and approved.
pub struct PrdDrive {
    pub cfg: Config,
    pub mode: Mode,
    pub blow: bool,
    pub fit: FitChoice,
    /// Writers that were priced and will be called.
    pub expected: usize,
    /// The code pack of a repository run (saved in `run.json` so the TUI can reopen it).
    pub pack: Option<PackInfo>,
}

struct RunLock {
    path: PathBuf,
    _file: std::fs::File,
}
impl RunLock {
    /// The run folder is held by one process at a time: an advisory lock on `.squad-run.lock`.
    fn take(folder: &Path) -> Result<Self, String> {
        let path = folder.join(".squad-run.lock");
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(|e| format!("Cannot lock the run folder {}: {e}", folder.display()))?;
        file.try_lock().map_err(|_| {
            format!(
                "Another Squad process holds the run folder {}. Nothing was changed.",
                folder.display()
            )
        })?;
        Ok(Self { path, _file: file })
    }
}
impl Drop for RunLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

#[derive(Default)]
struct Found {
    attack_cost: Vec<Option<Cost>>,
    combine_cost: Option<Cost>,
    combine_text: Option<String>,
    blow_cost: Option<Cost>,
    tally: Option<files::BlowTally>,
    member_paths: Vec<Option<PathBuf>>,
    member_cost: Vec<Micros>,
    member_unknown: Vec<bool>,
    member_ended: Vec<bool>,
    member_failed: Vec<Option<String>>,
    ultimate: Option<PathBuf>,
    v2: Option<PathBuf>,
    findings: Option<PathBuf>,
    kept_v1: Option<String>,
    rulings: Option<String>,
}

/// Drive a plan, feature or review run from the approved writers quote to the end.
pub async fn drive_prd(run: Arc<RunHandle>, mut s: Session, plan: PrdDrive) {
    let mut found = Found {
        attack_cost: vec![None; plan.cfg.members.len()],
        member_unknown: vec![false; plan.cfg.members.len()],
        member_ended: vec![false; plan.cfg.members.len()],
        member_paths: vec![None; plan.cfg.members.len()],
        member_cost: vec![0; plan.cfg.members.len()],
        member_failed: vec![None; plan.cfg.members.len()],
        ..Found::default()
    };
    let mut lock = None;
    let outcome = prd_phases(&run, &mut s, &plan, &mut found, &mut lock).await;
    let (status, error) = match outcome {
        Ok(()) => (Status::Completed, None),
        Err(Stop::Cancelled) => {
            for i in 0..plan.cfg.members.len() {
                s.send(Cmd::SkipMember(i));
            }
            s.send(Cmd::Decline);
            let capped = drain_after_cancel(&run, &mut s, &plan, &mut found).await;
            let note = if capped {
                "Cancelled by the client. The engine was still sending events when the 60-second wait ended, so spend may continue and the cost shown may be incomplete."
            } else {
                "Cancelled by the client."
            };
            (Status::Cancelled, Some(note.to_owned()))
        }
        Err(Stop::Failed(message)) => {
            s.send(Cmd::Cancel);
            drain_after_cancel(&run, &mut s, &plan, &mut found).await;
            (Status::Failed, Some(message))
        }
    };
    save_costs(&run, &plan, &found);
    let result = prd_result(&run, &plan, &found, status);
    run.finish(status, result, error);
    drop(lock);
}

/// After a cancel the engine is still settling calls that were already out. Read its events until
/// it has been quiet for a few seconds, so what those calls cost is counted before the run ends.
async fn drain_after_cancel(
    run: &RunHandle,
    s: &mut Session,
    plan: &PrdDrive,
    found: &mut Found,
) -> bool {
    let n = plan.cfg.members.len();
    let end = tokio::time::Instant::now() + Duration::from_secs(60);
    while tokio::time::Instant::now() < end {
        let ev = match tokio::time::timeout(Duration::from_secs(4), s.ev.recv()).await {
            Ok(Some(ev)) => ev,
            _ => return false,
        };
        match ev {
            Ev::Saved { index, path } if index < n => found.member_paths[index] = Some(path),
            Ev::Member(i, MemberEv::Done { cost, .. } | MemberEv::Failed { cost, .. })
                if i < n && !found.member_ended[i] =>
            {
                found.member_ended[i] = true;
                found.member_cost[i] = cost.micros;
                found.member_unknown[i] = cost.unknown;
                run.add_spent(cost.micros);
            }
            Ev::Attack(i, MemberEv::Done { cost, .. } | MemberEv::Failed { cost, .. })
                if i < n && found.attack_cost[i].is_none() =>
            {
                run.add_spent(cost.micros);
                found.attack_cost[i] = Some(cost);
            }
            Ev::Combine(CombineEv::Done { cost, .. } | CombineEv::Failed { cost, .. })
                if found.combine_cost.is_none() =>
            {
                run.add_spent(cost.micros);
                found.combine_cost = Some(cost);
            }
            Ev::Rule(RuleEv::Done { cost, .. } | RuleEv::Failed { cost, .. })
                if found.blow_cost.is_none() =>
            {
                run.add_spent(cost.micros);
                found.blow_cost = Some(cost);
            }
            _ => {}
        }
    }
    true
}

fn over_budget(run: &RunHandle, stage: &str, need: Micros) -> Result<(), Stop> {
    if let Some(max) = run.max_micros {
        let spent = run.spent();
        if spent.saturating_add(need) > max {
            return Err(Stop::Failed(format!(
                "Stopped before {stage}: its worst case {} on top of {} already spent would pass your max_usd {}. Everything written so far is saved.",
                money::fmt_usd(need),
                money::fmt_usd(spent),
                money::fmt_usd(max)
            )));
        }
    }
    Ok(())
}

fn seat_failure(problems: &[crate::engine::SeatProblem]) -> Stop {
    let e = super::backend::Backend::seat_error(problems);
    Stop::Failed(format!("{}: {}", e.code, e.message))
}

fn too_big(problems: &[engine::SeatProblem]) -> bool {
    !problems.is_empty() && problems.iter().all(|p| p.outcome == CliOutcome::TooBig)
}

/// How a failed ruling ends when its prompt was too big for the seat, or when its paid cover
/// was held back: always with a next step an MCP caller can take.
fn after_unsent_cover(unsent: Option<&str>, too_big: Option<Stop>) -> Option<Stop> {
    match (too_big, unsent) {
        (Some(Stop::Failed(message)), Some(unsent)) => Some(Stop::Failed(format!(
            "{message} {unsent} A new quote prices the cover again."
        ))),
        (None, Some(unsent)) => Some(Stop::Failed(format!(
            "The ruling failed on its plan seat. {unsent} The Ultimate PRD (v1) is saved and stays the final version. Next: read it with squad_run_result, then call squad_quote again with the same arguments to price the cover again."
        ))),
        (stop, _) => stop,
    }
}

/// The real prompt of a later stage does not fit a plan seat: say what was kept and what to do.
fn prompt_too_big(run: &RunHandle, kind: Kind, who: &str, detail: &str) -> Stop {
    let (stage, saved) = if kind == Kind::Combine {
        (
            "combine",
            "every finished writer PRD (and code-pack.md for a repository run)",
        )
    } else {
        (
            "Blow it up",
            "the writer PRDs and the Ultimate PRD (v1 stays the final version)",
        )
    };
    let folder = run
        .with(|i| i.folder.clone())
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "the run folder".into());
    // The caller says the cover note itself, and gives the next step an MCP client can take.
    let detail = detail
        .split(engine::RULING_COVER_NOT_SENT)
        .next()
        .unwrap_or(detail);
    let detail = detail.split(" Next:").next().unwrap_or(detail).trim_end();
    Stop::Failed(format!(
        "CLI_PROMPT_TOO_BIG: {who}: the real {stage} prompt is too big for its plan seat ({detail}). It was not sent and OpenRouter was not used. Saved in {folder}: {saved}. Next: read them with squad_run_result; then either call squad_quote again with the same arguments plus allow_openrouter_fallback: true and max_usd, which buys only the stages a seat cannot take, or narrow the job (focus) and keep use_cli_seats: true."
    ))
}

/// Wait for the quote of `kind` (answering a fit problem as the client chose, and moving a seat
/// whose real prompt is too big to OpenRouter when the call allowed that). Returns the price and
/// the writers left out of the stage.
async fn priced(
    run: &RunHandle,
    s: &mut Session,
    cancel: &mut watch::Receiver<bool>,
    kind: Kind,
    fit: FitChoice,
    fallback: bool,
) -> Result<(Micros, Vec<(String, String)>), Stop> {
    let mut swapped = false;
    let mut moved = std::collections::HashSet::new();
    loop {
        match s.recv(cancel).await {
            Wait::Cancelled => return Err(Stop::Cancelled),
            Wait::Closed => return Err(Stop::Failed("The engine stopped unexpectedly.".into())),
            Wait::Got(Ev::SeatIssue { problems, .. }) if too_big(&problems) => {
                let problem = &problems[0];
                if !fallback || !moved.insert(problem.seat.clone()) {
                    return Err(prompt_too_big(run, kind, &problem.who, &problem.detail));
                }
                run.warn(format!(
                    "{}: the real prompt is too big for its plan seat, so it runs on OpenRouter (you allowed the fallback).",
                    problem.who
                ));
                s.send(Cmd::Seat(SeatCommand::PayStage {
                    kind,
                    seat: problem.seat.clone(),
                }));
            }
            Wait::Got(Ev::SeatIssue { problems, .. }) => return Err(seat_failure(&problems)),
            Wait::Got(Ev::Quote {
                kind: k,
                quote,
                skipped,
                ..
            }) if k == kind => return Ok((quote.total(), skipped)),
            Wait::Got(Ev::Failed { kind: k, message }) if k == kind => {
                return Err(Stop::Failed(message));
            }
            Wait::Got(Ev::Fit(report)) if report.kind == kind => {
                if fit == FitChoice::Swap && !swapped && !report.swap_to.is_empty() {
                    swapped = true;
                    run.note(
                        "fit",
                        "A model cannot hold this stage; swapping in models that fit.",
                    );
                    s.send(Cmd::FitSwap);
                } else {
                    return Err(Stop::Failed(format!(
                        "A model's context window cannot hold the {} stage (about {} tokens needed). Start with fit:\"swap\" or review a smaller scope.",
                        if kind == Kind::Combine {
                            "combine"
                        } else {
                            "Blow it up"
                        },
                        report.needed
                    )));
                }
            }
            Wait::Got(_) => {}
        }
    }
}

async fn prd_phases(
    run: &Arc<RunHandle>,
    s: &mut Session,
    plan: &PrdDrive,
    found: &mut Found,
    lock: &mut Option<RunLock>,
) -> Result<(), Stop> {
    let mut cancel = run.cancel_rx();
    let n = plan.cfg.members.len();
    s.send(Cmd::Approve);
    run.note(
        "writers",
        format!("Writers started ({} models).", plan.expected),
    );
    let (mut done, mut failed, mut ended) = (0usize, 0usize, 0usize);
    while ended < plan.expected {
        match s.recv(&mut cancel).await {
            Wait::Cancelled => return Err(Stop::Cancelled),
            Wait::Closed => return Err(Stop::Failed("The engine stopped unexpectedly.".into())),
            Wait::Got(ev) => match ev {
                Ev::Started { folder } => {
                    *lock = Some(RunLock::take(&folder)?);
                    run.set_folder(folder);
                }
                Ev::SeatIssue { problems, .. } => return Err(seat_failure(&problems)),
                Ev::Failed { message, .. } => return Err(Stop::Failed(message)),
                Ev::Saved { index, path } if index < n => found.member_paths[index] = Some(path),
                Ev::Member(i, ev) if i < n => {
                    let nick = plan.cfg.members[i].nick.clone();
                    match ev {
                        MemberEv::Running => run.lane(false, i, "writing"),
                        MemberEv::Retrying(why) => {
                            run.note("writers", format!("{nick}: retrying ({why})"))
                        }
                        MemberEv::Fallback(model) => {
                            run.lane(false, i, "fallback");
                            run.note(
                                "writers",
                                format!("{nick}: a fallback model ({model}) took over"),
                            );
                        }
                        MemberEv::Repairing => run.lane(false, i, "repairing format"),
                        MemberEv::Done { warning, cost, .. } => {
                            done += 1;
                            ended += 1;
                            found.member_cost[i] = cost.micros;
                            found.member_unknown[i] = cost.unknown;
                            found.member_ended[i] = true;
                            run.add_spent(cost.micros);
                            run.lane(false, i, "done");
                            if let Some(w) = warning {
                                run.warn(format!("{nick}: {w}"));
                            }
                            run.note(
                                "writers",
                                format!("Writer landed: {nick} ({done}/{} done).", plan.expected),
                            );
                        }
                        MemberEv::Failed { reason, cost } => {
                            failed += 1;
                            ended += 1;
                            found.member_cost[i] = cost.micros;
                            found.member_unknown[i] = cost.unknown;
                            found.member_ended[i] = true;
                            found.member_failed[i] = Some(reason.clone());
                            run.add_spent(cost.micros);
                            run.lane(false, i, "failed");
                            run.warn(format!("{nick} failed: {}", first_line(&reason)));
                            run.note("writers", format!("Writer failed: {nick}."));
                        }
                        _ => {}
                    }
                }
                _ => {}
            },
        }
    }
    save_costs(run, plan, found);
    if done < 2 {
        return Err(Stop::Failed(format!(
            "Only {done} of {} writers finished ({failed} failed); combining needs at least two.",
            plan.expected
        )));
    }

    // Combine.
    run.note("combine", "All writers are in; pricing the combine.");
    s.send(Cmd::PrepareCombine);
    let fallback = plan.cfg.cli.on_failure == FailurePolicy::OpenRouter;
    let (need, _) = priced(run, s, &mut cancel, Kind::Combine, plan.fit, fallback).await?;
    over_budget(run, "the combine", need)?;
    s.send(Cmd::Approve);
    run.note("combine", "The Squad Leader is combining the PRDs.");
    loop {
        match s.recv(&mut cancel).await {
            Wait::Cancelled => return Err(Stop::Cancelled),
            Wait::Closed => return Err(Stop::Failed("The engine stopped unexpectedly.".into())),
            Wait::Got(Ev::Combine(ev)) => match ev {
                CombineEv::Text(text) => run.heard(&text),
                CombineEv::Retrying(why) => {
                    run.note("combine", format!("Combine retrying ({why})"))
                }
                CombineEv::Done {
                    text,
                    warning,
                    cost,
                    path,
                } => {
                    run.add_spent(cost.micros);
                    found.combine_cost = Some(cost);
                    found.combine_text = Some(text);
                    found.ultimate = Some(path);
                    if let Some(w) = warning {
                        run.warn(format!("combine: {w}"));
                    }
                    save_costs(run, plan, found);
                    run.note("combine", "The Ultimate PRD is written.");
                    break;
                }
                CombineEv::Failed { reason, cost } => {
                    run.add_spent(cost.micros);
                    found.combine_cost = Some(cost);
                    save_costs(run, plan, found);
                    return Err(Stop::Failed(format!(
                        "The combine failed: {}",
                        first_line(&reason)
                    )));
                }
                _ => {}
            },
            Wait::Got(Ev::Failed { message, .. }) => return Err(Stop::Failed(message)),
            Wait::Got(_) => {}
        }
    }
    if !plan.blow {
        return Ok(());
    }

    // Blow it up.
    run.note("blow-it-up", "Pricing Blow it up.");
    s.send(Cmd::PrepareBlow);
    let (need, left_out) = priced(run, s, &mut cancel, Kind::Blow, plan.fit, fallback).await?;
    over_budget(run, "Blow it up", need)?;
    run.with(|i| {
        i.attackers = plan
            .cfg
            .members
            .iter()
            .map(|m| Lane {
                nick: m.nick.clone(),
                model: m.model.clone(),
                state: "waiting".into(),
                reason: None,
            })
            .collect();
    });
    for (nick, reason) in &left_out {
        if let Some(index) = plan.cfg.members.iter().position(|m| m.nick == *nick) {
            run.skip_attacker(index, reason);
        }
        run.warn(format!("{nick} does not attack: {reason}"));
        run.note("blow-it-up", format!("{nick} does not attack: {reason}"));
    }
    s.send(Cmd::Approve);
    run.note("blow-it-up", "Every writer is attacking the Ultimate PRD.");
    // A ruling prompt is only known once the attacks are in.
    let mut oversize = None;
    loop {
        match s.recv(&mut cancel).await {
            Wait::Cancelled => return Err(Stop::Cancelled),
            Wait::Closed => return Err(Stop::Failed("The engine stopped unexpectedly.".into())),
            Wait::Got(Ev::SeatIssue { problems, .. }) if too_big(&problems) => {
                oversize = Some((problems[0].who.clone(), problems[0].detail.clone()));
            }
            Wait::Got(Ev::Attack(i, ev)) if i < n => {
                let nick = plan.cfg.members[i].nick.clone();
                match ev {
                    MemberEv::Running => run.lane(true, i, "attacking"),
                    MemberEv::SatOut(reason) => run.skip_attacker(i, &reason),
                    MemberEv::Done { cost, .. } => {
                        run.add_spent(cost.micros);
                        found.attack_cost[i] = Some(cost);
                        run.lane(true, i, "done");
                        run.note("blow-it-up", format!("Attacker finished: {nick}."));
                    }
                    MemberEv::Failed { reason, cost } => {
                        run.add_spent(cost.micros);
                        found.attack_cost[i] = Some(cost);
                        run.lane(true, i, "failed");
                        run.warn(format!("{nick}'s attack failed: {}", first_line(&reason)));
                    }
                    _ => {}
                }
            }
            Wait::Got(Ev::Rule(ev)) => match ev {
                RuleEv::Running => {
                    run.note("ruling", "The Squad Leader is ruling on every finding.")
                }
                RuleEv::Text(text) => run.heard(&text),
                RuleEv::Retrying(why) => run.note("ruling", format!("Ruling retrying ({why})")),
                RuleEv::Done {
                    rulings,
                    v2,
                    kept_v1,
                    warning,
                    cost,
                    findings,
                } => {
                    run.add_spent(cost.micros);
                    found.blow_cost = Some(cost);
                    found.tally = Some(crate::app::blow_tally(
                        &rulings,
                        found.combine_text.as_deref(),
                        v2.as_ref().map(|(t, _)| t.as_str()),
                    ));
                    found.rulings = Some(rulings);
                    found.v2 = v2.map(|(_, p)| p);
                    found.kept_v1 = kept_v1;
                    found.findings = findings.path;
                    if let Some(w) = warning {
                        run.warn(format!("ruling: {w}"));
                    }
                    save_costs(run, plan, found);
                    run.note("ruling", "The ruling is done.");
                    return Ok(());
                }
                RuleEv::Failed {
                    reason,
                    cost,
                    findings,
                } => {
                    run.add_spent(cost.micros);
                    found.blow_cost = Some(cost);
                    save_costs(run, plan, found);
                    found.findings = findings.and_then(|f| f.path);
                    let unsent = reason
                        .lines()
                        .find(|line| line.starts_with(engine::RULING_COVER_NOT_SENT));
                    // With the cover sent, the ruling's failure is the paid call's own.
                    let too_big = oversize
                        .as_ref()
                        .filter(|_| !fallback || unsent.is_some())
                        .map(|(who, detail)| prompt_too_big(run, Kind::Blow, who, detail));
                    if let Some(stop) = after_unsent_cover(unsent, too_big) {
                        return Err(stop);
                    }
                    // Several attempts report as a list: the last one says why it ended.
                    return Err(Stop::Failed(format!(
                        "The ruling failed: {}. Spent on OpenRouter in this run: {}. The Ultimate PRD (v1) is saved and stays the final version.",
                        reason
                            .trim()
                            .lines()
                            .last()
                            .unwrap_or_default()
                            .trim_end_matches('.'),
                        money::fmt_usd(run.spent())
                    )));
                }
                _ => {}
            },
            Wait::Got(Ev::Failed { message, .. }) => return Err(Stop::Failed(message)),
            Wait::Got(_) => {}
        }
    }
}

/// Write `run.json` as the TUI does, so the folder opens there with its real costs.
fn save_costs(run: &RunHandle, plan: &PrdDrive, found: &Found) {
    let Some(folder) = run.with(|i| i.folder.clone()) else {
        return;
    };
    let mut stages = Vec::new();
    let mut add = |stage: String, micros: Micros, unknown: bool| {
        stages.push(files::StageCost {
            stage,
            micros,
            unknown,
            secs: None,
        });
    };
    for (i, m) in plan.cfg.members.iter().enumerate() {
        if found.member_ended.get(i).copied().unwrap_or(false) {
            add(
                format!("writer:{}", m.nick),
                found.member_cost[i],
                found.member_unknown[i],
            );
        }
        if let Some(Some(cost)) = found.attack_cost.get(i) {
            add(format!("attack:{}", m.nick), cost.micros, cost.unknown);
        }
    }
    if let Some(c) = found.combine_cost {
        add("combine".into(), c.micros, c.unknown);
    }
    if let Some(c) = found.blow_cost {
        add("blow".into(), c.micros, c.unknown);
    }
    let code = plan.pack.as_ref().map(|p| files::CodeInfo {
        mode: p.mode.key().to_owned(),
        repo: p.repo.display().to_string(),
        name: p.name.clone(),
        pack_sha256: p.hash.clone(),
        files: p.files,
        skipped: p.skipped,
        tokens: p.tokens,
    });
    files::write_costs(
        &folder,
        &files::RunCosts {
            cli: None,
            stages,
            total_micros: run.spent(),
            blow: found.tally,
            code,
        },
    );
}

fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or(text).trim().to_owned()
}

fn read(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

fn prd_result(run: &RunHandle, plan: &PrdDrive, found: &Found, status: Status) -> Value {
    let folder = run.with(|i| i.folder.clone());
    let final_path = folder.as_ref().and_then(|f| {
        let name = f.file_name()?.to_string_lossy().into_owned();
        let named = f.join(format!("{name}.prd.md"));
        if plan.mode.is_code() && named.is_file() {
            return Some(named);
        }
        found.v2.clone().or_else(|| found.ultimate.clone())
    });
    let costs: Option<files::RunCosts> = folder
        .as_ref()
        .and_then(|f| read(&f.join("run.json")))
        .and_then(|t| serde_json::from_str(&t).ok());
    let members: Vec<Value> = plan
        .cfg
        .members
        .iter()
        .enumerate()
        .map(|(i, m)| {
            json!({
                "nick": m.nick, "model": m.model,
                "path": found.member_paths.get(i).and_then(|p| p.as_ref()).map(|p| p.display().to_string()),
                "failed": found.member_failed.get(i).and_then(|f| f.as_ref()).map(|f| first_line(f)),
                "costUsd": usd(found.member_cost.get(i).copied().unwrap_or(0)),
            })
        })
        .collect();
    let blow = costs.as_ref().and_then(|c| c.blow);
    let total = costs
        .as_ref()
        .map_or_else(|| run.spent(), |c| c.total_micros.max(run.spent()));
    json!({
        "status": status.word(),
        "mode": plan.mode.key(),
        "folder": folder.as_ref().map(|p| p.display().to_string()),
        "finalPath": final_path.as_ref().map(|p| p.display().to_string()),
        "finalText": final_path.as_ref().and_then(|p| read(p)),
        "ultimatePath": found.ultimate.as_ref().map(|p| p.display().to_string()),
        "v2Path": found.v2.as_ref().map(|p| p.display().to_string()),
        "findingsPath": found.findings.as_ref().map(|p| p.display().to_string()),
        "findings": blow.map(|b| json!({
            "found": b.found, "accepted": b.accepted, "rejected": b.rejected,
            "merged": b.merged, "other": b.other, "patchedSections": b.patched,
            "keptVersion": if found.v2.is_some() { "v2" } else { "v1" },
            "keptV1Reason": found.kept_v1,
        })),
        "members": members,
        "attackers": run.attacker_lanes(),
        "costUsd": usd(total),
        "warnings": run.with(|i| i.warnings.clone()),
        "notice": "This is a proposal written by models. It is not evidence that anything was built or tested.",
    })
}

/// What a debate needs after it was priced and approved.
pub struct DebateDrive {
    pub setup: crate::debate::runner::Setup,
    pub summarize: bool,
    pub routed: bool,
    pub allow_openrouter_fallback: bool,
    pub base: PathBuf,
}

pub async fn drive_debate(run: Arc<RunHandle>, mut s: Session, plan: DebateDrive) {
    let mut out = DebateOut::default();
    let outcome = debate_phases(&run, &mut s, &plan, &mut out).await;
    let (status, error) = match outcome {
        Ok(()) => (Status::Completed, None),
        Err(Stop::Cancelled) => {
            s.debate(DebateCmd::Stop);
            (
                Status::Cancelled,
                Some("Cancelled by the client.".to_owned()),
            )
        }
        Err(Stop::Failed(m)) => {
            s.debate(DebateCmd::Stop);
            if !out.transcript.is_empty() {
                let _ = finish_debate_files(&run, &plan, &mut out);
            }
            (Status::Failed, Some(m))
        }
    };
    let result = debate_result(&run, &plan, &mut out, status);
    run.finish(status, result, error);
}

#[derive(Default)]
struct DebateOut {
    transcript: Vec<Turn>,
    verdict: Option<rules::Verdict>,
    summary: Option<String>,
    models: Option<[String; 2]>,
    judge: Option<String>,
}

async fn debate_phases(
    run: &Arc<RunHandle>,
    s: &mut Session,
    plan: &DebateDrive,
    out: &mut DebateOut,
) -> Result<(), Stop> {
    let mut cancel = run.cancel_rx();
    let setup = &plan.setup;
    let total_turns = setup.rounds * 2;
    run.with(|i| i.turns = (0, total_turns));
    out.models = Some([setup.a.clone(), setup.b.clone()]);
    s.debate(DebateCmd::Approve);
    run.note("debate", "The debate started.");
    let names = rules::names(&setup.a, &setup.b);
    loop {
        match s.recv(&mut cancel).await {
            Wait::Cancelled => return Err(Stop::Cancelled),
            Wait::Closed => return Err(Stop::Failed("The engine stopped unexpectedly.".into())),
            Wait::Got(Ev::Debate(ev)) => match ev {
                DebateEv::SeatIssue { problems, .. } => return Err(seat_failure(&problems)),
                DebateEv::SeatConsent { recovery, .. } => {
                    return Err(Stop::Failed(
                        if recovery && !plan.allow_openrouter_fallback {
                            super::backend::CliError::ConsentRequired
                        } else {
                            super::backend::CliError::PriceChanged
                        }
                        .to_string(),
                    ));
                }
                DebateEv::Failed(message) => return Err(Stop::Failed(message)),
                DebateEv::Turn(i, ev) => {
                    let side = rules::speaker(i);
                    let name = &names[side.index()];
                    match ev {
                        TurnEv::Running => run.note(
                            "debate",
                            format!(
                                "Turn {}/{}: Debater {} ({name}) is arguing.",
                                i + 1,
                                total_turns,
                                side.letter()
                            ),
                        ),
                        TurnEv::Retrying(why) => {
                            run.note("debate", format!("Turn {} retrying ({why})", i + 1))
                        }
                        TurnEv::Done {
                            text,
                            model,
                            cost,
                            warning,
                        } => {
                            run.add_spent(cost.micros);
                            if let Some(w) = warning {
                                run.warn(format!("turn {}: {w}", i + 1));
                            }
                            if let Some(models) = &mut out.models
                                && models[side.index()] != model
                            {
                                models[side.index()] = model.clone();
                            }
                            out.transcript.push(Turn {
                                backend: plan.routed.then_some(model),
                                round: rules::round_of(i),
                                side,
                                text,
                            });
                            run.with(|inner| inner.turns.0 = out.transcript.len());
                            run.note(
                                "debate",
                                format!(
                                    "Turn {}/{} landed: Debater {} ({name}).",
                                    i + 1,
                                    total_turns,
                                    side.letter()
                                ),
                            );
                        }
                        TurnEv::Failed { reason, cost, .. } => {
                            run.add_spent(cost.micros);
                            run.warn(format!("Debater {} could not answer; the debate was ended and judged as it stood: {}", side.letter(), first_line(&reason)));
                            s.debate(DebateCmd::Decide(Decision::EndAndJudge));
                        }
                        _ => {}
                    }
                }
                DebateEv::Judge(ev) => match ev {
                    TurnEv::Running => run.note("ruling", "The judge is deliberating."),
                    TurnEv::Retrying(why) => run.note("ruling", format!("Judge retrying ({why})")),
                    TurnEv::Done {
                        text,
                        cost,
                        warning,
                        model,
                    } => {
                        if plan.routed {
                            out.judge = Some(model);
                        }
                        run.add_spent(cost.micros);
                        if let Some(w) = warning {
                            run.warn(format!("judge: {w}"));
                        }
                        out.verdict = Some(rules::parse_verdict(&text));
                        run.note("ruling", "The judge ruled.");
                    }
                    TurnEv::Failed { reason, cost, .. } => {
                        run.add_spent(cost.micros);
                        run.warn(format!("The judge could not rule: {}", first_line(&reason)));
                        s.debate(DebateCmd::Decide(Decision::EndAndJudge));
                    }
                    _ => {}
                },
                DebateEv::Finished => break,
                _ => {}
            },
            Wait::Got(Ev::Failed { message, .. }) => return Err(Stop::Failed(message)),
            Wait::Got(_) => {}
        }
    }
    if plan.summarize && !out.transcript.is_empty() {
        run.note("summary", "Pricing the Squad Leader's summary.");
        let job = SummaryJob {
            prompt: setup.prompt.clone(),
            rounds: out.transcript.last().map_or(setup.rounds, |t| t.round),
            transcript: out.transcript.clone(),
            ruling: out
                .verdict
                .as_ref()
                .map(|v| v.raw.clone())
                .unwrap_or_default(),
        };
        let id = crate::debate::runner::next_id();
        s.debate(DebateCmd::PrepareSummary(job, id));
        let need = loop {
            match s.recv(&mut cancel).await {
                Wait::Cancelled => return Err(Stop::Cancelled),
                Wait::Closed => {
                    return Err(Stop::Failed("The engine stopped unexpectedly.".into()));
                }
                Wait::Got(Ev::Debate(DebateEv::Quote {
                    quote,
                    summary: true,
                })) => break quote.total(),
                Wait::Got(Ev::Debate(DebateEv::SeatIssue { problems, .. })) => {
                    return Err(seat_failure(&problems));
                }
                Wait::Got(Ev::Debate(DebateEv::SeatConsent { recovery, .. })) => {
                    return Err(Stop::Failed(
                        if recovery && !plan.allow_openrouter_fallback {
                            super::backend::CliError::ConsentRequired
                        } else {
                            super::backend::CliError::PriceChanged
                        }
                        .to_string(),
                    ));
                }
                Wait::Got(Ev::Debate(DebateEv::Failed(m))) => {
                    run.warn(format!("The summary could not be priced: {m}"));
                    return finish_debate_files(run, plan, out);
                }
                Wait::Got(_) => {}
            }
        };
        if over_budget(run, "the summary", need).is_err() {
            s.debate(DebateCmd::Decline);
            run.warn("The summary was skipped: it would pass max_usd.");
            return finish_debate_files(run, plan, out);
        }
        s.debate(DebateCmd::Approve);
        run.note("summary", "The Squad Leader is writing the summary.");
        loop {
            match s.recv(&mut cancel).await {
                Wait::Cancelled => return Err(Stop::Cancelled),
                Wait::Closed => break,
                Wait::Got(Ev::Debate(DebateEv::Summary(ev))) => match ev {
                    TurnEv::Done { text, cost, .. } => {
                        run.add_spent(cost.micros);
                        out.summary = Some(text);
                        break;
                    }
                    TurnEv::Failed { reason, cost, .. } => {
                        run.add_spent(cost.micros);
                        run.warn(format!("The summary failed: {}", first_line(&reason)));
                        break;
                    }
                    _ => {}
                },
                Wait::Got(Ev::Debate(DebateEv::SeatIssue { problems, .. })) => {
                    return Err(seat_failure(&problems));
                }
                Wait::Got(Ev::Debate(DebateEv::SeatConsent { recovery, .. })) => {
                    return Err(Stop::Failed(
                        if recovery && !plan.allow_openrouter_fallback {
                            super::backend::CliError::ConsentRequired
                        } else {
                            super::backend::CliError::PriceChanged
                        }
                        .to_string(),
                    ));
                }
                Wait::Got(Ev::Debate(DebateEv::Failed(m))) => {
                    run.warn(format!("The summary could not start: {m}"));
                    break;
                }
                Wait::Got(_) => {}
            }
        }
    }
    finish_debate_files(run, plan, out)
}

fn finish_debate_files(
    run: &RunHandle,
    plan: &DebateDrive,
    out: &mut DebateOut,
) -> Result<(), Stop> {
    if out.transcript.is_empty() {
        return Err(Stop::Failed(
            "Nothing was argued, so there is nothing to save.".into(),
        ));
    }
    let setup = &plan.setup;
    let slug = rules::debate_slug(&setup.prompt);
    let root = plan.base.join("squad-debates");
    std::fs::create_dir_all(&root)
        .map_err(|e| Stop::Failed(format!("Cannot create {}: {e}", root.display())))?;
    let (dir, name) = {
        let mut n = 1u32;
        loop {
            let name = if n == 1 {
                slug.clone()
            } else {
                format!("{slug}-{n}")
            };
            let path = root.join(&name);
            match std::fs::create_dir(&path) {
                Ok(()) => break (path, name),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(e) => {
                    return Err(Stop::Failed(format!(
                        "Cannot create {}: {e}",
                        path.display()
                    )));
                }
            }
        }
    };
    run.set_folder(dir.clone());
    let models = out
        .models
        .clone()
        .unwrap_or([setup.a.clone(), setup.b.clone()]);
    let log = rules::log_markdown(
        &setup.prompt,
        [&models[0], &models[1]],
        &rules::positions(&setup.prompt),
        out.judge.as_deref().unwrap_or(&setup.judge),
        setup.rounds,
        &out.transcript,
        out.verdict.as_ref(),
    );
    let write = |path: &Path, text: &str| {
        let mut body = text.trim_end().to_owned();
        body.push('\n');
        std::fs::write(path, body)
            .map_err(|e| Stop::Failed(format!("Cannot write {}: {e}", path.display())))
    };
    write(&dir.join(format!("{name}-debate-log.md")), &log)?;
    if let Some(summary) = &out.summary {
        let body = if summary.trim_start().starts_with('#') {
            summary.clone()
        } else {
            format!("# Debate summary: {}\n\n{summary}", setup.prompt)
        };
        write(&dir.join(format!("{name}-debate-summary.md")), &body)?;
    }
    run.note("saved", format!("Saved the debate to {}.", dir.display()));
    Ok(())
}

fn debate_result(
    run: &RunHandle,
    plan: &DebateDrive,
    out: &mut DebateOut,
    status: Status,
) -> Value {
    let folder = run.with(|i| i.folder.clone());
    let setup = &plan.setup;
    let models = out
        .models
        .clone()
        .unwrap_or([setup.a.clone(), setup.b.clone()]);
    let named = |side: Side| rules::label(&models[side.index()]);
    let (winner, reason, scores) = match &out.verdict {
        Some(v) => {
            let who = match v.winner() {
                Some(side) => {
                    json!({"side": side.letter().to_string(), "model": models[side.index()], "name": named(side)})
                }
                None => json!(match v.outcome {
                    rules::Outcome::Tie => "tie",
                    _ => "unclear",
                }),
            };
            let (a, b) = v.totals();
            (
                who,
                Value::String(v.reason.clone()),
                json!({"a": a, "b": b}),
            )
        }
        None => (Value::Null, Value::Null, Value::Null),
    };
    let find = |suffix: &str| {
        folder.as_ref().and_then(|f| {
            std::fs::read_dir(f)
                .ok()?
                .flatten()
                .map(|e| e.path())
                .find(|p| p.to_string_lossy().ends_with(suffix))
        })
    };
    let log = find("-debate-log.md");
    let summary = find("-debate-summary.md");
    json!({
        "status": status.word(),
        "mode": "debate",
        "question": setup.prompt,
        "debaterA": models[0], "debaterB": models[1], "judge": out.judge.as_deref().unwrap_or(&setup.judge),
        "rounds": setup.rounds,
        "turnsArgued": out.transcript.len(),
        "winner": winner,
        "scores": scores,
        "reason": reason,
        "ruling": out.verdict.as_ref().map(|v| v.raw.clone()),
        "folder": folder.as_ref().map(|p| p.display().to_string()),
        "logPath": log.as_ref().map(|p| p.display().to_string()),
        "logText": log.as_ref().and_then(|p| read(p)),
        "summaryPath": summary.as_ref().map(|p| p.display().to_string()),
        "summaryText": out.summary,
        "costUsd": usd(run.spent()),
        "warnings": run.with(|i| i.warnings.clone()),
    })
}

#[cfg(test)]
mod consent_regression {
    use super::*;
    #[tokio::test]
    async fn mid_debate_paid_consent_is_not_a_health_failure() {
        for (recovery, allowed) in [(false, false), (true, false), (true, true)] {
            let root = tempfile::tempdir().unwrap();
            let (cmd, _commands) = tokio::sync::mpsc::unbounded_channel();
            let (events, ev) = tokio::sync::mpsc::unbounded_channel();
            let session = Session {
                cmd,
                ev,
                idle: RECV_IDLE,
            };
            let run = RunHandle::new("test-consent".into(), "squad_debate", Some(100), 0, vec![]);
            events
                .send(Ev::Debate(DebateEv::SeatConsent {
                    recovery,
                    can_fallback: true,
                    role: crate::debate::runner::Role::A,
                    quote: crate::money::Quote::default(),
                }))
                .unwrap();
            let plan = DebateDrive {
                setup: crate::debate::runner::Setup {
                    prompt: "Question".into(),
                    a: "a".into(),
                    b: "b".into(),
                    judge: "judge".into(),
                    rounds: 1,
                },
                summarize: false,
                routed: false,
                allow_openrouter_fallback: allowed,
                base: root.path().into(),
            };
            drive_debate(run.clone(), session, plan).await;
            let status = run.status_json(false);
            let error = status["error"].as_str().unwrap();
            if recovery && !allowed {
                assert!(error.starts_with("CLI_CONSENT_REQUIRED:"), "{error}");
                assert!(error.contains("allow_openrouter_fallback: true"));
                continue;
            }
            assert!(error.starts_with("PRICE_CHANGED:"), "{error}");
            assert!(error.contains("Next:"));
            assert!(error.contains("approve the new price"));
            assert!(!error.contains("allow_openrouter_fallback"));
        }
    }
}

#[cfg(test)]
mod cover_tests {
    use super::*;

    #[test]
    fn a_held_back_ruling_cover_names_a_next_step() {
        let unsent = "The paid cover for the ruling was not sent: it now prices higher.";
        assert!(unsent.starts_with(engine::RULING_COVER_NOT_SENT));
        let Some(Stop::Failed(alone)) = after_unsent_cover(Some(unsent), None) else {
            panic!("a message")
        };
        assert!(alone.contains(unsent) && alone.contains("call squad_quote again"));
        let too_big = Some(Stop::Failed("CLI_PROMPT_TOO_BIG: Next: x.".into()));
        let Some(Stop::Failed(both)) = after_unsent_cover(Some(unsent), too_big) else {
            panic!("a message")
        };
        assert!(both.starts_with("CLI_PROMPT_TOO_BIG") && both.contains(unsent));
        assert!(after_unsent_cover(None, None).is_none());
        // The seat's problem carries the note too, for the terminal: MCP says it once.
        let run = RunHandle::new("test-cover".into(), "squad_plan_idea", Some(100), 0, vec![]);
        let detail = format!("too big\n{unsent}\nNext: price Blow it up again.");
        let stop = prompt_too_big(&run, Kind::Blow, "Squad Leader", &detail);
        let Some(Stop::Failed(said)) = after_unsent_cover(Some(unsent), Some(stop)) else {
            panic!("a message")
        };
        assert_eq!(
            said.matches(engine::RULING_COVER_NOT_SENT).count(),
            1,
            "{said}"
        );
        assert!(!said.contains("price Blow it up again"), "{said}");
    }
}

#[cfg(test)]
mod idle_tests {
    use super::*;
    use crate::cli_seats::CliKind;
    use tokio::time::{Instant, sleep};

    fn config(seats: bool) -> Config {
        let env = [
            ("HOME".to_owned(), "/nonexistent".to_owned()),
            ("OPENROUTER_API_KEY".to_owned(), "synthetic-key".to_owned()),
        ]
        .into();
        let mut cfg = crate::config::from_entries(&[], &env, None).unwrap();
        cfg.cli.off = false;
        if seats {
            cfg.seats.insert("member:a".into(), CliKind::Codex);
        }
        cfg
    }

    #[allow(clippy::type_complexity)]
    fn session(cfg: &Config) -> (Session, UnboundedSender<Ev>, watch::Receiver<bool>) {
        let (cmd, _) = tokio::sync::mpsc::unbounded_channel();
        let (events, ev) = tokio::sync::mpsc::unbounded_channel();
        let (_keep, cancel) = watch::channel(false);
        // The sender must live, or a closed channel reads as a cancel.
        std::mem::forget(_keep);
        let idle = idle_limit(cfg);
        (Session { cmd, ev, idle }, events, cancel)
    }

    #[tokio::test(start_paused = true)]
    async fn a_silent_running_seat_does_not_trip_the_limit() {
        let cfg = config(true);
        let (mut s, events, mut cancel) = session(&cfg);
        let silence = cfg.cli.timeout;
        assert!(silence > RECV_IDLE);
        tokio::spawn(async move {
            sleep(silence).await;
            events.send(Ev::PricingCancelled(Kind::Members)).unwrap();
            sleep(Duration::from_secs(1)).await;
        });
        assert!(matches!(s.recv(&mut cancel).await, Wait::Got(_)));
    }

    #[tokio::test(start_paused = true)]
    async fn a_stopped_engine_is_still_noticed() {
        for (seats, limit) in [
            (true, config(true).cli.timeout + SEAT_MARGIN),
            (false, RECV_IDLE),
        ] {
            let (mut s, _events, mut cancel) = session(&config(seats));
            let start = Instant::now();
            assert!(matches!(s.recv(&mut cancel).await, Wait::Closed));
            assert_eq!(start.elapsed().as_secs(), limit.as_secs());
        }
    }
}

#[cfg(test)]
mod wait_tests {
    use super::*;

    #[test]
    fn reading_a_run_does_not_wake_its_waiters() {
        let run = RunHandle::new("r".into(), "squad_plan_idea", None, 0, Vec::new());
        run.note("writers", "Writers started.");
        let waiter = run.subscribe();
        let _ = (run.status_json(false), run.log_since(0), run.is_terminal());
        let _ = (run.spent(), run.result_value(), run.progress_count());
        assert!(!waiter.has_changed().unwrap(), "a read woke the waiter");
        run.note("combine", "Combining.");
        assert!(waiter.has_changed().unwrap());
    }
}
