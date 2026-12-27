//! The web hub: the one place that owns the engine channel for a browser session.
//!
//! Every browser action goes through [`WebHub::dispatch`], one at a time. Every engine event goes
//! through [`WebHub::apply`], which updates [`WebState`], writes `run.json`, drives YOLO and
//! broadcasts server-sent events. Money rules are the same as the terminal app: a quote first,
//! an approval for it (or YOLO, started per run), and the daily cap enforced by the engine.
use crate::{
    ask::{Answer, CUSTOM_CHARS, Question},
    cli_seats::{CliKind, health::CliOutcome, plan::code_tokens},
    codeui::PlanSize,
    config::Member,
    debate::{
        rules::{self, Turn},
        runner::{DebateCmd, DebateEv, Decision, ModelRow, Setup, SummaryJob, TurnEv},
    },
    engine::{
        AskEv, Cmd, CodeJob, CombineEv, Ev, FitReport, Kind, MemberEv, PackInfo, RecoveryAction,
        RecoveryOption, Restore, RuleEv, SeatProblem,
    },
    files::{self, CodeInfo, RunCosts, StageCost},
    modes::Mode,
    money::{Cost, Micros, Quote, SharedLedger, fmt_usd},
    price_words,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use squad_ui::fx::milestone::Progress;
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
};
use tokio::sync::{broadcast, mpsc::UnboundedSender};

/// Replay ring limits: 2,048 events or 4 MiB, whichever is hit first.
pub const RING_EVENTS: usize = 2048;
pub const RING_BYTES: usize = 4 * 1024 * 1024;
const REQUEST_CACHE: usize = 256;

/// Scopes one price screen. A stale tab or a double click carries an old key and is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuoteKey {
    /// Counts runs: every new run, reopened plan or reset starts a new generation.
    pub generation: u64,
    /// Counts price screens within the process.
    pub seq: u64,
}

/// A browser action, as sent to `POST /api/cmd`.
#[derive(Debug, Deserialize)]
pub struct ActionRequest {
    pub request_id: Option<String>,
    pub expected_revision: Option<u64>,
    pub action: WebAction,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WebAction {
    SeatsConfigure {
        command: crate::cli_seats::walkthrough::Action,
    },
    SeatsReload,
    SeatRecover {
        seat: String,
        action: crate::engine::RecoveryAction,
        #[serde(default)]
        path: Option<String>,
    },
    Submit {
        idea: String,
    },
    SubmitCode {
        /// `review`, `feature` or `design`.
        mode: String,
        /// The repository folder. For `design` it is optional and may be empty.
        #[serde(default)]
        repo: String,
        /// The feature to plan; for `design`, the page address.
        #[serde(default)]
        feature: String,
        #[serde(default)]
        use_earlier_review: bool,
    },
    Approve {
        key: QuoteKey,
    },
    Decline {
        key: QuoteKey,
    },
    PrepareCombine,
    PrepareCombineAsking,
    /// Answers to the leader's questions, in order; empty lets the leader settle everything.
    Decide {
        /// The round being answered ([`AskView::key`]).
        key: QuoteKey,
        answers: Vec<Answer>,
    },
    /// Drop the combine while the question call runs or its answers are awaited.
    CancelCombine {
        key: QuoteKey,
    },
    PrepareBlow,
    PrepareRetry {
        index: usize,
    },
    SkipMember {
        index: usize,
    },
    FitSwap,
    FitNoTests,
    FitPaths {
        paths: Vec<String>,
    },
    Yolo {
        on: bool,
    },
    YoloPause,
    YoloResume,
    Open {
        folder: String,
    },
    Reset,
    DebateCatalog,
    DebatePrepare {
        prompt: String,
        a: Option<String>,
        b: Option<String>,
        judge: Option<String>,
        rounds: Option<usize>,
    },
    DebateApprove {
        key: QuoteKey,
    },
    DebateDecline {
        key: QuoteKey,
    },
    DebateDecide {
        #[serde(default)]
        key: Option<QuoteKey>,
        /// `retry`, `fallback` or `end`.
        decision: String,
    },
    DebateStop,
    DebateSummary,
    DebateSave,
}

/// Why an action was refused.
#[derive(Debug)]
pub enum HubError {
    /// The request is malformed or not allowed here (400).
    Bad(String),
    /// The path is outside what the browser may read (403).
    Forbidden(String),
    /// Stale or out-of-order: nothing was sent to any model (409).
    Conflict(String),
}

/// One server-sent event.
#[derive(Clone, Debug)]
pub struct SseEvent {
    pub id: u64,
    pub name: &'static str,
    pub data: Value,
}

impl SseEvent {
    fn size(&self) -> usize {
        self.data.to_string().len() + 64
    }
}

// ---- what the browser sees ----

#[derive(Clone, Debug, Default, Serialize)]
pub struct PromptView {
    pub label: String,
    pub model: String,
    pub system: Option<String>,
    pub user: String,
}

/// One writer, attacker, the combine, the ruling, a debate turn or the judge.
#[derive(Clone, Debug, Default, Serialize)]
pub struct StageView {
    /// `idle`, `pricing`, `running`, `repairing`, `done`, `failed` or `skipped` (an attacker
    /// that sat the round out).
    pub status: String,
    pub text: String,
    pub think: String,
    pub cost_micros: Micros,
    pub cost_unknown: bool,
    /// Cost of earlier attempts of the same stage (a retry), still part of the total.
    pub banked_micros: Micros,
    pub warning: Option<String>,
    pub reason: Option<String>,
    pub note: Option<String>,
    pub via: Option<String>,
    pub path: Option<String>,
    pub prompts: Vec<PromptView>,
}

impl StageView {
    fn idle() -> Self {
        Self {
            status: "idle".into(),
            ..Self::default()
        }
    }
    fn settled(&self) -> bool {
        matches!(self.status.as_str(), "done" | "failed")
    }
    fn live(&self) -> bool {
        matches!(self.status.as_str(), "pricing" | "running" | "repairing")
    }
    fn spent(&self) -> Micros {
        self.banked_micros + self.cost_micros
    }
    /// Everything except the streamed text, which travels as deltas.
    fn meta(&self, with_text: bool) -> Value {
        let mut v = serde_json::to_value(self).unwrap_or(Value::Null);
        if !with_text && let Some(map) = v.as_object_mut() {
            map.remove("text");
            map.remove("think");
        }
        v
    }
    fn begin(&mut self) {
        if self.settled() {
            self.banked_micros += self.cost_micros;
        }
        let banked = self.banked_micros;
        *self = Self::idle();
        self.banked_micros = banked;
        self.status = "running".into();
    }
    fn prompt(&mut self, label: String, model: String, system: Option<String>, user: String) {
        self.prompts.push(PromptView {
            label,
            model,
            system,
            user,
        });
    }
    fn done(&mut self, text: String, warning: Option<String>, cost: &Cost) {
        self.status = "done".into();
        self.text = text;
        self.warning = warning;
        self.note = None;
        self.cost_micros = cost.micros;
        self.cost_unknown = cost.unknown;
    }
    fn sat_out(&mut self, reason: String) {
        // Nothing of an earlier round's attack may show as this one's.
        self.begin();
        self.status = "skipped".into();
        self.reason = Some(reason);
    }
    fn failed(&mut self, reason: String, cost: &Cost) {
        self.via = None;
        self.status = "failed".into();
        self.reason = Some(reason);
        self.note = None;
        self.cost_micros = cost.micros;
        self.cost_unknown = cost.unknown;
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct MemberView {
    pub nick: String,
    pub model: String,
    pub writer: StageView,
    pub attack: StageView,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct BlowView {
    /// The attack-and-rule stage: `status` follows the ruling call.
    pub rule: StageView,
    pub rulings: Option<String>,
    pub v2: Option<String>,
    pub v2_path: Option<String>,
    pub kept_v1: Option<String>,
    pub findings: Option<String>,
    pub findings_path: Option<String>,
    pub tally: Option<files::BlowTally>,
}

/// Ask me first: the leader's questions before a combine.
#[derive(Clone, Debug, Serialize)]
pub struct AskView {
    /// New for every question call, so an old tab cannot answer or cancel a later one.
    pub key: QuoteKey,
    /// `running`, `waiting`, `decided` or `skipped`.
    pub status: &'static str,
    pub questions: Vec<Question>,
    pub answers: Vec<Answer>,
    /// The retrying or skipped sentence.
    pub note: Option<String>,
    /// When this status began, in Unix milliseconds (the browser's `Date.now()` clock).
    pub since_ms: u64,
}

impl AskView {
    fn new(key: QuoteKey, status: &'static str) -> Self {
        Self {
            key,
            status,
            questions: Vec::new(),
            answers: Vec::new(),
            note: None,
            since_ms: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as u64),
        }
    }
    fn open(&self) -> bool {
        matches!(self.status, "running" | "waiting")
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct QuoteView {
    pub key: QuoteKey,
    /// "$0.42": the typical cost, taken out of the notes (display only).
    pub typical: Option<String>,
    /// `run` for the plan flows, `debate` for Model Debate.
    pub scope: &'static str,
    pub kind: String,
    pub retry_index: Option<usize>,
    pub summary: bool,
    /// The price also covers the leader's questions.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub asking: bool,
    pub title: String,
    pub lines: Vec<Value>,
    pub contingent: Vec<Value>,
    pub extra: Option<Value>,
    pub total_micros: Micros,
    pub total: String,
    pub free: bool,
    /// The one money line of a quote that is $0 because it runs on plans.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub money: Option<String>,
    /// What happens after approval, for the plan flows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    pub skipped: Vec<(String, String)>,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DebateTurnView {
    pub index: usize,
    pub round: usize,
    pub side: String,
    pub model: Option<String>,
    pub can_fallback: bool,
    #[serde(flatten)]
    pub stage: StageView,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DebateView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seat_models: Option<Value>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub recovery_pending: bool,
    pub id: u64,
    /// `idle`, `pricing`, `consent`, `running`, `summarizing`, `finished` or `stopped`.
    pub status: String,
    pub catalog: Vec<Value>,
    pub catalog_error: Option<String>,
    pub setup: Option<Value>,
    pub turns: Vec<DebateTurnView>,
    pub judge: StageView,
    pub summary: StageView,
    /// The judge's ruling, read: set when the judge is done (never while it is weighing).
    pub verdict: Option<Value>,
    pub failure: Option<String>,
    pub folder: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct YoloView {
    pub on: bool,
    pub run: bool,
    pub paused: bool,
    pub cap_usd: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct WebState {
    pub revision: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub seats_revision: u64,
    /// `menu`, `idea`, `run` or `debate`.
    pub screen: String,
    pub mode: String,
    pub idea: String,
    pub folder: Option<String>,
    pub yolo: YoloView,
    pub notice: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub seat_recovery: Vec<Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub seat_routes: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seats_config: Option<crate::cli_seats::walkthrough::View>,
    pub members: Vec<MemberView>,
    pub combine: StageView,
    pub ask: Option<AskView>,
    /// Every question call of this run; it stays in the total after `ask` is cleared.
    pub ask_micros: Micros,
    pub blow: BlowView,
    pub pack: Option<Value>,
    pub fit: Option<Value>,
    pub quote: Option<QuoteView>,
    pub pricing: Option<String>,
    pub finished: bool,
    pub from_disk: bool,
    pub earlier_micros: Micros,
    pub session_micros: Micros,
    pub debate: DebateView,
    pub generation: u64,
    /// The models and rounds a debate starts with (from the env file).
    pub debate_defaults: Value,
}

fn require_round(ask: &AskView, key: QuoteKey) -> Result<(), HubError> {
    if ask.key == key {
        Ok(())
    } else {
        Err(HubError::Conflict(
            "These questions are out of date: newer ones are on screen. Nothing was sent.".into(),
        ))
    }
}

fn check_answers(questions: &[Question], answers: &[Answer]) -> Result<(), HubError> {
    if answers.len() > questions.len() {
        return Err(HubError::Bad(
            "There are more answers than questions.".into(),
        ));
    }
    for (question, answer) in questions.iter().zip(answers) {
        match answer {
            Answer::Option { index } if *index >= question.options.len() => {
                return Err(HubError::Bad("Choose one of the listed answers.".into()));
            }
            Answer::Custom { text } => {
                let chars = text.trim().chars().count();
                if chars == 0 || chars > CUSTOM_CHARS {
                    return Err(HubError::Bad(format!(
                        "Type your own answer in 1 to {CUSTOM_CHARS} characters."
                    )));
                }
            }
            Answer::Option { .. } | Answer::Leader => {}
        }
    }
    Ok(())
}

fn kind_name(kind: Kind) -> (String, Option<usize>) {
    match kind {
        Kind::Members => ("members".into(), None),
        Kind::Combine => ("combine".into(), None),
        Kind::Blow => ("blow".into(), None),
        Kind::Retry(i) => ("retry".into(), Some(i)),
    }
}

fn path_text(path: &Path) -> String {
    path.display().to_string()
}

fn line_json(l: &crate::money::QuoteLine) -> Value {
    json!({"label": l.label, "model": l.model, "micros": l.micros, "usd": fmt_usd(l.micros)})
}

/// The typical cost has its own place on the page: take its line out of the notes.
fn take_typical(notes: &mut Vec<String>) -> Option<String> {
    let at = notes.iter().position(|n| {
        n.starts_with("Typical cost: about ") || n.starts_with("Typical cost: less than ")
    })?;
    let note = notes.remove(at);
    let said = note.strip_prefix("Typical cost: ")?;
    Some(match said.strip_prefix("about ") {
        Some(rest) => rest.split_whitespace().next()?.to_owned(),
        None => "less than $0.01".to_owned(),
    })
}

#[allow(clippy::too_many_arguments)]
fn quote_view(
    key: QuoteKey,
    scope: &'static str,
    kind: String,
    retry_index: Option<usize>,
    summary: bool,
    quote: &Quote,
    skipped: Vec<(String, String)>,
    notes: Vec<String>,
) -> QuoteView {
    let mut notes = notes;
    let typical = take_typical(&mut notes);
    QuoteView {
        key,
        typical,
        scope,
        kind,
        retry_index,
        summary,
        asking: false,
        title: quote.title.clone(),
        lines: quote.lines.iter().map(line_json).collect(),
        contingent: quote.contingent.iter().map(line_json).collect(),
        extra: quote.extra.as_ref().map(line_json),
        total_micros: quote.total(),
        total: fmt_usd(quote.total()),
        free: quote.is_free(),
        money: None,
        after: None,
        skipped,
        notes,
    }
}

fn model_json(row: &ModelRow) -> Value {
    json!({
        "id": row.id, "label": row.label, "prompt_per_m": row.prompt_m,
        "output_per_m": row.output_m, "context": row.context,
    })
}

fn fit_json(report: &FitReport) -> Value {
    json!({
        "kind": kind_name(report.kind).0,
        "too_small": report.too_small.iter().map(|r| json!({"who": r.who, "model": r.model, "context": r.context})).collect::<Vec<_>>(),
        "needed": report.needed,
        "pack_tokens": report.pack_tokens,
        "swap_to": report.swap_to,
        "can_trim": report.can_trim,
        "has_tests": report.has_tests,
        "tests_cut": report.tests_cut,
    })
}

// ---- the hub ----

#[derive(Clone)]
pub struct HubConfig {
    pub members: Vec<Member>,
    /// Where `squad-prds/` and `squad-debates/` live.
    pub base: PathBuf,
    pub cap_usd: f64,
    /// Where the YOLO toggle is remembered (local mode only).
    pub yolo_file: Option<PathBuf>,
    /// The env file Squad read (`--env-file`), so debate defaults come from the same file.
    pub env_file: Option<PathBuf>,
    /// Folders the browser may name as a repository.
    pub allow: Vec<PathBuf>,
}

struct PendingDelta {
    target: String,
    field: &'static str,
    text: String,
}

struct Inner {
    state: WebState,
    seq: u64,
    quote_seq: u64,
    ring: VecDeque<Arc<SseEvent>>,
    ring_bytes: usize,
    pending: Option<PendingDelta>,
    live: broadcast::Sender<Arc<SseEvent>>,
    cmd: UnboundedSender<Cmd>,
    requests: VecDeque<(String, Value)>,
    notes_pending: Vec<String>,
    seats_pending: Option<crate::cli_seats::plan::SeatQuote>,
    seat_problems: Vec<(Kind, crate::engine::SeatProblem)>,
    answered_seats: std::collections::BTreeSet<String>,
    // YOLO bookkeeping, as in the terminal app.
    yolo_combine_sent: bool,
    yolo_blow_sent: bool,
    /// The combine being priced was asked for with questions.
    asking_requested: bool,
    /// Ask events still in flight after a cancel must not bring the questions back.
    ask_cancelled: bool,
    /// Every question call of this run; it outlives `state.ask`.
    ask_cost: Option<Cost>,
    yolo_last_fit: Option<String>,
    debate_yolo_run: bool,
    skip_pending: bool,
    // run.json
    saved_costs: RunCosts,
    code_info: Option<CodeInfo>,
    repo: Option<PathBuf>,
    /// What each writer's plan takes per run, smallest first; the second without the writers
    /// left out of this run.
    plan_rooms: Vec<(CliKind, u64)>,
    feature_rooms: Vec<(CliKind, u64)>,
    run_rooms: Option<Vec<(CliKind, u64)>>,
    /// The paths the run was narrowed to, so the folders box opens with them.
    code_only: Vec<String>,
    /// Characters and lines of the code just read, and its path when it is one file.
    code_size: (usize, usize),
    code_only_file: Option<String>,
    progress: Progress,
    // debate
    transcript: Vec<Turn>,
    verdict: Option<rules::Verdict>,
    debate_models: Option<[String; 2]>,
    debate_setup: Option<Setup>,
    debate_summary_text: Option<String>,
}

pub struct WebHub {
    inner: Mutex<Inner>,
    live: broadcast::Sender<Arc<SseEvent>>,
    ledger: SharedLedger,
    cfg: HubConfig,
    persist_yolo: bool,
    closing: std::sync::atomic::AtomicBool,
}

/// What a new subscriber gets before the live stream: either a replay or a fresh snapshot.
pub struct Subscription {
    pub first: Vec<Arc<SseEvent>>,
    pub live: broadcast::Receiver<Arc<SseEvent>>,
}

fn is_zero(value: &u64) -> bool {
    *value == 0
}

fn fresh_members(members: &[Member]) -> Vec<MemberView> {
    members
        .iter()
        .map(|m| MemberView {
            nick: m.nick.clone(),
            model: m.model.clone(),
            writer: StageView::idle(),
            attack: StageView::idle(),
        })
        .collect()
}

impl WebHub {
    /// Build the hub around an engine's channels and start the task that reads its events.
    pub fn start(
        cfg: HubConfig,
        cmd: UnboundedSender<Cmd>,
        mut events: tokio::sync::mpsc::UnboundedReceiver<Ev>,
        ledger: SharedLedger,
        yolo_on: bool,
        persist_yolo: bool,
    ) -> Arc<Self> {
        let (live, _) = broadcast::channel(4096);
        let state = WebState {
            revision: 0,
            seats_revision: 0,
            screen: "menu".into(),
            mode: "plan".into(),
            idea: String::new(),
            folder: None,
            yolo: YoloView {
                on: yolo_on,
                run: false,
                paused: false,
                cap_usd: cfg.cap_usd,
            },
            notice: None,
            seat_recovery: Vec::new(),
            seat_routes: Vec::new(),
            seats_config: None,
            members: fresh_members(&cfg.members),
            combine: StageView::idle(),
            ask: None,
            ask_micros: 0,
            blow: BlowView {
                rule: StageView::idle(),
                ..BlowView::default()
            },
            pack: None,
            fit: None,
            quote: None,
            pricing: None,
            finished: false,
            from_disk: false,
            earlier_micros: 0,
            session_micros: 0,
            debate: DebateView {
                status: "idle".into(),
                ..DebateView::default()
            },
            generation: 0,
            debate_defaults: {
                let d = rules::Defaults::from_env(&cfg.base, cfg.env_file.as_deref());
                json!({"a": d.ids[0], "b": d.ids[1], "judge": d.ids[2], "rounds": d.rounds})
            },
        };
        let progress = Progress {
            writers: vec![false; cfg.members.len()],
            ..Progress::default()
        };
        let hub = Arc::new(Self {
            inner: Mutex::new(Inner {
                state,
                seq: 0,
                quote_seq: 0,
                ring: VecDeque::new(),
                ring_bytes: 0,
                pending: None,
                live: live.clone(),
                cmd,
                requests: VecDeque::new(),
                notes_pending: Vec::new(),
                seats_pending: None,
                seat_problems: Vec::new(),
                answered_seats: Default::default(),
                yolo_combine_sent: false,
                yolo_blow_sent: false,
                asking_requested: false,
                ask_cancelled: false,
                ask_cost: None,
                yolo_last_fit: None,
                debate_yolo_run: false,
                skip_pending: false,
                saved_costs: RunCosts::default(),
                code_info: None,
                repo: None,
                plan_rooms: Vec::new(),
                feature_rooms: Vec::new(),
                run_rooms: None,
                code_only: Vec::new(),
                code_size: (0, 0),
                code_only_file: None,
                progress,
                transcript: Vec::new(),
                verdict: None,
                debate_models: None,
                debate_setup: None,
                debate_summary_text: None,
            }),
            live,
            ledger,
            cfg,
            persist_yolo,
            closing: std::sync::atomic::AtomicBool::new(false),
        });
        let pump = hub.clone();
        tokio::spawn(async move {
            while let Some(ev) = events.recv().await {
                pump.apply(ev);
            }
        });
        let ticker = Arc::downgrade(&hub);
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(std::time::Duration::from_millis(50));
            loop {
                tick.tick().await;
                let Some(hub) = ticker.upgrade() else { break };
                hub.lock().flush();
            }
        });
        hub
    }

    /// What the writers' plans take per run, smallest first.
    pub fn plan_rooms(&self) -> Vec<(CliKind, u64)> {
        self.lock().plan_rooms.clone()
    }

    /// The same for the run being priced now.
    pub fn run_rooms(&self) -> Vec<(CliKind, u64)> {
        self.lock().rooms().to_vec()
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn daily(&self) -> Value {
        let (spent, held) = self.ledger.lock().map_or((0, 0), |l| (l.spent(), l.held()));
        json!({
            "spent_micros": spent,
            "held_micros": held.min(spent),
            "spent": crate::app::fmt_spent(spent),
            "cap_usd": self.cfg.cap_usd,
        })
    }

    /// The whole state as JSON (`GET /api/state`, and the first event of a stream).
    pub fn snapshot(&self) -> Value {
        let mut inner = self.lock();
        inner.flush();
        let mut value = inner.snapshot_value();
        value["daily"] = self.daily();
        value
    }

    /// Open a stream: replay from `last_id` if the ring still has it, else send a snapshot.
    pub fn subscribe(&self, last_id: Option<u64>) -> Subscription {
        let mut inner = self.lock();
        inner.flush();
        let live = self.live.subscribe();
        let current = inner.seq;
        let mut first = Vec::new();
        let replay = last_id.filter(|id| *id <= current).and_then(|id| {
            let oldest = inner.ring.front().map_or(current + 1, |e| e.id);
            // Events strictly after `id` must all still be in the ring.
            (id + 1 >= oldest).then(|| {
                inner
                    .ring
                    .iter()
                    .filter(|e| e.id > id)
                    .cloned()
                    .collect::<Vec<_>>()
            })
        });
        match replay {
            Some(events) => first = events,
            None => {
                let name = if last_id.is_some() {
                    "resync"
                } else {
                    "snapshot"
                };
                let mut data = inner.snapshot_value();
                data["daily"] = self.daily();
                first.push(Arc::new(SseEvent {
                    id: current,
                    name,
                    data,
                }));
            }
        }
        Subscription { first, live }
    }

    /// A fresh snapshot event for a subscriber that fell behind.
    pub fn resync_event(&self) -> Arc<SseEvent> {
        let mut inner = self.lock();
        inner.flush();
        let mut data = inner.snapshot_value();
        data["daily"] = self.daily();
        Arc::new(SseEvent {
            id: inner.seq,
            name: "resync",
            data,
        })
    }

    // ---- browser actions ----

    /// Stop taking actions, drop any pending price, and stop what is running.
    pub fn shutdown(&self) {
        self.closing
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let s = self.lock();
        s.send(Cmd::Decline);
        s.send(Cmd::Debate(DebateCmd::Decline));
        s.send(Cmd::Debate(DebateCmd::Stop));
        let live: Vec<usize> = s
            .state
            .members
            .iter()
            .enumerate()
            .filter(|(_, m)| m.writer.live())
            .map(|(i, _)| i)
            .collect();
        for i in live {
            s.send(Cmd::SkipMember(i));
        }
    }

    pub fn dispatch(&self, request: ActionRequest) -> Result<Value, HubError> {
        if self.closing.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(HubError::Conflict("Squad web is shutting down.".into()));
        }
        let mut inner = self.lock();
        if let Some(id) = &request.request_id
            && let Some((_, cached)) = inner.requests.iter().find(|(k, _)| k == id)
        {
            return Ok(cached.clone());
        }
        inner.flush();
        if let Some(expected) = request.expected_revision
            && expected != inner.seq
        {
            return Err(HubError::Conflict(format!(
                "The screen changed (revision {} is now {}). Look again, then repeat.",
                expected, inner.seq
            )));
        }
        let result = self.act(&mut inner, request.action)?;
        if let Some(id) = request.request_id {
            inner.requests.push_back((id, result.clone()));
            if inner.requests.len() > REQUEST_CACHE {
                inner.requests.pop_front();
            }
        }
        Ok(result)
    }

    fn act(&self, s: &mut Inner, action: WebAction) -> Result<Value, HubError> {
        let ok = || Ok(json!({"ok": true}));
        if s.state.seats_config.is_some()
            && !matches!(
                &action,
                WebAction::SeatsConfigure { .. } | WebAction::SeatsReload
            )
        {
            return Err(HubError::Conflict(
                "Finish the Seats walkthrough or choose Back / Esc (recommended), then continue."
                    .into(),
            ));
        }
        match action {
            action @ (WebAction::SeatsConfigure { .. } | WebAction::SeatsReload) => {
                if !self.persist_yolo {
                    return Err(HubError::Conflict(
                        "Seat setup is only available on the machine running Squad".into(),
                    ));
                }
                if s.state.seats_config.is_some()
                    && matches!(
                        &action,
                        WebAction::SeatsConfigure {
                            command: crate::cli_seats::walkthrough::Action::Open
                        }
                    )
                {
                    return Err(HubError::Conflict("CLI seats is already open. Continue this draft (recommended), or Back / Esc without saving.".into()));
                }
                if s.state.pricing.is_some()
                    || s.state.quote.is_some()
                    || s.state
                        .members
                        .iter()
                        .any(|m| m.writer.live() || m.attack.live())
                    || s.state.combine.live()
                    || s.asking()
                    || s.state.blow.rule.live()
                    || matches!(s.state.debate.status.as_str(), "running" | "pricing")
                {
                    return Err(HubError::Conflict("Finish or decline the current quote/run, then open Seats; Back returns to Squad.".into()));
                }
                s.send(match action {
                    WebAction::SeatsConfigure { command } => Cmd::SeatsConfigure(command),
                    _ => Cmd::SeatsReload,
                });
                ok()
            }
            WebAction::SeatRecover { seat, action, path } => {
                use crate::engine::{RecoveryAction, RecoveryResolution, SeatCommand};
                let (phase, problem) = s
                    .seat_problems
                    .iter()
                    .find(|(_, p)| p.seat == seat && !s.answered_seats.contains(&seat))
                    .cloned()
                    .ok_or_else(|| {
                        HubError::Conflict(
                            "This seat no longer needs attention. Look again.".into(),
                        )
                    })?;
                let choices = s.choices(phase, &problem);
                if !choices.iter().any(|o| o.action == action) {
                    return Err(HubError::Bad(
                        "That recovery choice is unavailable. Choose one shown, or Back.".into(),
                    ));
                }
                match problem.resolve(phase, action) {
                    RecoveryResolution::Command(cmd) => s.send(cmd),
                    RecoveryResolution::Notice(text) => {
                        s.state.notice = Some(text);
                        s.emit_state_changed("seat_guidance");
                        return ok();
                    }
                    RecoveryResolution::EnterPath => {
                        let Some(path) = path.filter(|p| !p.trim().is_empty()) else {
                            return Err(HubError::Bad(
                                "Enter the absolute binary path, or choose Back.".into(),
                            ));
                        };
                        if !Path::new(&path).is_absolute() {
                            return Err(HubError::Bad(
                                "Use an absolute binary path, or choose Back.".into(),
                            ));
                        }
                        s.send(Cmd::Seat(SeatCommand::Pin {
                            kind: phase,
                            cli: problem.kind,
                            path: path.into(),
                        }));
                    }
                    RecoveryResolution::LimitPaths => {
                        s.open_folders(problem.kind);
                        return ok();
                    }
                    RecoveryResolution::Back => {}
                }
                if matches!(
                    action,
                    RecoveryAction::Back | RecoveryAction::LeaveFailed | RecoveryAction::Cancel
                ) {
                    s.seat_problems.retain(|(_, p)| p.seat != seat);
                }
                s.answered_seats.insert(seat.clone());
                s.state.seat_recovery.retain(|p| p["seat"] != seat);
                s.state.notice = None;
                if !matches!(
                    action,
                    RecoveryAction::Back | RecoveryAction::LeaveFailed | RecoveryAction::Cancel
                ) {
                    s.state.pricing = Some(kind_name(phase).0);
                }
                s.emit_state_changed("seat_recovery");
                ok()
            }
            WebAction::Submit { idea } => {
                let idea = idea.trim().to_owned();
                if idea.is_empty() {
                    return Err(HubError::Bad("Type your idea first.".into()));
                }
                s.require_idle()?;
                s.new_run(&self.cfg, Mode::Plan, idea.clone());
                s.state.yolo.run = s.state.yolo.on;
                s.send(Cmd::Submit(idea));
                s.emit_state_changed("submitted");
                ok()
            }
            WebAction::SubmitCode {
                mode,
                repo,
                feature,
                use_earlier_review,
            } => {
                s.require_idle()?;
                let mode = match mode.as_str() {
                    "review" => Mode::Review,
                    "feature" => Mode::Feature,
                    "design" => Mode::Design,
                    _ => {
                        return Err(HubError::Bad(
                            "mode must be review, feature or design.".into(),
                        ));
                    }
                };
                if mode == Mode::Design {
                    // The page address is checked here so a typo is a plain message, not a failed run.
                    let url = crate::design::validate_url(&feature).map_err(HubError::Bad)?;
                    crate::design::refuse_metadata_host(&url).map_err(HubError::Bad)?;
                    let root = if repo.trim().is_empty() {
                        PathBuf::new()
                    } else {
                        super::paths::confine_repo(&repo, &self.cfg.base, &self.cfg.allow)
                            .map_err(HubError::Forbidden)?
                    };
                    s.require_idle()?;
                    s.new_run(&self.cfg, mode, format!("Design review of {url}"));
                    s.repo = (!root.as_os_str().is_empty()).then(|| root.clone());
                    s.state.yolo.run = s.state.yolo.on;
                    s.send(Cmd::SubmitCode(CodeJob {
                        mode,
                        repo: root,
                        opts: crate::codepack::PackOptions::default(),
                        feature: url,
                        context: None,
                    }));
                    s.emit_state_changed("submitted");
                    return ok();
                }
                let root = super::paths::confine_repo(&repo, &self.cfg.base, &self.cfg.allow)
                    .map_err(HubError::Forbidden)?;
                let feature = feature.trim().to_owned();
                if mode == Mode::Feature && feature.is_empty() {
                    return Err(HubError::Bad("Describe the feature first.".into()));
                }
                let context = (mode == Mode::Feature && use_earlier_review)
                    .then(|| crate::codepack::find_review_prd(&self.cfg.base, &root))
                    .flatten()
                    .and_then(|p| std::fs::read_to_string(p).ok());
                let idea = if mode == Mode::Review {
                    format!(
                        "Code review of the repository `{}`",
                        root.file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default()
                    )
                } else {
                    feature.clone()
                };
                s.new_run(&self.cfg, mode, idea);
                s.repo = Some(root.clone());
                s.state.yolo.run = s.state.yolo.on;
                s.send(Cmd::SubmitCode(CodeJob {
                    mode,
                    repo: root,
                    opts: crate::codepack::PackOptions::default(),
                    feature,
                    context,
                }));
                s.emit_state_changed("submitted");
                ok()
            }
            WebAction::Approve { key } => {
                s.take_quote("run", key)?;
                s.approve_now(false);
                ok()
            }
            WebAction::Decline { key } => {
                let quote = s.take_quote("run", key)?;
                s.send(Cmd::Decline);
                s.declined(&quote);
                ok()
            }
            action @ (WebAction::PrepareCombine | WebAction::PrepareCombineAsking) => {
                // "Skip the questions" prices again in place of the price that included them.
                let skip = matches!(action, WebAction::PrepareCombine)
                    && s.state.quote.as_ref().is_some_and(|q| q.asking);
                if !skip {
                    s.require_no_quote()?;
                }
                s.require_no_questions()?;
                // Priced or approved and not finished: a second one would overwrite its PRD.
                if !skip && s.state.combine.live() {
                    return Err(HubError::Conflict(
                        "A combine is already running. Wait for it to finish.".into(),
                    ));
                }
                if s.state
                    .members
                    .iter()
                    .filter(|m| m.writer.status == "done")
                    .count()
                    < 2
                {
                    return Err(HubError::Bad(
                        "Combining needs at least two finished PRDs.".into(),
                    ));
                }
                let cmd = s.combine_cmd(matches!(action, WebAction::PrepareCombineAsking));
                s.send(cmd);
                if skip {
                    s.state.quote = None;
                    s.state.pricing = Some(kind_name(Kind::Combine).0);
                    s.emit_state_changed("repricing");
                }
                ok()
            }
            WebAction::Decide { key, answers } => {
                let Some(ask) = s.state.ask.as_ref().filter(|a| a.status == "waiting") else {
                    return Err(HubError::Conflict(
                        "No questions are waiting (they were already answered). Nothing was sent."
                            .into(),
                    ));
                };
                require_round(ask, key)?;
                check_answers(&ask.questions, &answers)?;
                s.send(Cmd::Decide(answers.clone()));
                s.state.ask = Some(AskView {
                    questions: ask.questions.clone(),
                    answers,
                    ..AskView::new(key, "decided")
                });
                s.emit_state_changed("ask");
                ok()
            }
            WebAction::CancelCombine { key } => {
                let Some(ask) = s.state.ask.as_ref().filter(|a| a.open()) else {
                    return Err(HubError::Conflict(
                        "There are no questions to cancel. Nothing changed.".into(),
                    ));
                };
                require_round(ask, key)?;
                s.send(Cmd::Decline);
                s.state.ask = None;
                s.ask_cancelled = true;
                s.emit_state_changed("ask");
                ok()
            }
            WebAction::PrepareBlow => {
                s.require_no_quote()?;
                s.require_no_questions()?;
                if s.state.combine.status != "done" {
                    return Err(HubError::Bad(
                        "Blow it up needs the Ultimate PRD first.".into(),
                    ));
                }
                s.send(Cmd::PrepareBlow);
                ok()
            }
            WebAction::PrepareRetry { index } => {
                s.require_no_quote()?;
                s.require_no_questions()?;
                if s.state
                    .members
                    .get(index)
                    .is_none_or(|m| m.writer.status != "failed")
                {
                    return Err(HubError::Bad("Only a failed writer can be retried.".into()));
                }
                s.send(Cmd::PrepareRetry(index));
                ok()
            }
            WebAction::SkipMember { index } => {
                if s.state.members.get(index).is_none_or(|m| !m.writer.live()) {
                    return Err(HubError::Bad("That writer is not running.".into()));
                }
                s.skip_pending = true;
                s.send(Cmd::SkipMember(index));
                ok()
            }
            WebAction::FitSwap => {
                s.take_fit()?;
                s.send(Cmd::FitSwap);
                ok()
            }
            WebAction::FitNoTests => {
                s.take_fit()?;
                s.send(Cmd::FitNoTests);
                ok()
            }
            WebAction::FitPaths { paths } => {
                s.take_fit()?;
                s.code_only = paths.clone();
                s.send(Cmd::FitPaths(paths));
                ok()
            }
            WebAction::Yolo { on } => {
                s.state.yolo.on = on;
                if !on {
                    s.clear_yolo_run();
                    s.debate_yolo_run = false;
                }
                s.state.notice = None;
                if self.persist_yolo
                    && let Some(file) = &self.cfg.yolo_file
                    && let Err(e) = crate::config::save_yolo(file, on)
                {
                    s.state.notice =
                        Some(format!("YOLO changed, but could not be remembered: {e}"));
                }
                s.emit_state_changed("yolo");
                ok()
            }
            WebAction::YoloPause => {
                if s.state.yolo.run {
                    s.state.yolo.run = false;
                    s.state.yolo.paused = true;
                }
                s.emit_state_changed("yolo");
                ok()
            }
            WebAction::YoloResume => {
                if !s.state.yolo.on {
                    s.clear_yolo_run();
                } else if s.state.yolo.paused {
                    // Only a run that was paused can be resumed; a run started with YOLO off
                    // keeps waiting for a person at every price.
                    s.state.yolo.paused = false;
                    s.state.yolo.run = true;
                    s.state.notice = None;
                    s.yolo_advance();
                }
                s.emit_state_changed("yolo");
                ok()
            }
            WebAction::Open { folder } => {
                s.require_idle()?;
                let rel = Path::new(&folder)
                    .strip_prefix(&self.cfg.base)
                    .map_or_else(|_| folder.clone(), |p| p.display().to_string());
                let path =
                    super::paths::confine_artifact(&self.cfg.base, &rel).map_err(
                        |why| match why {
                            super::paths::NoArtifact::Missing(m)
                            | super::paths::NoArtifact::Refused(m) => HubError::Forbidden(m),
                        },
                    )?;
                let nicks: Vec<String> = self.cfg.members.iter().map(|m| m.nick.clone()).collect();
                let run = files::load_run(&path, &nicks, None).map_err(HubError::Bad)?;
                s.open_saved(&self.cfg, run);
                ok()
            }
            WebAction::Reset => {
                s.require_idle()?;
                s.send(Cmd::Decline);
                s.reset(&self.cfg);
                ok()
            }
            WebAction::DebateCatalog => {
                s.send(Cmd::Debate(DebateCmd::Catalog));
                ok()
            }
            WebAction::DebatePrepare {
                prompt,
                a,
                b,
                judge,
                rounds,
            } => {
                s.require_idle()?;
                let prompt = prompt.trim().to_owned();
                if prompt.is_empty() {
                    return Err(HubError::Bad("Type the question first.".into()));
                }
                let defaults =
                    rules::Defaults::from_env(&self.cfg.base, self.cfg.env_file.as_deref());
                let setup = Setup {
                    prompt,
                    a: a.unwrap_or_else(|| defaults.ids[0].clone()),
                    b: b.unwrap_or_else(|| defaults.ids[1].clone()),
                    judge: judge.unwrap_or_else(|| defaults.ids[2].clone()),
                    rounds: rounds.unwrap_or(defaults.rounds),
                };
                if setup.a == setup.b {
                    return Err(HubError::Bad("Pick two different debaters.".into()));
                }
                if !(1..=10).contains(&setup.rounds) {
                    return Err(HubError::Bad("Rounds must be 1 to 10.".into()));
                }
                s.new_debate(&self.cfg, setup.clone());
                s.debate_yolo_run = s.state.yolo.on;
                let id = crate::debate::runner::next_id();
                s.state.debate.id = id;
                s.state.debate.status = "pricing".into();
                s.send(Cmd::Debate(DebateCmd::Prepare(setup, id)));
                s.emit_state_changed("debate");
                ok()
            }
            WebAction::DebateApprove { key } => {
                let quote = s.take_quote("debate", key)?;
                s.approve_debate(quote.summary);
                ok()
            }
            WebAction::DebateDecline { key } => {
                let quote = s.take_quote("debate", key)?;
                s.send(Cmd::Debate(DebateCmd::Decline));
                s.state.debate.status = if quote.summary { "finished" } else { "idle" }.into();
                if !quote.summary {
                    s.state.screen = "menu".into();
                }
                s.state.notice = Some("Cancelled. Nothing was sent.".into());
                s.emit_state_changed("debate");
                ok()
            }
            WebAction::DebateDecide { decision, key } => {
                if let Some(recovery) = &s.state.debate.recovery {
                    if decision != "stop"
                        && key.map(|key| json!(key)).as_ref() != Some(&recovery["key"])
                    {
                        return Err(HubError::Conflict(
                            "This debate question changed. Review the current choices.".into(),
                        ));
                    }
                    if !recovery["decisions"]
                        .as_array()
                        .is_some_and(|a| a.iter().any(|v| v.as_str() == Some(decision.as_str())))
                    {
                        return Err(HubError::Bad(
                            "Choose a listed debate recovery action.".into(),
                        ));
                    }
                    let summary = recovery["role"].as_str() == Some("summary");
                    s.state.debate.recovery = None;
                    s.state.debate.recovery_pending = true;
                    if decision == "stop" {
                        s.send(Cmd::Debate(DebateCmd::Stop));
                        s.state.debate.status = if summary { "finished" } else { "stopped" }.into();
                        s.state.debate.recovery_pending = false;
                        s.state.debate.id = crate::debate::runner::next_id();
                        s.emit_state_changed("debate");
                        return ok();
                    }
                } else if s.state.debate.recovery_pending
                    || matches!(decision.as_str(), "consent" | "recheck" | "back")
                {
                    return Err(HubError::Bad(
                        "No debate recovery is awaiting that choice.".into(),
                    ));
                }
                let decision = match decision.as_str() {
                    "consent" => Decision::Consent,
                    "back" => Decision::Back,
                    "recheck" => Decision::Recheck,
                    "retry" => Decision::Retry,
                    "fallback" => Decision::Fallback,
                    "end" => Decision::EndAndJudge,
                    _ => {
                        return Err(HubError::Bad(
                            "decision must be retry, fallback or end.".into(),
                        ));
                    }
                };
                s.send(Cmd::Debate(DebateCmd::Decide(decision)));
                s.emit_state_changed("debate");
                ok()
            }
            WebAction::DebateStop => {
                s.state.debate.id = crate::debate::runner::next_id();
                s.state.debate.recovery = None;
                s.state.debate.recovery_pending = false;
                s.send(Cmd::Debate(DebateCmd::Stop));
                s.debate_yolo_run = false;
                s.state.debate.status = "stopped".into();
                s.emit_state_changed("debate");
                ok()
            }
            WebAction::DebateSummary => {
                s.require_no_quote()?;
                let setup = s
                    .debate_setup
                    .clone()
                    .ok_or_else(|| HubError::Bad("There is no debate to summarize.".into()))?;
                if s.transcript.is_empty() {
                    return Err(HubError::Bad("Nothing was argued yet.".into()));
                }
                let id = crate::debate::runner::next_id();
                s.state.debate.id = id;
                s.state.debate.status = "pricing".into();
                s.debate_yolo_run = s.state.yolo.on;
                s.send(Cmd::Debate(DebateCmd::PrepareSummary(
                    SummaryJob {
                        prompt: setup.prompt.clone(),
                        rounds: s.transcript.last().map_or(setup.rounds, |t| t.round),
                        transcript: s.transcript.clone(),
                        ruling: s
                            .verdict
                            .as_ref()
                            .map(|v| v.raw.clone())
                            .unwrap_or_default(),
                    },
                    id,
                )));
                s.emit_state_changed("debate");
                ok()
            }
            WebAction::DebateSave => {
                let paths = s.save_debate(&self.cfg).map_err(HubError::Bad)?;
                s.emit_state_changed("debate");
                Ok(json!({"ok": true, "saved": paths}))
            }
        }
    }

    // ---- engine events ----

    pub fn apply(&self, mut ev: Ev) {
        if !self.persist_yolo && matches!(&ev, Ev::SeatsConfig(_)) {
            return;
        }
        let mut s = self.lock();
        // The engine says PRD; the terminal rewords it in the review modes, so does this.
        price_words::event(Mode::from_key(&s.state.mode), &mut ev);
        s.apply(&self.cfg, ev);
        let spent = s.spent();
        s.state.session_micros = spent;
    }
}

impl Inner {
    fn send(&self, cmd: Cmd) {
        let _ = self.cmd.send(cmd);
    }

    fn spent(&self) -> Micros {
        let st = &self.state;
        let members: Micros = st
            .members
            .iter()
            .map(|m| m.writer.spent() + m.attack.spent())
            .sum();
        let ask = self.ask_cost.as_ref().map_or(0, |c| c.micros);
        members + st.combine.spent() + st.blow.rule.spent() + ask
    }

    fn snapshot_value(&self) -> Value {
        let mut v = serde_json::to_value(&self.state).unwrap_or(Value::Null);
        v["revision"] = json!(self.seq);
        v
    }

    // ---- emitting ----

    fn push(&mut self, name: &'static str, data: Value) {
        self.flush();
        self.push_raw(name, data);
    }

    fn push_raw(&mut self, name: &'static str, data: Value) {
        self.seq += 1;
        self.state.revision = self.seq;
        let event = Arc::new(SseEvent {
            id: self.seq,
            name,
            data,
        });
        self.ring_bytes += event.size();
        self.ring.push_back(event.clone());
        while self.ring.len() > RING_EVENTS || self.ring_bytes > RING_BYTES {
            match self.ring.pop_front() {
                Some(old) => self.ring_bytes = self.ring_bytes.saturating_sub(old.size()),
                None => break,
            }
        }
        let _ = self.live.send(event);
    }

    /// Send the text that has been collecting for up to 50 ms as one event.
    fn flush(&mut self) {
        if let Some(p) = self.pending.take() {
            self.push_raw(
                "delta",
                json!({"target": p.target, "field": p.field, "text": p.text}),
            );
        }
    }

    fn delta(&mut self, target: &str, field: &'static str, text: &str) {
        if let Some(p) = &mut self.pending
            && p.target == target
            && p.field == field
        {
            p.text.push_str(text);
            return;
        }
        self.flush();
        self.pending = Some(PendingDelta {
            target: target.to_owned(),
            field,
            text: text.to_owned(),
        });
    }

    fn emit_state_changed(&mut self, why: &str) {
        let mut data = self.snapshot_value();
        data["why"] = json!(why);
        self.push("state", data);
    }

    fn emit_stage(&mut self, target: &str, with_text: bool) {
        let stage = self.stage_ref(target).map(|s| s.meta(with_text));
        if let Some(stage) = stage {
            self.push("stage", json!({"target": target, "stage": stage}));
        }
    }

    fn stage_ref(&self, target: &str) -> Option<&StageView> {
        let st = &self.state;
        match target.split_once(':') {
            Some(("member", i)) => st.members.get(i.parse::<usize>().ok()?).map(|m| &m.writer),
            Some(("attack", i)) => st.members.get(i.parse::<usize>().ok()?).map(|m| &m.attack),
            Some(("turn", i)) => st
                .debate
                .turns
                .get(i.parse::<usize>().ok()?)
                .map(|t| &t.stage),
            None => match target {
                "combine" => Some(&st.combine),
                "blow" => Some(&st.blow.rule),
                "judge" => Some(&st.debate.judge),
                "summary" => Some(&st.debate.summary),
                _ => None,
            },
            _ => None,
        }
    }

    fn stage_mut(&mut self, target: &str) -> Option<&mut StageView> {
        let st = &mut self.state;
        match target.split_once(':') {
            Some(("member", i)) => st
                .members
                .get_mut(i.parse::<usize>().ok()?)
                .map(|m| &mut m.writer),
            Some(("attack", i)) => st
                .members
                .get_mut(i.parse::<usize>().ok()?)
                .map(|m| &mut m.attack),
            Some(("turn", i)) => st
                .debate
                .turns
                .get_mut(i.parse::<usize>().ok()?)
                .map(|t| &mut t.stage),
            None => match target {
                "combine" => Some(&mut st.combine),
                "blow" => Some(&mut st.blow.rule),
                "judge" => Some(&mut st.debate.judge),
                "summary" => Some(&mut st.debate.summary),
                _ => None,
            },
            _ => None,
        }
    }

    // ---- guards ----

    fn busy(&self) -> bool {
        let st = &self.state;
        st.members
            .iter()
            .any(|m| m.writer.live() || m.attack.live())
            || st.combine.live()
            || self.asking()
            || st.blow.rule.live()
            || st.pricing.is_some()
            || st.quote.is_some()
            || matches!(
                st.debate.status.as_str(),
                "pricing" | "consent" | "running" | "summarizing"
            )
    }

    /// The question call is running or its answers are awaited.
    fn asking(&self) -> bool {
        self.state.ask.as_ref().is_some_and(AskView::open)
    }

    fn require_no_questions(&self) -> Result<(), HubError> {
        if self.asking() {
            Err(HubError::Conflict(
                "The Squad Leader's questions come first. Answer them or cancel the combine."
                    .into(),
            ))
        } else {
            Ok(())
        }
    }

    fn require_idle(&self) -> Result<(), HubError> {
        if self.busy() {
            Err(HubError::Conflict(
                "Something is still running or waiting for your approval. Finish or cancel it first.".into(),
            ))
        } else {
            Ok(())
        }
    }

    fn require_no_quote(&self) -> Result<(), HubError> {
        if self.state.quote.is_some() || self.state.pricing.is_some() {
            Err(HubError::Conflict(
                "A price is already waiting for your answer.".into(),
            ))
        } else {
            Ok(())
        }
    }

    /// Take the pending quote if `key` is exactly its key. Anything else changes nothing and
    /// sends nothing to the engine.
    fn take_quote(&mut self, scope: &'static str, key: QuoteKey) -> Result<QuoteView, HubError> {
        match &self.state.quote {
            Some(q) if q.scope == scope && q.key == key => {
                let q = self.state.quote.take();
                self.state.pricing = None;
                q.ok_or_else(|| HubError::Conflict("No price is waiting.".into()))
            }
            Some(_) => Err(HubError::Conflict(
                "That price is out of date: a newer one is on screen. Nothing was sent.".into(),
            )),
            None => Err(HubError::Conflict(
                "No price is waiting (it was already answered). Nothing was sent.".into(),
            )),
        }
    }

    fn take_fit(&mut self) -> Result<(), HubError> {
        if self.state.fit.take().is_none() {
            return Err(HubError::Conflict("No fit check is waiting.".into()));
        }
        self.push("fit", json!({"fit": Value::Null}));
        Ok(())
    }

    // ---- too big for a plan seat ----

    /// A seat's ways out, with the terminal's folders choice when a writer refused the code
    /// before the run started, so reading less of it can help.
    fn choices(&self, phase: Kind, p: &SeatProblem) -> Vec<RecoveryOption> {
        let mut options = p.stage_choices(phase, phase == Kind::Members);
        let trim = p.outcome == CliOutcome::TooBig
            && p.seat != "leader"
            && phase == Kind::Members
            && self.state.folder.is_none()
            && (self.state.mode == Mode::Review.key() || self.state.mode == Mode::Feature.key());
        if !trim {
            return options;
        }
        // The one file in the pack is over that seat's room by itself.
        let alone = self.code_only_file.is_some()
            && self
                .rooms()
                .iter()
                .any(|(kind, room)| *kind == p.kind && code_tokens(*kind, self.code_size) > *room);
        let label = if alone {
            "Choose other files (type-ahead)"
        } else {
            "Limit to some folders or files (type-ahead)"
        };
        options.retain(|o| o.action != RecoveryAction::Back);
        options.iter_mut().for_each(|o| o.recommended = false);
        options.insert(
            0,
            RecoveryOption::suggested(label, RecoveryAction::LimitPaths),
        );
        options.push(RecoveryOption::new("Back", RecoveryAction::Back));
        options
    }

    fn rooms(&self) -> &[(CliKind, u64)] {
        self.run_rooms.as_deref().unwrap_or({
            if self.state.mode == Mode::Feature.key() {
                &self.feature_rooms
            } else {
                &self.plan_rooms
            }
        })
    }

    /// What the folders box plans for, as the terminal does: the smallest room among the
    /// writers that refused this code or would refuse it.
    fn plan_size(&self, refused: CliKind) -> PlanSize {
        let rooms = self.rooms();
        let too_small: Vec<_> = rooms
            .iter()
            .filter(|(kind, room)| {
                *kind == refused
                    || code_tokens(*kind, self.code_size) > *room
                    || self
                        .seat_problems
                        .iter()
                        .any(|(_, p)| p.kind == *kind && p.outcome == CliOutcome::TooBig)
            })
            .copied()
            .collect();
        let seat = too_small.iter().min_by_key(|(_, room)| *room).copied();
        PlanSize {
            code_tokens: code_tokens(seat.map_or(refused, |s| s.0), self.code_size),
            seat,
            smallest: too_small.len() > 1,
            rooms: rooms.to_vec(),
        }
    }

    /// Swap the seat's choices for the folders box.
    fn open_folders(&mut self, refused: CliKind) {
        let lines = self.plan_size(refused).lines();
        self.seat_problems.clear();
        self.state.seat_recovery.clear();
        self.state.pricing = None;
        self.state.notice = None;
        let view = json!({
            "plans": lines, "typed": self.code_only.join(", "), "can_trim": true, "has_tests": false, "tests_cut": 0,
            "needed": 0, "pack_tokens": 0, "too_small": [], "swap_to": [],
        });
        self.state.fit = Some(view);
        // Where the fit check is drawn.
        self.state.screen = "run".into();
        self.emit_state_changed("seat_paths");
    }

    // ---- run lifecycle ----

    fn clear_yolo_run(&mut self) {
        self.state.yolo.run = false;
        self.state.yolo.paused = false;
        self.yolo_combine_sent = false;
        self.yolo_blow_sent = false;
    }

    fn new_run(&mut self, cfg: &HubConfig, mode: Mode, idea: String) {
        self.state.generation += 1;
        self.clear_yolo_run();
        self.state.screen = "run".into();
        self.state.mode = mode.key().into();
        self.state.idea = idea;
        self.state.folder = None;
        self.state.notice = None;
        // Routes describe the run being started; a stale list would label OpenRouter writers as CLI seats.
        self.state.seat_routes.clear();
        self.state.members = fresh_members(&cfg.members);
        self.state.combine = StageView::idle();
        self.state.ask = None;
        self.state.ask_micros = 0;
        self.asking_requested = false;
        self.ask_cancelled = false;
        self.ask_cost = None;
        self.state.blow = BlowView {
            rule: StageView::idle(),
            ..BlowView::default()
        };
        self.state.pack = None;
        self.state.fit = None;
        self.code_only.clear();
        self.state.quote = None;
        self.state.finished = false;
        self.state.from_disk = false;
        self.state.earlier_micros = 0;
        self.state.debate = DebateView {
            status: "idle".into(),
            ..DebateView::default()
        };
        self.state.pricing = Some("members".into());
        self.saved_costs = RunCosts::default();
        self.code_info = None;
        self.repo = None;
        self.run_rooms = None;
        self.skip_pending = false;
        self.yolo_last_fit = None;
        self.seat_problems.clear();
        self.answered_seats.clear();
        self.state.seat_recovery.clear();
        self.notes_pending.clear();
        self.seats_pending = None;
        self.progress = Progress {
            writers: vec![false; cfg.members.len()],
            ..Progress::default()
        };
    }

    fn reset(&mut self, cfg: &HubConfig) {
        self.new_run(cfg, Mode::Plan, String::new());
        self.state.screen = "menu".into();
        self.state.pricing = None;
        self.emit_state_changed("reset");
    }

    fn new_debate(&mut self, cfg: &HubConfig, setup: Setup) {
        self.new_run(cfg, Mode::Plan, String::new());
        self.state.screen = "debate".into();
        self.state.pricing = None;
        self.transcript.clear();
        self.verdict = None;
        self.debate_models = Some([setup.a.clone(), setup.b.clone()]);
        self.debate_summary_text = None;
        self.state.debate.setup = Some(json!({
            "prompt": setup.prompt, "a": setup.a, "b": setup.b,
            "judge": setup.judge, "rounds": setup.rounds,
            "positions": {
                "a": rules::positions(&setup.prompt).a,
                "b": rules::positions(&setup.prompt).b,
            },
        }));
        self.debate_setup = Some(setup);
    }

    fn open_saved(&mut self, cfg: &HubConfig, run: files::SavedRun) {
        self.new_run(cfg, Mode::Plan, run.idea.clone());
        self.state.pricing = None;
        self.state.from_disk = true;
        self.state.folder = Some(path_text(&run.dir.path));
        for (i, plan) in run.plans.iter().enumerate() {
            if let (Some(file), Some(m)) = (plan, self.state.members.get_mut(i)) {
                m.writer.status = "done".into();
                m.writer.text = file.text.clone();
                m.writer.path = Some(path_text(&file.path));
            }
        }
        if let Some(u) = &run.ultimate {
            self.state.combine.status = "done".into();
            self.state.combine.text = u.text.clone();
            self.state.combine.path = Some(path_text(&u.path));
        }
        if let Some(v2) = &run.v2 {
            self.state.blow.rule.status = "done".into();
            self.state.blow.v2 = Some(v2.text.clone());
            self.state.blow.v2_path = Some(path_text(&v2.path));
        }
        if let Some(f) = &run.findings {
            for m in &mut self.state.members {
                if let Some(reason) = files::sat_out(&f.text, Some(&f.path), &m.nick) {
                    m.attack.sat_out(reason);
                }
            }
            self.state.blow.findings = Some(f.text.clone());
            self.state.blow.findings_path = Some(path_text(&f.path));
        }
        if let Some(costs) = &run.costs {
            self.state.earlier_micros = costs.total_micros;
            self.state.blow.tally = costs.blow;
            self.code_info = costs.code.clone();
            if let Some(code) = &costs.code {
                self.state.mode = code.mode.clone();
            }
        }
        self.saved_costs = run.costs.clone().unwrap_or_default();
        self.send(Cmd::Restore(Box::new(Restore {
            idea: run.idea.clone(),
            dir: run.dir.clone(),
            plans: run
                .plans
                .iter()
                .map(|p| p.as_ref().map(|f| f.text.clone()))
                .collect(),
            ultimate: run.ultimate.as_ref().map(|f| f.text.clone()),
        })));
        self.emit_state_changed("opened");
    }

    fn approve_now(&mut self, auto: bool) {
        self.send(Cmd::Approve);
        self.ask_cancelled = false;
        self.state.from_disk = false;
        self.skip_pending = false;
        self.push("approved", json!({"auto": auto}));
    }

    fn approve_debate(&mut self, summary: bool) {
        self.send(Cmd::Debate(DebateCmd::Approve));
        self.state.debate.status = if summary { "summarizing" } else { "running" }.into();
        self.push("approved", json!({"auto": false, "debate": true}));
    }

    fn declined(&mut self, quote: &QuoteView) {
        self.state.notice = Some("Cancelled. Nothing was sent.".into());
        self.clear_yolo_run();
        match quote.kind.as_str() {
            "members" => {
                self.state.screen = "idea".into();
                self.state.pricing = None;
            }
            "combine" => self.state.combine = StageView::idle(),
            "blow" => self.state.blow.rule = StageView::idle(),
            _ => {}
        }
        self.emit_state_changed("declined");
    }

    // ---- YOLO, as the terminal app does it ----

    fn auto_approves(&self, kind: Kind) -> bool {
        self.state.yolo.on
            && self.state.yolo.run
            && matches!(kind, Kind::Members | Kind::Combine | Kind::Blow)
    }

    fn yolo_stop(&mut self, why: &str) {
        self.yolo_combine_sent = false;
        self.yolo_blow_sent = false;
        if self.state.yolo.run {
            self.state.yolo.run = false;
            self.state.notice = Some(why.to_owned());
        }
    }

    fn unlocked(&self) -> bool {
        self.state
            .members
            .iter()
            .filter(|m| m.writer.status == "done")
            .count()
            >= 2
    }

    fn yolo_advance(&mut self) {
        if !self.state.yolo.run || self.busy() {
            return;
        }
        if self.state.combine.status == "done" {
            match self.state.blow.rule.status.as_str() {
                "idle" if !self.yolo_blow_sent => {
                    self.yolo_blow_sent = true;
                    self.send(Cmd::PrepareBlow);
                }
                "done" => {
                    self.state.yolo.run = false;
                    self.state.finished = true;
                    self.push("finale", json!({"doc": if self.state.blow.v2.is_some() { "v2" } else { "ultimate" }}));
                }
                "failed" => {
                    let why = format!(
                        "YOLO stopped. Blow it up failed: {}",
                        self.state.blow.rule.reason.clone().unwrap_or_default()
                    );
                    self.yolo_stop(&why);
                }
                _ => {}
            }
            return;
        }
        if self.yolo_combine_sent {
            if self.state.combine.status == "failed" {
                let why = format!(
                    "YOLO stopped. The combine failed: {}",
                    self.state.combine.reason.clone().unwrap_or_default()
                );
                self.yolo_stop(&why);
            }
            return;
        }
        let settled = self.state.members.iter().all(|m| m.writer.settled());
        if !settled || self.state.combine.status != "idle" {
            return;
        }
        if self.unlocked() {
            self.yolo_combine_sent = true;
            let cmd = self.combine_cmd(false);
            self.send(cmd);
        } else {
            self.yolo_stop(
                "YOLO stopped: fewer than 2 writers finished, so there is nothing to combine. Retry a writer, or start a new plan.",
            );
        }
    }

    fn continue_after_skip(&mut self) {
        if self.skip_pending
            && !self.busy()
            && self.unlocked()
            && self.state.combine.status == "idle"
            && self.state.members.iter().all(|m| m.writer.settled())
        {
            self.skip_pending = false;
            let cmd = self.combine_cmd(true);
            self.send(cmd);
        }
    }

    // ---- run.json ----

    fn run_costs(&self) -> RunCosts {
        let mut stages = Vec::new();
        let mut add = |stage: String, v: &StageView| {
            stages.push(StageCost {
                stage,
                micros: v.cost_micros,
                unknown: v.cost_unknown,
                secs: None,
            });
        };
        for m in &self.state.members {
            if m.writer.settled() {
                add(format!("writer:{}", m.nick), &m.writer);
            }
            if m.attack.settled() {
                add(format!("attack:{}", m.nick), &m.attack);
            }
        }
        if self.state.combine.settled() {
            add("combine".into(), &self.state.combine);
        }
        if self.state.blow.rule.settled() {
            add("blow".into(), &self.state.blow.rule);
        }
        if let Some(cost) = &self.ask_cost {
            stages.push(StageCost {
                stage: "ask".into(),
                micros: cost.micros,
                unknown: cost.unknown,
                secs: None,
            });
        }
        RunCosts {
            cli: None,
            stages,
            total_micros: self.state.earlier_micros + self.spent(),
            blow: self.state.blow.tally,
            code: self.code_info.clone(),
        }
    }

    fn save_costs(&mut self) {
        if self.state.from_disk || (self.spent() == 0 && self.code_info.is_none()) {
            return;
        }
        let Some(folder) = self.state.folder.clone() else {
            return;
        };
        let costs = self.run_costs();
        if costs != self.saved_costs {
            files::write_costs(Path::new(&folder), &costs);
            self.saved_costs = costs;
        }
    }

    fn milestones(&mut self) {
        let unlocked = self.unlocked();
        let st = &self.state;
        let writers: Vec<bool> = st
            .members
            .iter()
            .map(|m| m.writer.status == "done")
            .collect();
        let settled = st.members.iter().all(|m| m.writer.settled());
        let now = Progress {
            all_done: settled && unlocked,
            combining: st.combine.status == "running",
            ultimate: st.combine.status == "done",
            blowing: st.blow.rule.live() || st.members.iter().any(|m| m.attack.live()),
            v2: st.blow.v2.is_some(),
            writers,
        };
        let crossed = self.progress.crossed(&now);
        self.progress = now;
        for m in crossed {
            self.push(
                "milestone",
                json!({
                    "name": format!("{m:?}"), "title": m.title(),
                    "banner": m.banner().map(|b| b.0), "short": m.banner().map(|b| b.1),
                    "ms": m.duration().as_millis() as u64,
                }),
            );
        }
    }

    // ---- the engine's events ----

    fn apply(&mut self, cfg: &HubConfig, ev: Ev) {
        match ev {
            Ev::Pricing(kind) => {
                self.notes_pending.clear();
                self.seats_pending = None;
                if kind == Kind::Members {
                    // Retain pending recovery until Quote resolves it. New runs
                    // and cancellation clear it explicitly.
                    self.state.seat_recovery.clear();
                }
                let (name, _) = kind_name(kind);
                self.state.pricing = Some(name);
                match kind {
                    Kind::Combine => self.state.combine.status = "pricing".into(),
                    Kind::Blow => self.state.blow.rule.status = "pricing".into(),
                    _ => {}
                }
                self.push("pricing", json!({"kind": kind_name(kind).0}));
                // A new combine price: what was asked belongs to the one before it.
                if kind == Kind::Combine && self.state.ask.take().is_some() {
                    self.emit_state_changed("ask");
                }
            }
            Ev::PricingCancelled(kind) => {
                for (_, p) in self
                    .seat_problems
                    .iter()
                    .filter(|(phase, _)| *phase == kind)
                {
                    self.answered_seats.remove(&p.seat);
                }
                self.seat_problems.retain(|(phase, _)| *phase != kind);
                self.state.seat_recovery.clear();
                if kind == Kind::Combine {
                    self.drop_questions();
                }
                self.state.pricing = None;
                self.state.quote = None;
                self.state.yolo.run = false;
                self.state.screen = if kind == Kind::Members { "idea" } else { "run" }.into();
                match kind {
                    Kind::Combine => self.state.combine.status = "idle".into(),
                    Kind::Blow => self.state.blow.rule.status = "idle".into(),
                    _ => {}
                }
                self.emit_state_changed("pricing cancelled");
            }
            Ev::Quote {
                kind,
                quote,
                skipped,
                requires_price_approval,
            } => {
                let resolved: Vec<_> = self
                    .seat_problems
                    .iter()
                    .filter(|(phase, _)| *phase == kind)
                    .map(|(_, p)| p.seat.clone())
                    .collect();
                if kind == Kind::Members && !resolved.is_empty() && self.state.screen != "run" {
                    self.state.screen = "run".into();
                    self.emit_state_changed("seat_recovery_price");
                }
                self.state
                    .seat_recovery
                    .retain(|p| !resolved.iter().any(|seat| p["seat"] == *seat));
                for (_, p) in self
                    .seat_problems
                    .iter()
                    .filter(|(phase, _)| *phase == kind)
                {
                    self.answered_seats.remove(&p.seat);
                }
                self.seat_problems.retain(|(phase, _)| *phase != kind);
                self.quote(kind, quote, skipped, requires_price_approval);
            }
            Ev::Failed { kind, message } => self.failed(cfg, kind, message),
            Ev::Started { folder } => {
                self.state.folder = Some(path_text(&folder));
                self.state.screen = "run".into();
                self.state.notice = None;
                self.save_costs();
                self.push("started", json!({"folder": path_text(&folder)}));
            }
            Ev::Saved { index, path } => {
                if let Some(m) = self.state.members.get_mut(index) {
                    m.writer.path = Some(path_text(&path));
                }
                self.push("saved", json!({"index": index, "path": path_text(&path)}));
            }
            Ev::Member(i, ev) => self.stage_ev(&format!("member:{i}"), StageEv::from_member(ev)),
            Ev::Attack(i, ev) => self.stage_ev(&format!("attack:{i}"), StageEv::from_member(ev)),
            Ev::Ask(ev) => self.ask_ev(ev),
            Ev::Combine(ev) => {
                // A combine that fails before its answers arrived was cancelled.
                if matches!(ev, CombineEv::Failed { .. }) {
                    self.drop_questions();
                }
                if matches!(ev, CombineEv::Failed { .. } | CombineEv::Running)
                    && std::mem::take(&mut self.ask_cancelled)
                {
                    self.state.ask = None;
                }
                let done_path = match &ev {
                    CombineEv::Done { path, .. } => Some(path_text(path)),
                    _ => None,
                };
                self.stage_ev("combine", StageEv::from_combine(ev));
                if let Some(path) = done_path {
                    self.state.combine.path = Some(path);
                }
            }
            Ev::Rule(ev) => self.rule_ev(ev),
            Ev::Debate(ev) => self.debate_ev(ev),
            Ev::Pack(info) => self.pack(info),
            Ev::SeatsConfig(view) => {
                self.state.seats_revision += 1;
                self.state.seats_config = view;
                self.emit_state_changed("seat walkthrough");
            }
            Ev::Seats(seats) => {
                self.state.seat_routes = seats
                    .cli
                    .iter()
                    .map(|line| {
                        json!({
                            "who": line.who, "kind": line.kind.bin_name(), "model": line.model
                        })
                    })
                    .collect();
                self.seats_pending = Some(seats);
            }
            Ev::SeatIssue { kind, problems } => {
                for problem in problems {
                    self.answered_seats.remove(&problem.seat);
                    self.seat_problems.retain(|(_, p)| p.seat != problem.seat);
                    self.seat_problems.push((kind, problem));
                }
                let rooms = self.rooms().to_vec();
                self.seat_problems
                    .sort_by_key(|(_, p)| crate::engine::smallest_first(p, &rooms));
                self.state.seat_recovery = self
                    .seat_problems
                    .iter()
                    .filter(|(_, p)| !self.answered_seats.contains(&p.seat))
                    .map(|(phase, p)| {
                        json!({
                            "seat": p.seat, "who": p.who, "detail": if matches!(p.outcome, crate::cli_seats::health::CliOutcome::LoggedOut | crate::cli_seats::health::CliOutcome::AuthUnknown) { format!("{} {}", p.detail, p.kind.login_guidance()) } else { p.detail.clone() },
                            "title": p.headline(), "size_only": p.code_too_big(),
                            "options": self.choices(*phase, p),
                        })
                    })
                    .collect();
                let message = self
                    .seat_problems
                    .iter()
                    .filter(|(_, p)| !self.answered_seats.contains(&p.seat))
                    .map(|(_, p)| {
                        let head = p.headline();
                        format!("{head}. {} Choose a recovery option below.", p.detail)
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                self.failed(cfg, kind, message);
            }
            Ev::QuoteNote(lines) => self.notes_pending.extend(lines),
            Ev::Fit(report) => self.fit(report),
            Ev::PlanRooms(rooms) => self.plan_rooms = rooms,
            Ev::FeatureRooms(rooms) => self.feature_rooms = rooms,
            Ev::RunRooms(rooms) => self.run_rooms = Some(rooms),
            Ev::Estimate { .. } | Ev::SeatBusy(_) | Ev::LeaveTestsOut(_) => {}
        }
        self.save_costs();
        self.milestones();
        self.yolo_advance();
        self.continue_after_skip();
    }

    fn pack(&mut self, info: PackInfo) {
        self.run_rooms = None;
        self.code_size = info.size;
        self.code_only_file = info.only_file.clone();
        self.code_info = Some(CodeInfo {
            mode: info.mode.key().to_owned(),
            repo: info.repo.display().to_string(),
            name: info.name.clone(),
            pack_sha256: info.hash.clone(),
            files: info.files,
            skipped: info.skipped,
            tokens: info.tokens,
        });
        // The number the terminal shows for this code, not the price's ceiling.
        let about = crate::codeui::plan_tokens(&self.plan_rooms, info.size);
        let about = crate::codepack::fmt_tokens(about.unwrap_or(info.est_tokens));
        let pack = json!({
            "tokens_about": about,
            "mode": info.mode.key(), "name": info.name, "repo": path_text(&info.repo),
            "files": info.files, "skipped": info.skipped, "lines": info.lines,
            "tokens": info.tokens, "bytes": info.bytes, "hash": info.hash,
        });
        self.state.pack = Some(pack.clone());
        self.push("pack", pack);
    }

    fn fit(&mut self, report: FitReport) {
        if self.state.yolo.run {
            let sig = format!(
                "{:?}|{:?}",
                report
                    .too_small
                    .iter()
                    .map(|r| (&r.who, &r.model))
                    .collect::<Vec<_>>(),
                report.swap_to
            );
            if !report.swap_to.is_empty() && self.yolo_last_fit.as_deref() != Some(&sig) {
                self.yolo_last_fit = Some(sig);
                self.send(Cmd::FitSwap);
                return;
            }
            self.state.yolo.run = false;
            self.yolo_last_fit = None;
            self.state.notice = Some(if report.swap_to.is_empty() {
                "YOLO stopped: the code does not fit some models and no listed model is big enough to swap in. Nothing was sent.".into()
            } else {
                "YOLO stopped: swapping models did not make the code fit. Nothing was sent.".into()
            });
        }
        if self.state.screen != "run" {
            self.state.screen = "run".into();
            self.emit_state_changed("fit");
        }
        let mut view = fit_json(&report);
        view["typed"] = json!(self.code_only.join(", "));
        self.state.fit = Some(view.clone());
        self.state.pricing = None;
        self.push("fit", json!({"fit": view}));
    }

    fn next_key(&mut self) -> QuoteKey {
        self.quote_seq += 1;
        QuoteKey {
            generation: self.state.generation,
            seq: self.quote_seq,
        }
    }

    /// The command that prices a combine. Only Plan My Idea asks first, and a YOLO run never does.
    fn combine_cmd(&mut self, ask: bool) -> Cmd {
        self.asking_requested = ask
            && self.state.mode == Mode::Plan.key()
            && !(self.state.yolo.on && self.state.yolo.run);
        if self.asking_requested {
            Cmd::PrepareCombineAsking
        } else {
            Cmd::PrepareCombine
        }
    }

    fn quote(
        &mut self,
        kind: Kind,
        quote: Quote,
        skipped: Vec<(String, String)>,
        requires_price_approval: bool,
    ) {
        let key = self.next_key();
        let (name, retry) = kind_name(kind);
        let asking = kind == Kind::Combine
            && self.asking_requested
            && quote
                .lines
                .iter()
                .any(|l| l.label == crate::ask::QUOTE_LABEL);
        let mode = Mode::from_key(&self.state.mode);
        let seats = self.seats_pending.take();
        let money = price_words::free_line(seats.as_ref(), quote.total());
        let tokens = crate::codeui::plan_tokens(&self.plan_rooms, self.code_size);
        let notes = price_words::notes(
            seats.as_ref(),
            &std::mem::take(&mut self.notes_pending),
            money.is_some(),
            mode,
            tokens,
        );
        let mut view = quote_view(key, "run", name, retry, false, &quote, skipped, notes);
        view.asking = asking;
        view.money = money;
        view.after = Some(price_words::after(kind, asking, mode, seats.as_ref()));
        self.state.pricing = None;
        let auto = self.auto_approves(kind) && !requires_price_approval;
        self.push("quote", json!({"quote": view, "auto": auto}));
        if auto {
            // YOLO: no price screen. The engine still holds every call against the daily cap.
            self.approve_now(true);
        } else {
            self.state.quote = Some(view);
        }
    }

    fn failed(&mut self, cfg: &HubConfig, kind: Kind, message: String) {
        let was_yolo = std::mem::take(&mut self.state.yolo.run);
        let message = if was_yolo {
            format!("YOLO stopped. {message}")
        } else {
            message
        };
        self.state.pricing = None;
        self.state.quote = None;
        match kind {
            Kind::Members => {
                self.state.notice = Some(message.clone());
                self.state.screen = "idea".into();
                self.state.members = fresh_members(&cfg.members);
            }
            Kind::Combine => {
                self.drop_questions();
                self.state.combine.status = "failed".into();
                self.state.combine.reason = Some(message.clone());
                if was_yolo {
                    self.state.notice = Some(message.clone());
                }
            }
            Kind::Blow => {
                self.state.blow.rule.status = "failed".into();
                self.state.blow.rule.reason = Some(message.clone());
                if was_yolo {
                    self.state.notice = Some(message.clone());
                }
            }
            Kind::Retry(_) => self.state.notice = Some(message.clone()),
        }
        let mut data = json!({"kind": kind_name(kind).0, "message": message});
        if !self.state.seat_recovery.is_empty() {
            data["seat_recovery"] = json!(true);
        }
        self.push("failed", data);
        self.emit_state_changed("failed");
    }

    fn drop_questions(&mut self) {
        if self.asking() {
            self.state.ask = None;
            self.emit_state_changed("ask");
        }
    }

    fn ask_ev(&mut self, ev: AskEv) {
        if let AskEv::Questions { cost, .. } | AskEv::Skipped { cost, .. } = &ev {
            let total = self.ask_cost.get_or_insert_default();
            total.micros += cost.micros;
            total.unknown |= cost.unknown;
            self.state.ask_micros = total.micros;
        }
        if self.ask_cancelled {
            self.emit_state_changed("ask");
            return;
        }
        // Everything after `Running` belongs to the call it started.
        let key = match (&ev, &self.state.ask) {
            (AskEv::Running, _) | (_, None) => self.next_key(),
            (_, Some(ask)) if ask.status != "running" => self.next_key(),
            (_, Some(ask)) => ask.key,
        };
        self.state.ask = Some(match ev {
            AskEv::Running => AskView::new(key, "running"),
            AskEv::Retrying(note) => {
                let mut view = self
                    .state
                    .ask
                    .take()
                    .filter(|a| a.status == "running")
                    .unwrap_or_else(|| AskView::new(key, "running"));
                view.note = Some(note);
                view
            }
            AskEv::Questions { questions, .. } => AskView {
                questions,
                ..AskView::new(key, "waiting")
            },
            AskEv::Skipped { reason, .. } => AskView {
                note: Some(reason),
                ..AskView::new(key, "skipped")
            },
        });
        self.emit_state_changed("ask");
    }

    fn stage_ev(&mut self, target: &str, ev: StageEv) {
        enum Out {
            Emit(bool),
            Delta(&'static str, String),
        }
        let out = {
            let Some(stage) = self.stage_mut(target) else {
                return;
            };
            match ev {
                StageEv::Running => {
                    stage.begin();
                    Out::Emit(false)
                }
                StageEv::Prompt {
                    label,
                    model,
                    system,
                    user,
                } => {
                    stage.prompt(label, model, system, user);
                    Out::Emit(false)
                }
                StageEv::Text(text) => {
                    stage.note = None;
                    stage.text.push_str(&text);
                    Out::Delta("text", text)
                }
                StageEv::Think(text) => {
                    stage.think.push_str(&text);
                    Out::Delta("think", text)
                }
                StageEv::Repairing => {
                    stage.status = "repairing".into();
                    Out::Emit(false)
                }
                StageEv::Retrying(note) => {
                    stage.note = Some(note);
                    Out::Emit(false)
                }
                StageEv::Fallback(model) => {
                    stage.via = Some(model);
                    Out::Emit(false)
                }
                StageEv::Done {
                    text,
                    warning,
                    cost,
                } => {
                    stage.done(text, warning, &cost);
                    Out::Emit(true)
                }
                StageEv::Failed { reason, cost } => {
                    stage.failed(reason, &cost);
                    Out::Emit(false)
                }
                StageEv::SatOut(reason) => {
                    stage.sat_out(reason);
                    Out::Emit(false)
                }
            }
        };
        match out {
            Out::Emit(with_text) => self.emit_stage(target, with_text),
            Out::Delta(field, text) => self.delta(target, field, &text),
        }
    }

    fn rule_ev(&mut self, ev: RuleEv) {
        match ev {
            RuleEv::Done {
                rulings,
                v2,
                kept_v1,
                warning,
                cost,
                findings,
            } => {
                let v1 = self.state.combine.text.clone();
                let v2_text = v2.as_ref().map(|(t, _)| t.clone());
                let tally = crate::app::blow_tally(&rulings, Some(&v1), v2_text.as_deref());
                self.state.blow.tally = Some(tally);
                self.state.blow.rulings = Some(rulings.clone());
                self.state.blow.v2 = v2_text;
                self.state.blow.v2_path = v2.as_ref().map(|(_, p)| path_text(p));
                self.state.blow.kept_v1 = kept_v1;
                self.state.blow.findings = Some(findings.text.clone());
                self.state.blow.findings_path = findings.path.as_deref().map(path_text);
                self.stage_ev(
                    "blow",
                    StageEv::Done {
                        text: rulings,
                        warning,
                        cost,
                    },
                );
                let blow = serde_json::to_value(&self.state.blow).unwrap_or(Value::Null);
                self.push("blow", blow);
            }
            other => self.stage_ev("blow", StageEv::from_rule(other)),
        }
    }

    // ---- debate ----

    fn debate_ev(&mut self, ev: DebateEv) {
        match ev {
            DebateEv::Catalog(rows) => {
                self.state.debate.catalog = rows.iter().map(model_json).collect();
                self.state.debate.catalog_error = None;
                self.push("debate", json!({"catalog": self.state.debate.catalog}));
            }
            DebateEv::CatalogFailed(why) => {
                self.state.debate.catalog_error = Some(why.clone());
                self.push("debate", json!({"catalog_error": why}));
            }
            DebateEv::For(id, inner) => {
                if id != self.state.debate.id {
                    // A superseded session owns its cancellation. An unscoped Decline
                    // here would cancel the new session instead.
                    return;
                }
                self.debate_ev(*inner);
            }
            DebateEv::Seats(seats) => {
                self.debate_yolo_run = false;
                self.notes_pending.extend(seats.notes());
                let mut models = serde_json::Map::new();
                for line in &seats.cli {
                    let role = match line.who.as_str() {
                        "Debater A" => "a",
                        "Debater B" => "b",
                        "Judge" => "judge",
                        _ => continue,
                    };
                    models.insert(role.into(), json!(format!("cli:{}", line.kind.bin_name())));
                }
                self.state.debate.seat_models = Some(Value::Object(models));
                self.push(
                    "debate",
                    json!({"seat_models":self.state.debate.seat_models}),
                );
            }
            DebateEv::SeatIssue { role, problems } => {
                self.quote_seq += 1;
                let recovery_key = QuoteKey {
                    generation: self.state.generation,
                    seq: self.quote_seq,
                };
                let models = self
                    .state
                    .debate
                    .seat_models
                    .get_or_insert_with(|| json!({}));
                if let Some(problem) = problems.first() {
                    let key = match role {
                        crate::debate::runner::Role::A => Some("a"),
                        crate::debate::runner::Role::B => Some("b"),
                        crate::debate::runner::Role::Judge => Some("judge"),
                        _ => None,
                    };
                    if let Some(key) = key {
                        models[key] = json!(format!("cli:{}", problem.kind.bin_name()));
                    }
                }
                self.state.debate.recovery_pending = false;
                self.debate_yolo_run = false;
                self.state.debate.recovery = Some(
                    json!({"key":recovery_key,"role":role, "title":role.title(), "note":problems.iter().map(|p|p.detail.as_str()).collect::<Vec<_>>().join("; "), "choices":role.recovery_choices(&problems), "decisions":["fallback","recheck","stop"]}),
                );
                self.push(
                    "debate",
                    json!({"recovery":self.state.debate.recovery,"recovery_pending":false,"seat_models":self.state.debate.seat_models}),
                );
            }
            DebateEv::SeatConsent {
                role,
                quote,
                recovery,
                can_fallback,
            } => {
                self.quote_seq += 1;
                let recovery_key = QuoteKey {
                    generation: self.state.generation,
                    seq: self.quote_seq,
                };
                self.state.debate.recovery_pending = false;
                self.debate_yolo_run = false;
                self.state.debate.recovery = Some(
                    json!({"key":recovery_key,"role":role, "title":if recovery { role.title() } else { quote.title.as_str() }, "note":format!("{} · {} · up to {} including retries. Nothing is sent until approval.", quote.title,quote.lines.iter().map(|l|l.model.as_str()).collect::<Vec<_>>().join(", "),crate::money::fmt_usd(quote.total())), "choices":if recovery { vec!["Approve OpenRouter price and continue (recommended)","Back to the choices","Stop"] } else { if can_fallback { vec!["Approve OpenRouter price and continue (recommended)","Use another configured model","Stop"] } else { vec!["Approve OpenRouter price and continue (recommended)","Stop"] } }, "decisions":if recovery { vec!["consent","back","stop"] } else { if can_fallback { vec!["consent","fallback","stop"] } else { vec!["consent","stop"] } }}),
                );
                self.push(
                    "debate",
                    json!({"recovery":self.state.debate.recovery,"recovery_pending":false}),
                );
            }
            DebateEv::Pricing => {
                if self.state.debate.recovery_pending {
                    self.state.debate.recovery_pending = false;
                    self.push("debate", json!({"recovery_pending":false}));
                }
                self.state.debate.recovery = None;
                self.state.debate.status = "pricing".into();
                self.push("debate", json!({"status": "pricing"}));
            }
            DebateEv::Quote { quote, summary } => {
                self.quote_seq += 1;
                let key = QuoteKey {
                    generation: self.state.generation,
                    seq: self.quote_seq,
                };
                let view = quote_view(
                    key,
                    "debate",
                    if summary { "summary" } else { "debate" }.into(),
                    None,
                    summary,
                    &quote,
                    Vec::new(),
                    std::mem::take(&mut self.notes_pending),
                );
                let auto = self.state.yolo.on && self.debate_yolo_run;
                self.push("quote", json!({"quote": view, "auto": auto}));
                if auto {
                    self.approve_debate(summary);
                } else {
                    self.state.quote = Some(view);
                    self.state.debate.status = "consent".into();
                }
            }
            DebateEv::Failed(message) => {
                if self.state.debate.recovery_pending {
                    self.state.debate.recovery_pending = false;
                    self.push("debate", json!({"recovery_pending":false}));
                }
                self.state.quote = None;
                self.debate_yolo_run = false;
                self.state.debate.failure = Some(message.clone());
                self.state.debate.status = if self.transcript.is_empty() {
                    "idle"
                } else {
                    "finished"
                }
                .into();
                self.push(
                    "debate",
                    json!({"failure": message, "status": self.state.debate.status}),
                );
            }
            DebateEv::Started => {
                self.state.debate.status = "running".into();
                self.state.debate.failure = None;
                self.push("debate", json!({"status": "running"}));
            }
            DebateEv::Turn(i, ev) => {
                if matches!(ev, TurnEv::Running | TurnEv::Failed { .. })
                    && self.state.debate.recovery_pending
                {
                    self.state.debate.recovery_pending = false;
                    self.push("debate", json!({"recovery_pending":false}));
                }
                while self.state.debate.turns.len() <= i {
                    let n = self.state.debate.turns.len();
                    self.state.debate.turns.push(DebateTurnView {
                        index: n,
                        round: rules::round_of(n),
                        side: rules::speaker(n).letter().to_string(),
                        stage: StageView::idle(),
                        ..DebateTurnView::default()
                    });
                }
                let target = format!("turn:{i}");
                if let TurnEv::Done { text, model, .. } = &ev {
                    let side = rules::speaker(i);
                    if let Some(models) = &mut self.debate_models
                        && models[side.index()] != *model
                    {
                        models[side.index()] = model.clone();
                    }
                    if let Some(turn) = self.state.debate.turns.get_mut(i) {
                        turn.model = Some(model.clone());
                    }
                    self.transcript.push(Turn {
                        backend: self
                            .state
                            .debate
                            .seat_models
                            .is_some()
                            .then(|| model.clone()),
                        round: rules::round_of(i),
                        side,
                        text: text.clone(),
                    });
                }
                if let TurnEv::Failed { can_fallback, .. } = &ev
                    && let Some(turn) = self.state.debate.turns.get_mut(i)
                {
                    turn.can_fallback = *can_fallback;
                }
                self.stage_ev(&target, StageEv::from_turn(ev));
            }
            DebateEv::Judge(ev) => {
                if matches!(ev, TurnEv::Running) && self.state.debate.recovery_pending {
                    self.state.debate.recovery_pending = false;
                    self.push("debate", json!({"recovery_pending":false}));
                }
                if let TurnEv::Done { text, model, .. } = &ev {
                    let changed = self
                        .state
                        .debate
                        .setup
                        .as_ref()
                        .and_then(|v| v["judge"].as_str())
                        != Some(model.as_str());
                    if let Some(setup) = &mut self.debate_setup {
                        setup.judge = model.clone();
                    }
                    if let Some(setup) = self
                        .state
                        .debate
                        .setup
                        .as_mut()
                        .and_then(|v| v.as_object_mut())
                    {
                        setup.insert("judge".into(), json!(model));
                    }
                    if changed {
                        self.push("debate", json!(self.state.debate));
                    }
                    let verdict = rules::parse_verdict(text);
                    let (ta, tb) = verdict.totals();
                    self.state.debate.verdict = Some(json!({
                        "winner": match verdict.outcome {
                            rules::Outcome::A => "A",
                            rules::Outcome::B => "B",
                            rules::Outcome::Tie => "tie",
                            rules::Outcome::Unclear => "unclear",
                        },
                        "scores": verdict.scores,
                        "total_a": ta, "total_b": tb,
                        "best_a": verdict.best_a, "best_b": verdict.best_b,
                        "change": verdict.change, "reason": verdict.reason,
                    }));
                    self.verdict = Some(verdict);
                }
                self.stage_ev("judge", StageEv::from_turn(ev));
            }
            DebateEv::Summary(ev) => {
                if matches!(ev, TurnEv::Running) && self.state.debate.recovery_pending {
                    self.state.debate.recovery_pending = false;
                    self.push("debate", json!({"recovery_pending":false}));
                }
                if let TurnEv::Done { text, .. } = &ev {
                    self.debate_summary_text = Some(text.clone());
                }
                self.stage_ev("summary", StageEv::from_turn(ev));
            }
            DebateEv::Finished => {
                if self.state.debate.recovery_pending {
                    self.state.debate.recovery_pending = false;
                    self.push("debate", json!({"recovery_pending":false}));
                }
                self.state.debate.status = "finished".into();
                self.state.debate.recovery = None;
                self.debate_yolo_run = false;
                self.push("debate", json!({"status": "finished", "recovery": null}));
            }
        }
    }

    /// Save the log (and the summary, when there is one) under `squad-debates/`.
    fn save_debate(&mut self, cfg: &HubConfig) -> Result<Vec<String>, String> {
        let setup = self
            .debate_setup
            .clone()
            .ok_or("There is no debate to save.")?;
        if self.transcript.is_empty() {
            return Err("Nothing was argued, so there is nothing to save.".into());
        }
        let (dir, name) = match self.state.debate.folder.clone() {
            Some(folder) => {
                let path = PathBuf::from(&folder);
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                (path, name)
            }
            None => {
                let slug = rules::debate_slug(&setup.prompt);
                let root = cfg.base.join("squad-debates");
                std::fs::create_dir_all(&root)
                    .map_err(|e| format!("Cannot create {}: {e}", root.display()))?;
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
                        Err(e) => return Err(format!("Cannot create {}: {e}", path.display())),
                    }
                }
            }
        };
        self.state.debate.folder = Some(path_text(&dir));
        let models = self
            .debate_models
            .clone()
            .unwrap_or([setup.a.clone(), setup.b.clone()]);
        let log = rules::log_markdown(
            &setup.prompt,
            [&models[0], &models[1]],
            &rules::positions(&setup.prompt),
            &setup.judge,
            setup.rounds,
            &self.transcript,
            self.verdict.as_ref(),
        );
        let write = |path: &Path, text: &str| {
            let mut body = text.trim_end().to_owned();
            body.push('\n');
            std::fs::write(path, body).map_err(|e| format!("Cannot write {}: {e}", path.display()))
        };
        let mut saved = Vec::new();
        let log_path = dir.join(format!("{name}-debate-log.md"));
        write(&log_path, &log)?;
        saved.push(path_text(&log_path));
        if let Some(summary) = &self.debate_summary_text {
            let body = if summary.trim_start().starts_with('#') {
                summary.clone()
            } else {
                format!("# Debate summary: {}\n\n{summary}", setup.prompt)
            };
            let path = dir.join(format!("{name}-debate-summary.md"));
            write(&path, &body)?;
            saved.push(path_text(&path));
        }
        Ok(saved)
    }
}

/// One stage event, whichever engine enum it came from.
enum StageEv {
    Running,
    Prompt {
        label: String,
        model: String,
        system: Option<String>,
        user: String,
    },
    Text(String),
    Think(String),
    Repairing,
    Retrying(String),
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
    SatOut(String),
}

impl StageEv {
    fn from_member(ev: MemberEv) -> Self {
        match ev {
            MemberEv::Running => Self::Running,
            MemberEv::Prompt {
                label,
                model,
                system,
                user,
            } => Self::Prompt {
                label,
                model,
                system,
                user,
            },
            MemberEv::Text(t) => Self::Text(t),
            MemberEv::Think(t) => Self::Think(t),
            MemberEv::Repairing => Self::Repairing,
            MemberEv::Retrying(n) => Self::Retrying(n),
            MemberEv::Fallback(m) => Self::Fallback(m),
            MemberEv::Done {
                text,
                warning,
                cost,
            } => Self::Done {
                text,
                warning,
                cost,
            },
            MemberEv::Failed { reason, cost } => Self::Failed { reason, cost },
            MemberEv::SatOut(reason) => Self::SatOut(reason),
        }
    }
    fn from_combine(ev: CombineEv) -> Self {
        match ev {
            CombineEv::Retrying(n) => Self::Retrying(n),
            CombineEv::Running => Self::Running,
            CombineEv::Prompt {
                label,
                model,
                system,
                user,
            } => Self::Prompt {
                label,
                model,
                system,
                user,
            },
            CombineEv::Text(t) => Self::Text(t),
            CombineEv::Think(t) => Self::Think(t),
            CombineEv::Done {
                text,
                warning,
                cost,
                ..
            } => Self::Done {
                text,
                warning,
                cost,
            },
            CombineEv::Failed { reason, cost } => Self::Failed { reason, cost },
        }
    }
    fn from_rule(ev: RuleEv) -> Self {
        match ev {
            RuleEv::Running => Self::Running,
            RuleEv::Prompt {
                label,
                model,
                system,
                user,
            } => Self::Prompt {
                label,
                model,
                system,
                user,
            },
            RuleEv::Text(t) => Self::Text(t),
            RuleEv::Think(t) => Self::Think(t),
            RuleEv::Retrying(n) => Self::Retrying(n),
            RuleEv::Done {
                rulings,
                warning,
                cost,
                ..
            } => Self::Done {
                text: rulings,
                warning,
                cost,
            },
            RuleEv::Failed { reason, cost, .. } => Self::Failed { reason, cost },
        }
    }
    fn from_turn(ev: TurnEv) -> Self {
        match ev {
            TurnEv::Running => Self::Running,
            TurnEv::Prompt {
                label,
                model,
                system,
                user,
            } => Self::Prompt {
                label,
                model,
                system,
                user,
            },
            TurnEv::Text(t) => Self::Text(t),
            TurnEv::Think(t) => Self::Think(t),
            TurnEv::Retrying(n) => Self::Retrying(n),
            TurnEv::Fallback(m) => Self::Fallback(m),
            TurnEv::Done {
                text,
                cost,
                warning,
                ..
            } => Self::Done {
                text,
                warning,
                cost,
            },
            TurnEv::Failed { reason, cost, .. } => Self::Failed { reason, cost },
        }
    }
}

#[cfg(test)]
mod typical_tests {
    #[test]
    fn a_typical_cost_under_a_cent_leaves_the_notes_too() {
        for (note, price) in [
            (
                "Typical cost: about $0.14 (most runs land near this).",
                "$0.14",
            ),
            (
                "Typical cost: less than $0.01 (most runs land near this).",
                "less than $0.01",
            ),
        ] {
            let mut notes = vec!["Code read: 3 files.".to_owned(), note.to_owned()];
            assert_eq!(super::take_typical(&mut notes).as_deref(), Some(price));
            assert_eq!(notes, ["Code read: 3 files."]);
        }
    }
}

#[cfg(test)]
mod seat_review_tests {
    use super::*;
    use crate::{
        cli_seats::{
            CliKind,
            health::CliOutcome,
            plan::{CliLine, Savings, SeatQuote},
        },
        engine::SeatProblem,
        money::Ledger,
    };
    #[tokio::test]
    async fn routed_web_log_keeps_earlier_backend_after_later_fallback() {
        let t = tempfile::tempdir().unwrap();
        let (hub, _rx) = yolo_quote_hub();
        let cfg = HubConfig {
            members: vec![],
            base: t.path().into(),
            cap_usd: 3.0,
            yolo_file: None,
            env_file: None,
            allow: vec![],
        };
        let setup = Setup {
            prompt: "Tabs or spaces?".into(),
            a: "picked/a".into(),
            b: "picked/b".into(),
            judge: "picked/judge".into(),
            rounds: 2,
        };
        let mut inner = hub.lock();
        inner.new_debate(&cfg, setup);
        inner.debate_ev(DebateEv::SeatIssue {
            role: crate::debate::runner::Role::A,
            problems: vec![],
        });
        for (i, model, text) in [
            (0, "cli:muse", "A first"),
            (1, "cli:claude", "B first"),
            (2, "vendor/paid", "A second"),
            (3, "cli:claude", "B second"),
        ] {
            inner.debate_ev(DebateEv::Turn(
                i,
                TurnEv::Done {
                    text: text.into(),
                    model: model.into(),
                    cost: Default::default(),
                    warning: None,
                },
            ));
        }
        let saved = inner.save_debate(&cfg).unwrap();
        let log = std::fs::read_to_string(&saved[0]).unwrap();
        let parsed = rules::parse_log(&log).unwrap();
        assert_eq!(parsed.transcript[0].backend.as_deref(), Some("cli:muse"));
        assert_eq!(parsed.transcript[2].backend.as_deref(), Some("vendor/paid"));
        assert_eq!(parsed.transcript[0].text, "A first");
        assert_eq!(parsed.transcript[2].text, "A second");
    }
    #[tokio::test]
    async fn duplicate_debate_fallback_with_new_request_id_is_rejected_during_price_wait() {
        let (hub, mut rx) = yolo_quote_hub();
        hub.lock().state.debate.id = 71;
        hub.apply(Ev::Debate(DebateEv::SeatIssue {
            role: crate::debate::runner::Role::B,
            problems: vec![],
        }));
        let action = |id: &str| ActionRequest {
            request_id: Some(id.into()),
            expected_revision: None,
            action: WebAction::DebateDecide {
                key: serde_json::from_value(hub.snapshot()["debate"]["recovery"]["key"].clone())
                    .ok(),
                decision: "fallback".into(),
            },
        };
        hub.dispatch(action("first")).unwrap();
        assert!(matches!(
            rx.try_recv().unwrap(),
            Cmd::Debate(DebateCmd::Decide(Decision::Fallback))
        ));
        assert!(hub.dispatch(action("second")).is_err());
        assert!(rx.try_recv().is_err());
        assert!(
            hub.snapshot()["debate"]["recovery_pending"]
                .as_bool()
                .unwrap()
        );
    }
    #[tokio::test]
    async fn summary_back_preserves_finished_debate_and_stale_quotes_cannot_cancel_next_run() {
        let (hub, mut rx) = yolo_quote_hub();
        {
            let mut h = hub.lock();
            h.state.debate.id = 71;
            h.state.debate.status = "finished".into();
        }
        hub.apply(Ev::Debate(DebateEv::SeatIssue {
            role: crate::debate::runner::Role::Summary,
            problems: vec![],
        }));
        hub.dispatch(ActionRequest {
            request_id: None,
            expected_revision: None,
            action: WebAction::DebateDecide {
                key: serde_json::from_value(hub.snapshot()["debate"]["recovery"]["key"].clone())
                    .ok(),
                decision: "stop".into(),
            },
        })
        .unwrap();
        assert_eq!(hub.snapshot()["debate"]["status"], "finished");
        assert!(matches!(
            rx.try_recv().unwrap(),
            Cmd::Debate(DebateCmd::Stop)
        ));
        hub.lock().state.debate.id = 72;
        hub.apply(Ev::Debate(DebateEv::For(
            71,
            Box::new(DebateEv::Quote {
                quote: Quote::default(),
                summary: false,
            }),
        )));
        assert!(rx.try_recv().is_err());
        assert!(hub.lock().state.quote.is_none());
    }
    #[tokio::test]
    async fn stale_tab_cannot_approve_a_later_debate_recovery_price() {
        let (hub, mut rx) = yolo_quote_hub();
        let ask = |role| {
            Ev::Debate(DebateEv::SeatConsent {
                role,
                quote: Quote::default(),
                recovery: true,
                can_fallback: false,
            })
        };
        hub.apply(ask(crate::debate::runner::Role::A));
        let old: QuoteKey =
            serde_json::from_value(hub.snapshot()["debate"]["recovery"]["key"].clone()).unwrap();
        hub.apply(ask(crate::debate::runner::Role::B));
        let current: QuoteKey =
            serde_json::from_value(hub.snapshot()["debate"]["recovery"]["key"].clone()).unwrap();
        assert_ne!(old, current);
        let action = |key| ActionRequest {
            request_id: None,
            expected_revision: None,
            action: WebAction::DebateDecide {
                key: Some(key),
                decision: "consent".into(),
            },
        };
        assert!(matches!(
            hub.dispatch(action(old)),
            Err(HubError::Conflict(_))
        ));
        assert!(rx.try_recv().is_err());
        assert!(!hub.lock().state.debate.recovery_pending);
        assert_eq!(hub.snapshot()["debate"]["recovery"]["role"], "b");
        hub.dispatch(action(current)).unwrap();
        assert!(matches!(
            rx.try_recv().unwrap(),
            Cmd::Debate(DebateCmd::Decide(Decision::Consent))
        ));
    }

    #[tokio::test]
    async fn clean_zero_routed_web_quote_requires_yolo_consent() {
        let (hub, mut rx) = yolo_quote_hub();
        hub.lock().debate_yolo_run = true;
        hub.apply(Ev::Debate(DebateEv::Seats(SeatQuote {
            cli: vec![],
            savings: Savings::default(),
        })));
        hub.apply(Ev::Debate(DebateEv::Quote {
            quote: Quote::default(),
            summary: false,
        }));
        assert_eq!(hub.snapshot()["debate"]["status"], "consent");
        assert!(hub.lock().state.quote.is_some());
        assert!(rx.try_recv().is_err());
        let h = hub.lock();
        assert_eq!(
            h.ring
                .iter()
                .rev()
                .find(|e| e.name == "quote")
                .unwrap()
                .data["auto"],
            false
        );
    }

    #[tokio::test]
    async fn no_seat_web_stop_invalidates_old_run_events() {
        let (hub, mut rx) = yolo_quote_hub();
        hub.lock().state.debate.id = 71;
        hub.dispatch(ActionRequest {
            request_id: None,
            expected_revision: None,
            action: WebAction::DebateStop,
        })
        .unwrap();
        assert_ne!(hub.snapshot()["debate"]["id"], 71);
        assert!(matches!(
            rx.try_recv().unwrap(),
            Cmd::Debate(DebateCmd::Stop)
        ));
        hub.apply(Ev::Debate(DebateEv::For(
            71,
            Box::new(DebateEv::Quote {
                quote: Quote::default(),
                summary: false,
            }),
        )));
        assert_eq!(hub.snapshot()["debate"]["status"], "stopped");
        assert!(hub.lock().state.quote.is_none());
        assert!(rx.try_recv().is_err());
    }

    #[tokio::test]
    async fn no_seat_debate_events_do_not_add_recovery_pending_frames() {
        for ev in [
            DebateEv::Pricing,
            DebateEv::Failed("fixture".into()),
            DebateEv::Judge(TurnEv::Running),
            DebateEv::Summary(TurnEv::Running),
            DebateEv::Finished,
        ] {
            let (hub, _rx) = yolo_quote_hub();
            hub.apply(Ev::Debate(ev));
            assert!(
                !hub.lock()
                    .ring
                    .iter()
                    .any(|e| e.name == "debate" && e.data.get("recovery_pending").is_some())
            );
        }
    }

    #[tokio::test]
    async fn judge_summary_and_terminal_events_clear_web_recovery_pending() {
        for ev in [
            DebateEv::Turn(
                1,
                TurnEv::Failed {
                    reason: "No priced alternative".into(),
                    cost: Default::default(),
                    can_fallback: false,
                    seat: None,
                },
            ),
            DebateEv::Judge(TurnEv::Running),
            DebateEv::Summary(TurnEv::Running),
            DebateEv::Pricing,
            DebateEv::Failed("fixture".into()),
            DebateEv::Finished,
        ] {
            let (hub, _rx) = yolo_quote_hub();
            hub.lock().state.debate.recovery_pending = true;
            hub.apply(Ev::Debate(ev));
            assert!(!hub.lock().state.debate.recovery_pending);
            assert!(
                hub.lock()
                    .ring
                    .iter()
                    .any(|e| e.name == "debate" && e.data["recovery_pending"] == false)
            );
        }
    }

    #[tokio::test]
    async fn no_seat_failed_event_keeps_original_payload_bytes() {
        let (hub, _) = yolo_quote_hub();
        let mut inner = hub.lock();
        inner.state.yolo.run = false;
        inner.failed(&hub.cfg, Kind::Combine, "fixture failure".into());
        let event = inner.ring.iter().find(|e| e.name == "failed").unwrap();
        assert_eq!(
            event.data,
            json!({"kind":"combine", "message":"fixture failure"})
        );
        assert!(event.data.get("seat_recovery").is_none());
    }
    fn yolo_quote_hub() -> (Arc<WebHub>, tokio::sync::mpsc::UnboundedReceiver<Cmd>) {
        let cfg = HubConfig {
            members: vec![],
            base: PathBuf::new(),
            cap_usd: 3.0,
            yolo_file: None,
            env_file: None,
            allow: vec![],
        };
        let (cmd, rx) = tokio::sync::mpsc::unbounded_channel();
        let (_, events) = tokio::sync::mpsc::unbounded_channel();
        let hub = WebHub::start(
            cfg,
            cmd,
            events,
            Arc::new(Mutex::new(Ledger::in_memory())),
            false,
            false,
        );
        {
            let mut inner = hub.lock();
            inner.state.yolo.on = true;
            inner.state.yolo.run = true;
        }
        (hub, rx)
    }

    #[tokio::test]
    async fn every_kind_outcome_recovery_option_executes_a_typed_web_handler() {
        use crate::engine::{RecoveryAction as A, RecoveryResolution as R, SeatProblem};
        for kind in crate::cli_seats::CliKind::ALL {
            for outcome in crate::cli_seats::health::all_test_outcomes() {
                for (stage, writers) in [
                    (Kind::Members, None),
                    (Kind::Retry(0), None),
                    (Kind::Combine, None),
                    (Kind::Blow, None),
                    (Kind::Members, Some(2)),
                    (Kind::Members, Some(3)),
                ] {
                    for proof in [false, true] {
                        let p = SeatProblem {
                            leader_capacity_writers: writers,
                            during_run: false,
                            out_of_credits: false,
                            proof,
                            seat: "member:writer".into(),
                            who: "writer".into(),
                            kind,
                            outcome: outcome.clone(),
                            detail: "problem detail".into(),
                            candidate: Some("/private/test-cli".into()),
                            openrouter_model: "v/m".into(),
                        };
                        for choice in p.stage_choices(stage, stage == Kind::Members) {
                            crate::engine::assert_recovery_label_action(&choice);
                            let (hub, mut rx) = yolo_quote_hub();
                            hub.apply(Ev::SeatIssue {
                                kind: stage,
                                problems: vec![p.clone()],
                            });
                            if matches!(
                                outcome,
                                crate::cli_seats::health::CliOutcome::LoggedOut
                                    | crate::cli_seats::health::CliOutcome::AuthUnknown
                            ) {
                                assert!(
                                    hub.lock().state.seat_recovery[0]["detail"]
                                        .as_str()
                                        .unwrap()
                                        .contains(&kind.login_guidance())
                                );
                            }
                            hub.dispatch(ActionRequest {
                                request_id: None,
                                expected_revision: None,
                                action: WebAction::SeatRecover {
                                    seat: p.seat.clone(),
                                    action: choice.action,
                                    path: Some("/private/test-cli".into()),
                                },
                            })
                            .unwrap();
                            match p.resolve(stage, choice.action) {
                                R::Command(expected) => assert_eq!(
                                    format!("{:?}", rx.try_recv().expect("typed web command")),
                                    format!("{expected:?}")
                                ),
                                R::EnterPath => assert!(matches!(
                                    rx.try_recv().unwrap(),
                                    Cmd::Seat(crate::engine::SeatCommand::Pin { .. })
                                )),
                                R::Notice(expected) => assert_eq!(
                                    hub.lock().state.notice.as_deref(),
                                    Some(expected.as_str())
                                ),
                                R::Back => assert!(hub.lock().seat_problems.is_empty()),
                                R::LimitPaths => assert!(hub.lock().state.notice.is_some()),
                            }
                            if choice.action != A::RemoveMarker {
                                assert!(
                                    !hub.lock()
                                        .state
                                        .notice
                                        .as_deref()
                                        .unwrap_or("")
                                        .contains("remove the named file")
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[tokio::test]
    async fn debate_judge_summary_case34_case38_web_lists_and_actions_are_current_id() {
        use crate::debate::runner::Role;
        for role in [Role::A, Role::B, Role::Judge, Role::Summary] {
            for (choice, decision) in [
                ("fallback", Decision::Fallback),
                ("recheck", Decision::Recheck),
            ] {
                let (hub, mut rx) = yolo_quote_hub();
                hub.lock().state.debate.id = 71;
                hub.apply(Ev::Debate(DebateEv::For(
                    70,
                    Box::new(DebateEv::SeatIssue {
                        role,
                        problems: vec![],
                    }),
                )));
                assert!(hub.lock().state.debate.recovery.is_none());
                hub.apply(Ev::Debate(DebateEv::For(
                    71,
                    Box::new(DebateEv::SeatIssue {
                        role,
                        problems: vec![],
                    }),
                )));
                let snapshot = hub.snapshot();
                assert_eq!(
                    snapshot["debate"]["recovery"]["choices"],
                    json!(role.choices())
                );
                assert!(
                    !snapshot["debate"]["recovery"]
                        .to_string()
                        .contains("Leave this seat out")
                );
                hub.dispatch(ActionRequest {
                    request_id: None,
                    expected_revision: None,
                    action: WebAction::DebateDecide {
                        key: serde_json::from_value(
                            hub.snapshot()["debate"]["recovery"]["key"].clone(),
                        )
                        .ok(),
                        decision: choice.into(),
                    },
                })
                .unwrap();
                assert!(
                    matches!(rx.try_recv().unwrap(),Cmd::Debate(DebateCmd::Decide(got)) if got==decision)
                );
                assert!(hub.lock().state.debate.recovery.is_none());
                assert!(!hub.lock().debate_yolo_run);
            }
        }
    }
    #[tokio::test]
    async fn yolo_gemini_attack_requires_price_approval() {
        for kind in [Kind::Members, Kind::Combine, Kind::Blow] {
            let (hub, mut commands) = yolo_quote_hub();
            // The engine marks Gemini stage routing and paid CLI fallback quotes.
            // No note is needed: changing presentation text cannot bypass consent.
            hub.apply(Ev::Quote {
                kind,
                quote: Default::default(),
                skipped: vec![],
                requires_price_approval: true,
            });
            assert!(hub.lock().state.quote.is_some());
            assert!(commands.try_recv().is_err());
            hub.lock().approve_now(false);
            assert!(matches!(commands.try_recv().unwrap(), Cmd::Approve));
        }
    }

    #[tokio::test]
    async fn recovered_writer_quote_returns_from_idea_to_visible_price() {
        let (hub, mut commands) = yolo_quote_hub();
        hub.lock().state.screen = "idea".into();
        hub.lock().seat_problems.push((
            Kind::Members,
            SeatProblem {
                leader_capacity_writers: None,
                during_run: false,
                out_of_credits: false,
                proof: false,
                seat: "member:one".into(),
                who: "one".into(),
                kind: CliKind::Antigravity,
                outcome: CliOutcome::Capacity,
                detail: "capacity".into(),
                candidate: None,
                openrouter_model: "vendor/own".into(),
            },
        ));
        hub.dispatch(ActionRequest {
            request_id: None,
            expected_revision: None,
            action: WebAction::SeatRecover {
                seat: "member:one".into(),
                action: crate::engine::RecoveryAction::OpenRouter,
                path: None,
            },
        })
        .unwrap();
        assert!(commands.try_recv().is_ok());
        hub.apply(Ev::Pricing(Kind::Members));
        hub.apply(Ev::Quote {
            kind: Kind::Members,
            quote: Default::default(),
            skipped: vec![],
            requires_price_approval: true,
        });
        assert_eq!(hub.lock().state.screen, "run");
        assert!(hub.lock().ring.iter().any(|event| event.name == "state"
            && event.data["screen"] == "run"
            && event.data["why"] == "seat_recovery_price"));
        assert!(hub.lock().state.quote.is_some());
        assert!(commands.try_recv().is_err());
    }

    #[tokio::test]
    async fn answered_recovery_is_hidden_and_rejects_double_click_until_new_problem() {
        let (hub, mut commands) = yolo_quote_hub();
        let problem = SeatProblem {
            leader_capacity_writers: None,
            during_run: false,
            out_of_credits: false,
            proof: false,
            seat: "member:one".into(),
            who: "one".into(),
            kind: CliKind::Antigravity,
            outcome: CliOutcome::Capacity,
            detail: "capacity".into(),
            candidate: None,
            openrouter_model: "vendor/own".into(),
        };
        let action = || ActionRequest {
            request_id: None,
            expected_revision: None,
            action: WebAction::SeatRecover {
                seat: problem.seat.clone(),
                action: crate::engine::RecoveryAction::OpenRouter,
                path: None,
            },
        };
        hub.apply(Ev::SeatIssue {
            kind: Kind::Members,
            problems: vec![problem.clone()],
        });
        hub.dispatch(action()).unwrap();
        assert!(commands.try_recv().is_ok());
        assert!(
            matches!(hub.dispatch(action()), Err(HubError::Conflict(message)) if message.contains("no longer needs attention"))
        );
        assert!(commands.try_recv().is_err());
        let mut other = problem.clone();
        other.seat = "member:two".into();
        hub.apply(Ev::SeatIssue {
            kind: Kind::Members,
            problems: vec![other],
        });
        assert_eq!(hub.lock().state.seat_recovery.len(), 1);
        assert_eq!(hub.lock().state.seat_recovery[0]["seat"], "member:two");
        hub.apply(Ev::SeatIssue {
            kind: Kind::Members,
            problems: vec![problem.clone()],
        });
        assert_eq!(hub.lock().state.seat_recovery.len(), 2);
        hub.dispatch(action()).unwrap();
        assert!(commands.try_recv().is_ok());
        hub.apply(Ev::Quote {
            kind: Kind::Members,
            quote: Default::default(),
            skipped: vec![],
            requires_price_approval: true,
        });
        assert!(hub.lock().seat_problems.is_empty());
        assert!(hub.lock().answered_seats.is_empty());
    }

    #[tokio::test]
    async fn unrelated_writer_quote_does_not_jump_from_idea() {
        let (hub, _) = yolo_quote_hub();
        hub.lock().state.screen = "idea".into();
        hub.apply(Ev::PricingCancelled(Kind::Members));
        hub.apply(Ev::Quote {
            kind: Kind::Members,
            quote: Default::default(),
            skipped: vec![],
            requires_price_approval: true,
        });
        assert_eq!(hub.lock().state.screen, "idea");
    }

    #[tokio::test]
    async fn recovery_fit_panel_is_visible_from_idea() {
        let (hub, _) = yolo_quote_hub();
        hub.lock().state.screen = "idea".into();
        hub.lock().state.yolo.run = false;
        hub.lock().fit(FitReport {
            kind: Kind::Members,
            too_small: vec![],
            needed: 1,
            pack_tokens: 1,
            swap_to: vec![],
            can_trim: true,
            has_tests: false,
            tests_cut: 0,
        });
        assert_eq!(hub.lock().state.screen, "run");
        assert!(hub.lock().state.fit.is_some());
    }
    #[tokio::test]
    async fn plain_yolo_without_seats_auto_approves() {
        for kind in [Kind::Members, Kind::Combine, Kind::Blow] {
            let (hub, mut commands) = yolo_quote_hub();
            hub.apply(Ev::Quote {
                kind,
                quote: Default::default(),
                skipped: vec![],
                requires_price_approval: false,
            });
            assert!(hub.lock().state.quote.is_none());
            assert!(matches!(commands.try_recv().unwrap(), Cmd::Approve));
            assert!(commands.try_recv().is_err());
        }
    }

    #[tokio::test]
    async fn a_review_never_says_prd_in_what_the_engine_reports() {
        let (hub, _commands) = yolo_quote_hub();
        hub.lock().state.mode = "review".into();
        hub.apply(Ev::Combine(CombineEv::Done {
            text: "The PRD the model wrote.".into(),
            warning: Some("The PRD is missing a section.".into()),
            cost: Cost::default(),
            path: PathBuf::from("x.md"),
        }));
        let combine = hub.snapshot()["combine"].to_string();
        assert!(combine.contains("The review is missing"), "{combine}");
        assert!(combine.contains("The PRD the model wrote."), "{combine}");
        hub.apply(Ev::Combine(CombineEv::Failed {
            reason: "No PRD came back.".into(),
            cost: Cost::default(),
        }));
        let combine = hub.snapshot()["combine"].to_string();
        assert!(combine.contains("No review came back."), "{combine}");
        hub.apply(Ev::Rule(RuleEv::Done {
            rulings: String::new(),
            v2: None,
            kept_v1: Some("The first PRD stays.".into()),
            warning: None,
            cost: Cost::default(),
            findings: crate::engine::Findings {
                text: String::new(),
                path: None,
            },
        }));
        let blow = hub.snapshot()["blow"].to_string();
        assert!(blow.contains("The first review stays."), "{blow}");
    }

    #[tokio::test]
    async fn the_quote_counts_the_code_as_the_terminal_does() {
        let (hub, _commands) = yolo_quote_hub();
        hub.lock().state.yolo.on = false;
        hub.lock().state.mode = "review".into();
        let rooms = vec![(CliKind::Claude, 100_000)];
        hub.apply(Ev::PlanRooms(rooms.clone()));
        let size = (80_000, 2_000);
        hub.apply(Ev::Pack(PackInfo {
            mode: Mode::Review,
            name: "demo".into(),
            repo: "demo".into(),
            files: 1,
            skipped: 0,
            lines: size.1,
            tokens: 70_000,
            est_tokens: 50_000,
            size,
            only_file: None,
            bytes: 80_000,
            hash: "h".into(),
        }));
        hub.apply(Ev::Seats(crate::price_words::tests::seats("high")));
        hub.apply(Ev::QuoteNote(vec![
            "Code pack: 1 files, 2000 lines, about 70000 tokens.".into(),
        ]));
        hub.apply(Ev::Quote {
            requires_price_approval: false,
            kind: Kind::Members,
            quote: Default::default(),
            skipped: vec![],
        });
        let about = crate::codeui::plan_tokens(&rooms, size).unwrap();
        let about = crate::codepack::fmt_tokens(about);
        let now = hub.snapshot();
        let notes = now["quote"]["notes"].to_string();
        let said = format!("about {about} tokens.");
        assert!(notes.contains(&said), "{said}: {notes}");
        assert_eq!(now["pack"]["tokens_about"], about.as_str());
    }

    #[tokio::test]
    async fn the_folders_box_plans_for_the_room_of_its_own_mode() {
        let (hub, _commands) = yolo_quote_hub();
        let (review, feature) = (
            vec![(CliKind::Claude, 100_000)],
            vec![(CliKind::Claude, 99_000)],
        );
        hub.apply(Ev::PlanRooms(review.clone()));
        hub.apply(Ev::FeatureRooms(feature.clone()));
        for (mode, rooms) in [(Mode::Review, review), (Mode::Feature, feature)] {
            hub.lock().state.mode = mode.key().into();
            assert_eq!(hub.run_rooms(), rooms, "{}", mode.key());
        }
    }

    #[tokio::test]
    async fn web_words_a_free_quote_like_the_terminal() {
        let (hub, _commands) = yolo_quote_hub();
        hub.lock().state.yolo.on = false;
        hub.lock().state.mode = "review".into();
        hub.apply(Ev::Seats(crate::price_words::tests::seats("high")));
        hub.apply(Ev::Quote {
            requires_price_approval: false,
            kind: Kind::Members,
            quote: Default::default(),
            skipped: vec![],
        });
        let quote = hub.snapshot()["quote"].clone();
        assert_eq!(
            quote["money"],
            "Free: $0 on OpenRouter. 3 seats on your plans; uses plan quota."
        );
        let after = quote["after"].as_str().unwrap();
        assert!(after.contains("about 20 to 25 minutes"), "{after}");
        let notes = quote["notes"].to_string();
        assert!(notes.contains("Opus: Claude plan"), "{notes}");
        assert!(!notes.contains("2.1.346"), "{notes}");
    }

    #[tokio::test]
    async fn web_keeps_note_batches_and_reports_every_seat_in_plain_words() {
        let t = tempfile::tempdir().unwrap();
        let cfg = HubConfig {
            members: vec![],
            base: t.path().into(),
            cap_usd: 3.0,
            yolo_file: None,
            env_file: None,
            allow: vec![],
        };
        let (cmd, _) = tokio::sync::mpsc::unbounded_channel();
        let (_, events) = tokio::sync::mpsc::unbounded_channel();
        let hub = WebHub::start(
            cfg,
            cmd,
            events,
            Arc::new(Mutex::new(Ledger::in_memory())),
            false,
            false,
        );
        hub.apply(Ev::QuoteNote(vec!["pack note".into()]));
        hub.apply(Ev::Seats(SeatQuote {
            cli: vec![CliLine {
                who: "muse".into(),
                kind: CliKind::Muse,
                model: "default".into(),
                version: "fixture".into(),
                effort: "low".into(),
            }],
            savings: Savings {
                baseline_typical: Some(37_300),
                openrouter_typical: 23_700,
                cli_typical: Some(13_600),
                ..Default::default()
            },
        }));
        hub.apply(Ev::QuoteNote(vec!["2 calls left".into()]));
        hub.apply(Ev::Quote {
            requires_price_approval: false,
            kind: Kind::Members,
            quote: Default::default(),
            skipped: vec![],
        });
        let snapshot = hub.snapshot().to_string();
        for expected in [
            "pack note",
            "2 calls left",
            "1 seat on your plans",
            "would be about $0.01",
        ] {
            assert!(snapshot.contains(expected), "{snapshot}");
        }
        assert!(!snapshot.contains("about $0.0373 typical"));
        hub.apply(Ev::QuoteNote(vec!["fresh quote".into()]));
        hub.apply(Ev::Quote {
            requires_price_approval: false,
            kind: Kind::Members,
            quote: Default::default(),
            skipped: vec![],
        });
        assert!(!hub.snapshot().to_string().contains("pack note"));
        hub.apply(Ev::SeatIssue {
            kind: Kind::Members,
            problems: ["one", "two", "three"]
                .into_iter()
                .map(|who| SeatProblem {
                    leader_capacity_writers: None,
                    during_run: false,
                    out_of_credits: false,
                    proof: false,
                    seat: format!("member:{who}"),
                    who: who.into(),
                    kind: CliKind::Muse,
                    outcome: CliOutcome::Unproven,
                    detail: "complete proof required".into(),
                    candidate: None,
                    openrouter_model: "vendor/own".into(),
                })
                .collect(),
        });
        let snapshot = hub.snapshot().to_string();
        for who in ["one", "two", "three"] {
            assert!(
                snapshot.contains(&format!("{who} on muse: version needs proof")),
                "{snapshot}"
            );
        }
        assert!(snapshot.contains("seat_recovery"));
        assert!(!snapshot.contains("\"action\":\"prove\""));
        assert!(snapshot.contains(if cfg!(target_os = "linux") {
            "Install the pinned Muse 1.5.1 (1.4.28 also accepted)"
        } else {
            "Why this machine needs a reviewed record"
        }));
        assert!(snapshot.contains("\"action\":\"reinstall\""));
        assert!(!snapshot.contains("Unproven"));
    }
    #[tokio::test]
    async fn web_leader_capacity_lists_match_typed_roster_options() {
        for count in [2, 3, 5] {
            let t = tempfile::tempdir().unwrap();
            let cfg = HubConfig {
                members: vec![],
                base: t.path().into(),
                cap_usd: 3.0,
                yolo_file: None,
                env_file: None,
                allow: vec![],
            };
            let (cmd, _) = tokio::sync::mpsc::unbounded_channel();
            let (_, events) = tokio::sync::mpsc::unbounded_channel();
            let hub = WebHub::start(
                cfg,
                cmd,
                events,
                Arc::new(Mutex::new(Ledger::in_memory())),
                false,
                false,
            );
            let problem = SeatProblem {
                leader_capacity_writers: Some(count),
                during_run: false,
                out_of_credits: false,
                proof: false,
                seat: "leader".into(),
                who: "Squad Leader".into(),
                kind: CliKind::Muse,
                outcome: CliOutcome::TooBig,
                detail: "arbitrary localized text".into(),
                candidate: None,
                openrouter_model: "vendor/own".into(),
            };
            let options = problem.stage_options(Kind::Members, false);
            hub.apply(Ev::SeatIssue {
                kind: Kind::Members,
                problems: vec![problem],
            });
            let snapshot = hub.snapshot().to_string();
            for option in &options {
                assert!(snapshot.contains(option), "{snapshot}");
            }
            assert!(options[0].contains("Squad Leader and ruling on OpenRouter"));
            assert_eq!(options[1].starts_with("Back"), count == 2);
            assert_eq!(options[2], "Cancel");
        }
    }
}

#[cfg(test)]
mod seats_overlay_tests {
    use super::*;

    #[tokio::test]
    async fn a_writer_too_big_for_its_plan_offers_the_folders_box_in_a_code_mode() {
        for (mode, offered) in [("review", true), ("feature", true), ("plan", false)] {
            let (cmd, _commands) = tokio::sync::mpsc::unbounded_channel();
            let (_, events) = tokio::sync::mpsc::unbounded_channel();
            let cfg = HubConfig {
                members: vec![],
                base: PathBuf::new(),
                cap_usd: 3.,
                yolo_file: None,
                env_file: None,
                allow: vec![],
            };
            let ledger = Arc::new(Mutex::new(crate::money::Ledger::in_memory()));
            let hub = WebHub::start(cfg, cmd, events, ledger, false, false);
            hub.lock().state.mode = mode.into();
            hub.apply(Ev::RunRooms(vec![(CliKind::Claude, 1_000)]));
            let problem = SeatProblem {
                leader_capacity_writers: None,
                during_run: false,
                out_of_credits: false,
                proof: false,
                seat: "member:writer".into(),
                who: "writer".into(),
                kind: CliKind::Claude,
                outcome: CliOutcome::TooBig,
                detail: "The code is about 2.0k tokens. This plan takes about 1.0k per run.".into(),
                candidate: None,
                openrouter_model: "v/m".into(),
            };
            hub.apply(Ev::SeatIssue {
                kind: Kind::Members,
                problems: vec![problem],
            });
            let options = hub.snapshot()["seat_recovery"][0]["options"].to_string();
            assert_eq!(
                options.contains("Limit to some folders or files (type-ahead) (recommended)"),
                offered,
                "{mode}: {options}"
            );
            if !offered {
                continue;
            }
            let recovery = &hub.snapshot()["seat_recovery"][0];
            assert_eq!(recovery["title"], "Writer: Claude plan");
            assert_eq!(recovery["size_only"], true);
            // A refused folders choice comes back in the box.
            let problem = hub.lock().seat_problems[0].1.clone();
            hub.lock().state.fit = Some(json!({}));
            hub.dispatch(ActionRequest {
                request_id: None,
                expected_revision: None,
                action: WebAction::FitPaths {
                    paths: vec!["src/web/".into()],
                },
            })
            .unwrap();
            hub.apply(Ev::SeatIssue {
                kind: Kind::Members,
                problems: vec![problem],
            });
            hub.dispatch(ActionRequest {
                request_id: None,
                expected_revision: None,
                action: WebAction::SeatRecover {
                    seat: "member:writer".into(),
                    action: RecoveryAction::LimitPaths,
                    path: None,
                },
            })
            .unwrap();
            let now = hub.snapshot();
            assert!(now["seat_recovery"].as_array().is_none_or(Vec::is_empty));
            let said = now["fit"]["plans"].to_string();
            assert!(said.contains("takes up to about 1.0k per run"), "{said}");
            assert_eq!(now["fit"]["typed"], "src/web/");
        }
    }
    #[tokio::test]
    async fn remote_seat_actions_never_reach_engine_or_expose_shadow_views() {
        let (cmd, mut commands) = tokio::sync::mpsc::unbounded_channel();
        let (_, events) = tokio::sync::mpsc::unbounded_channel();
        let hub = WebHub::start(
            HubConfig {
                members: vec![],
                base: PathBuf::new(),
                cap_usd: 3.,
                yolo_file: None,
                env_file: None,
                allow: vec![],
            },
            cmd,
            events,
            Arc::new(Mutex::new(crate::money::Ledger::in_memory())),
            false,
            false,
        );
        for action in [
            WebAction::SeatsReload,
            WebAction::SeatsConfigure {
                command: crate::cli_seats::walkthrough::Action::Open,
            },
            WebAction::SeatsConfigure {
                command: crate::cli_seats::walkthrough::Action::Choose("show".into()),
            },
        ] {
            assert!(
                matches!(hub.dispatch(ActionRequest { request_id: None, expected_revision: None, action }), Err(HubError::Conflict(s)) if s == "Seat setup is only available on the machine running Squad")
            );
        }
        assert!(commands.try_recv().is_err());
        hub.apply(Ev::SeatsConfig(Some(
            crate::cli_seats::walkthrough::View::unavailable("private host path"),
        )));
        assert!(hub.snapshot().get("seats_config").is_none());
    }

    #[tokio::test]
    async fn web_walkthrough_forwards_typed_actions_and_omits_absent_overlay() {
        let (cmd, mut commands) = tokio::sync::mpsc::unbounded_channel();
        let (_, events) = tokio::sync::mpsc::unbounded_channel();
        let hub = WebHub::start(
            HubConfig {
                members: vec![],
                base: PathBuf::from("/tmp"),
                cap_usd: 3.,
                yolo_file: None,
                env_file: None,
                allow: vec![],
            },
            cmd,
            events,
            Arc::new(Mutex::new(crate::money::Ledger::in_memory())),
            false,
            true,
        );
        assert!(hub.snapshot().get("seats_config").is_none());
        for (action, save) in [
            (
                WebAction::SeatsConfigure {
                    command: crate::cli_seats::walkthrough::Action::Open,
                },
                false,
            ),
            (WebAction::SeatsReload, true),
        ] {
            hub.dispatch(ActionRequest {
                request_id: None,
                expected_revision: None,
                action,
            })
            .unwrap();
            let cmd = commands.recv().await.unwrap();
            assert!(if save {
                matches!(cmd, Cmd::SeatsReload)
            } else {
                matches!(
                    cmd,
                    Cmd::SeatsConfigure(crate::cli_seats::walkthrough::Action::Open)
                )
            });
        }
        hub.apply(Ev::SeatsConfig(Some(
            crate::cli_seats::walkthrough::View::waiting(),
        )));
        let request = |action| ActionRequest {
            request_id: None,
            expected_revision: None,
            action,
        };
        assert!(matches!(
            hub.dispatch(request(WebAction::Reset)),
            Err(HubError::Conflict(_))
        ));
        assert!(commands.try_recv().is_err());
        hub.apply(Ev::SeatsConfig(None));
        for status in ["pricing", "running", "repairing"] {
            hub.lock().state.combine.status = status.into();
            assert!(matches!(
                hub.dispatch(request(WebAction::SeatsConfigure {
                    command: crate::cli_seats::walkthrough::Action::Open
                })),
                Err(HubError::Conflict(_))
            ));
            assert!(commands.try_recv().is_err());
        }
    }
}

#[cfg(test)]
mod fallback_label_tests {
    use super::*;
    #[test]
    fn a_failed_or_new_attempt_drops_the_fallback_label() {
        let mut stage = StageView::idle();
        stage.begin();
        stage.via = Some("own".into());
        stage.failed("HTTP 402".into(), &Cost::default());
        assert_eq!(stage.via, None);
        stage.via = Some("own".into());
        stage.begin();
        assert_eq!(stage.via, None);
    }
}

#[cfg(test)]
mod ask_tests {
    use super::*;
    use crate::{
        ask::AskOption,
        money::{Ledger, QuoteLine},
    };
    use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

    fn hub(yolo: bool) -> (Arc<WebHub>, UnboundedReceiver<Cmd>) {
        let (cmd, commands) = unbounded_channel();
        let (_, events) = unbounded_channel();
        let hub = WebHub::start(
            HubConfig {
                members: vec![],
                base: PathBuf::from("/tmp"),
                cap_usd: 3.,
                yolo_file: None,
                env_file: None,
                allow: vec![],
            },
            cmd,
            events,
            Arc::new(Mutex::new(Ledger::in_memory())),
            yolo,
            false,
        );
        {
            let mut inner = hub.lock();
            inner.state.members = (0..2)
                .map(|i| {
                    let mut writer = StageView::idle();
                    writer.status = "done".into();
                    MemberView {
                        nick: format!("w{i}"),
                        model: "m".into(),
                        writer,
                        attack: StageView::idle(),
                    }
                })
                .collect();
        }
        (hub, commands)
    }

    #[tokio::test]
    async fn a_sat_out_attacker_stays_visible_and_is_not_a_failure() {
        let (hub, _commands) = hub(false);
        hub.apply(Ev::Attack(0, MemberEv::SatOut("too large".into())));
        {
            let inner = hub.lock();
            let lane = &inner.state.members[0].attack;
            assert_eq!(lane.status, "skipped");
            assert_eq!(lane.reason.as_deref(), Some("too large"));
        }
        let cfg = HubConfig {
            members: vec![crate::config::Member {
                nick: "w0".into(),
                model: "m".into(),
            }],
            base: PathBuf::from("/tmp"),
            cap_usd: 3.,
            yolo_file: None,
            env_file: None,
            allow: vec![],
        };
        let run = files::SavedRun {
            dir: files::OutputDir {
                path: "/tmp/sat-out".into(),
                name: "sat-out".into(),
            },
            idea: "idea".into(),
            plans: vec![None],
            ultimate: None,
            v2: None,
            findings: Some(files::SavedFile {
                text: "\n## Dropped: quote not found in the PRD\n\n### w0: sat out\n\ntoo large\n"
                    .into(),
                path: "/tmp/sat-out/findings.md".into(),
            }),
            idea_guessed: false,
            costs: None,
        };
        hub.lock().open_saved(&cfg, run);
        let inner = hub.lock();
        assert_eq!(inner.state.members[0].attack.status, "skipped");
        assert_eq!(
            inner.state.members[0].attack.reason.as_deref(),
            Some("too large")
        );
    }

    #[test]
    fn a_sat_out_round_keeps_nothing_of_the_round_before() {
        let mut lane = StageView::idle();
        lane.prompt("Attack".into(), "m".into(), None, "old prompt".into());
        lane.text = "old findings".into();
        lane.think = "old thought".into();
        lane.cost_micros = 7;
        lane.status = "done".into();
        lane.sat_out("too large".into());
        assert_eq!(lane.status, "skipped");
        assert!(lane.text.is_empty() && lane.think.is_empty() && lane.prompts.is_empty());
        // What the round before cost still counts.
        assert_eq!((lane.cost_micros, lane.banked_micros), (0, 7));
    }

    fn act(hub: &WebHub, action: Value) -> Result<Value, HubError> {
        hub.dispatch(ActionRequest {
            request_id: None,
            expected_revision: None,
            action: serde_json::from_value(action).unwrap(),
        })
    }

    fn quote(labels: &[&str]) -> Ev {
        Ev::Quote {
            kind: Kind::Combine,
            quote: Quote {
                lines: labels
                    .iter()
                    .map(|label| QuoteLine {
                        label: (*label).into(),
                        model: "m".into(),
                        micros: 10,
                    })
                    .collect(),
                ..Quote::default()
            },
            skipped: vec![],
            requires_price_approval: false,
        }
    }

    fn cost(micros: Micros) -> Cost {
        Cost {
            micros,
            ..Cost::default()
        }
    }

    fn questions() -> Ev {
        Ev::Ask(AskEv::Questions {
            questions: vec![Question {
                question: "Who is it for?".into(),
                options: ["Kids", "Adults"]
                    .map(|label| AskOption {
                        label: label.into(),
                        means: format!("{label} first."),
                        votes: 1,
                    })
                    .into(),
                why_first: "Simpler.".into(),
            }],
            cost: cost(40),
        })
    }

    fn key(hub: &WebHub) -> Value {
        hub.snapshot()["ask"]["key"].clone()
    }

    fn drain(commands: &mut UnboundedReceiver<Cmd>) -> Vec<Cmd> {
        std::iter::from_fn(|| commands.try_recv().ok()).collect()
    }

    #[tokio::test]
    async fn the_quote_says_asking_only_with_the_request_and_the_line_and_skip_reprices() {
        let (hub, mut commands) = hub(false);
        act(&hub, json!({"type": "prepare_combine_asking"})).unwrap();
        assert!(matches!(
            drain(&mut commands)[..],
            [Cmd::PrepareCombineAsking]
        ));
        hub.apply(quote(&["Combine"]));
        assert!(hub.snapshot()["quote"].get("asking").is_none());
        assert!(act(&hub, json!({"type": "prepare_combine"})).is_err());
        hub.lock().state.quote = None;

        act(&hub, json!({"type": "prepare_combine_asking"})).unwrap();
        hub.apply(quote(&["Your questions", "Combine"]));
        assert_eq!(hub.snapshot()["quote"]["asking"], true);
        assert!(act(&hub, json!({"type": "prepare_combine_asking"})).is_err());
        drain(&mut commands);
        act(&hub, json!({"type": "prepare_combine"})).unwrap();
        assert!(matches!(drain(&mut commands)[..], [Cmd::PrepareCombine]));
        assert!(hub.snapshot()["quote"].is_null());
        assert_eq!(hub.snapshot()["pricing"], "combine");
        hub.apply(quote(&["Your questions", "Combine"]));
        assert!(hub.snapshot()["quote"].get("asking").is_none());
    }

    #[tokio::test]
    async fn code_modes_and_yolo_runs_never_ask() {
        let (hub, mut commands) = hub(false);
        hub.lock().state.mode = Mode::Review.key().into();
        act(&hub, json!({"type": "prepare_combine_asking"})).unwrap();
        assert!(matches!(drain(&mut commands)[..], [Cmd::PrepareCombine]));
        {
            let mut inner = hub.lock();
            inner.state.mode = Mode::Plan.key().into();
            inner.state.yolo.on = true;
            inner.state.yolo.run = true;
        }
        act(&hub, json!({"type": "prepare_combine_asking"})).unwrap();
        assert!(matches!(drain(&mut commands)[..], [Cmd::PrepareCombine]));
    }

    #[tokio::test]
    async fn answers_are_checked_and_only_the_first_is_sent() {
        let (hub, mut commands) = hub(false);
        let decide = |answers: Value| {
            let key = serde_json::from_value::<QuoteKey>(key(&hub)).unwrap_or(QuoteKey {
                generation: 0,
                seq: 0,
            });
            act(
                &hub,
                json!({"type": "decide", "key": key, "answers": answers}),
            )
        };
        assert!(matches!(decide(json!([])), Err(HubError::Conflict(_))));
        hub.apply(Ev::Ask(AskEv::Running));
        hub.apply(Ev::Ask(AskEv::Retrying("Trying again.".into())));
        assert_eq!(hub.snapshot()["ask"]["status"], "running");
        assert_eq!(hub.snapshot()["ask"]["note"], "Trying again.");
        assert!(matches!(decide(json!([])), Err(HubError::Conflict(_))));
        hub.apply(questions());
        let state = hub.snapshot();
        assert_eq!(state["ask"]["status"], "waiting");
        assert!(state["ask"]["note"].is_null());
        assert_eq!(
            state["ask"]["questions"][0]["options"][1]["label"],
            "Adults"
        );
        assert!(state["ask"]["since_ms"].as_u64().unwrap() > 0);
        assert_eq!(state["session_micros"], 40);
        for bad in [
            json!([{"pick": "leader"}, {"pick": "leader"}]),
            json!([{"pick": "option", "index": 2}]),
            json!([{"pick": "custom", "text": "  "}]),
            json!([{"pick": "custom", "text": "é".repeat(CUSTOM_CHARS + 1)}]),
        ] {
            assert!(matches!(decide(bad), Err(HubError::Bad(_))));
        }
        for action in ["prepare_combine", "prepare_blow", "reset"] {
            assert!(act(&hub, json!({"type": action})).is_err(), "{action}");
        }
        assert!(drain(&mut commands).is_empty());
        decide(json!([{"pick": "custom", "text": "é".repeat(CUSTOM_CHARS)}])).unwrap();
        assert!(matches!(decide(json!([])), Err(HubError::Conflict(_))));
        assert!(matches!(
            act(&hub, json!({"type": "cancel_combine", "key": key(&hub)})),
            Err(HubError::Conflict(_))
        ));
        assert!(matches!(&drain(&mut commands)[..], [Cmd::Decide(a)] if a.len() == 1));
        let state = hub.snapshot();
        assert_eq!(state["ask"]["status"], "decided");
        assert_eq!(state["ask"]["answers"][0]["pick"], "custom");
        assert_eq!(state["ask"]["questions"][0]["question"], "Who is it for?");
        // A real failure of the combine keeps what was decided.
        hub.apply(Ev::Combine(CombineEv::Failed {
            reason: "no".into(),
            cost: cost(0),
        }));
        assert_eq!(hub.snapshot()["ask"]["status"], "decided");
        act(&hub, json!({"type": "reset"})).unwrap();
        assert!(hub.snapshot()["ask"].is_null());
    }

    #[tokio::test]
    async fn a_cancelled_combine_clears_the_questions_and_keeps_their_cost() {
        let t = tempfile::tempdir().unwrap();
        let (hub, mut commands) = hub(false);
        for waiting in [false, true] {
            hub.apply(Ev::Ask(AskEv::Running));
            if waiting {
                hub.apply(questions());
            }
            let cancel = json!({"type": "cancel_combine", "key": key(&hub)});
            act(&hub, cancel.clone()).unwrap();
            assert!(matches!(drain(&mut commands)[..], [Cmd::Decline]));
            assert!(hub.snapshot()["ask"].is_null());
            assert!(act(&hub, cancel).is_err());
            // Already on its way when the cancel was sent.
            hub.apply(Ev::Ask(AskEv::Skipped {
                reason: "late".into(),
                cost: cost(2),
            }));
            assert!(hub.snapshot()["ask"].is_null());
            hub.apply(Ev::Combine(CombineEv::Failed {
                reason: "Cancelled before the combine.".into(),
                cost: cost(0),
            }));
        }
        // Cancelled by the engine itself (Cmd::Cancel).
        hub.apply(questions());
        hub.apply(Ev::Combine(CombineEv::Failed {
            reason: "Cancelled.".into(),
            cost: cost(0),
        }));
        assert!(hub.snapshot()["ask"].is_null());
        assert_eq!(hub.snapshot()["session_micros"], 84);
        hub.apply(Ev::Started {
            folder: t.path().into(),
        });
        let run = std::fs::read_to_string(t.path().join("run.json")).unwrap();
        let run: Value = serde_json::from_str(&run).unwrap();
        let ask = run["stages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["stage"] == "ask")
            .unwrap();
        assert_eq!(ask["micros"], 84);
    }

    #[tokio::test]
    async fn yolo_never_answers_and_a_skip_shows_its_reason() {
        let (hub, mut commands) = hub(false);
        hub.apply(Ev::Ask(AskEv::Running));
        hub.apply(questions());
        act(&hub, json!({"type": "yolo", "on": true})).unwrap();
        hub.lock().state.yolo.run = false;
        hub.lock().state.yolo.paused = true;
        act(&hub, json!({"type": "yolo_resume"})).unwrap();
        assert!(drain(&mut commands).is_empty());
        assert_eq!(hub.snapshot()["ask"]["status"], "waiting");

        let mut live = hub.subscribe(None).live;
        hub.apply(Ev::Ask(AskEv::Skipped {
            reason: "Nothing to ask.".into(),
            cost: cost(1),
        }));
        let event = live.try_recv().unwrap();
        assert_eq!(event.name, "state");
        assert_eq!(event.data["ask"]["status"], "skipped");
        assert_eq!(event.data["ask"]["note"], "Nothing to ask.");
    }

    #[tokio::test]
    async fn the_question_cost_is_saved_at_once_and_stays_in_the_total() {
        let t = tempfile::tempdir().unwrap();
        let (hub, _commands) = hub(false);
        hub.apply(Ev::Started {
            folder: t.path().into(),
        });
        let saved = || {
            let run = std::fs::read_to_string(t.path().join("run.json")).unwrap();
            let run: Value = serde_json::from_str(&run).unwrap();
            let stages = run["stages"].as_array().unwrap();
            stages.iter().find(|s| s["stage"] == "ask").unwrap()["micros"].clone()
        };
        hub.apply(Ev::Ask(AskEv::Running));
        hub.apply(questions());
        assert_eq!(saved(), 40);
        act(&hub, json!({"type": "cancel_combine", "key": key(&hub)})).unwrap();
        let mut live = hub.subscribe(None).live;
        hub.apply(Ev::Ask(AskEv::Skipped {
            reason: "late".into(),
            cost: cost(2),
        }));
        assert_eq!(saved(), 42);
        assert_eq!(live.try_recv().unwrap().data["ask_micros"], 42);
        assert!(hub.snapshot()["ask"].is_null());
    }

    #[tokio::test]
    async fn a_new_combine_price_clears_the_old_questions_but_not_their_cost() {
        for ended in [
            questions(),
            Ev::Ask(AskEv::Skipped {
                reason: "Nothing to ask.".into(),
                cost: cost(40),
            }),
        ] {
            let (hub, _commands) = hub(false);
            hub.apply(ended);
            if hub.snapshot()["ask"]["status"] == "waiting" {
                let decide = json!({"type": "decide", "key": key(&hub), "answers": []});
                act(&hub, decide).unwrap();
            }
            hub.apply(Ev::Combine(CombineEv::Failed {
                reason: "no".into(),
                cost: cost(0),
            }));
            assert!(!hub.snapshot()["ask"].is_null());
            let mut live = hub.subscribe(None).live;
            hub.apply(Ev::Pricing(Kind::Combine));
            assert_eq!(live.try_recv().unwrap().name, "pricing");
            assert!(live.try_recv().unwrap().data["ask"].is_null());
            assert_eq!(hub.snapshot()["ask_micros"], 40);
        }
    }

    #[tokio::test]
    async fn an_old_round_can_neither_answer_nor_cancel_the_new_one() {
        let (hub, mut commands) = hub(false);
        hub.apply(Ev::Ask(AskEv::Running));
        let old = key(&hub);
        hub.apply(questions());
        assert_eq!(key(&hub), old);
        hub.apply(Ev::Pricing(Kind::Combine));
        hub.apply(Ev::Ask(AskEv::Running));
        let early = json!({"type": "cancel_combine", "key": old});
        assert!(matches!(
            act(&hub, early.clone()),
            Err(HubError::Conflict(_))
        ));
        hub.apply(questions());
        assert_ne!(key(&hub), old);
        let decide = json!({"type": "decide", "key": old, "answers": []});
        for stale in [decide, early] {
            assert!(matches!(act(&hub, stale), Err(HubError::Conflict(_))));
        }
        assert!(drain(&mut commands).is_empty());
        assert_eq!(hub.snapshot()["ask"]["status"], "waiting");
    }

    #[tokio::test]
    async fn a_skipped_writer_leads_to_the_same_combine_price_as_asking_for_it() {
        for (mode, asks) in [(Mode::Plan, true), (Mode::Review, false)] {
            let (hub, mut commands) = hub(false);
            {
                let mut inner = hub.lock();
                inner.state.mode = mode.key().into();
                inner.skip_pending = true;
                inner.continue_after_skip();
                assert_eq!(inner.asking_requested, asks);
            }
            let sent = drain(&mut commands);
            assert_eq!(matches!(sent[..], [Cmd::PrepareCombineAsking]), asks);
            assert_eq!(matches!(sent[..], [Cmd::PrepareCombine]), !asks);
        }
    }

    #[tokio::test]
    async fn a_running_combine_cannot_be_priced_again() {
        let (hub, mut commands) = hub(false);
        for status in ["pricing", "running", "repairing"] {
            hub.lock().state.combine.status = status.into();
            for action in ["prepare_combine", "prepare_combine_asking"] {
                assert!(matches!(
                    act(&hub, json!({"type": action})),
                    Err(HubError::Conflict(_))
                ));
            }
        }
        assert!(drain(&mut commands).is_empty());
    }
}
