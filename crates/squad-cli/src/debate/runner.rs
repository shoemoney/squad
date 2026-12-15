//! The debate engine: prices the debate, runs its turns one after another, then the judge, and
//! writes the summary on request. It runs as one task beside the main engine, which hands it
//! every [`DebateCmd`] and forwards its [`DebateEv`]s to the screen.
//!
//! Every call goes through the engine's own retry chain (3 tries, a flat wait, held against the
//! daily cap before it is sent and settled at its real cost). A debater that fails for good
//! stops the debate and asks what to do: try again, swap in the fallback, or judge what exists.
use super::rules::{self, Side, Turn};
pub use super::seats::Role;
use crate::{
    engine::{AttemptInfo, Ev, Shared, Step, send_delta, short_model, skipped},
    money::{self, CallPlan, Cost, Micros, Quote, QuoteLine},
    openrouter::{self, Catalog},
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};
use tokio::sync::{
    mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    watch,
};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// A fresh id for one price-and-run. The screen makes it, the engine stamps every event with it,
/// and the screen drops any event whose stamp is not the one it is waiting on.
pub fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

/// What the user chose on the way in.
#[derive(Clone, Debug)]
pub struct Setup {
    pub prompt: String,
    pub a: String,
    pub b: String,
    pub judge: String,
    pub rounds: usize,
}

/// What the summary is written from.
#[derive(Clone, Debug)]
pub struct SummaryJob {
    pub prompt: String,
    pub rounds: usize,
    pub transcript: Vec<Turn>,
    pub ruling: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Call the same thing again.
    Retry,
    Recheck,
    Consent,
    Back,
    /// Call the configured fallback models instead of the debater.
    Fallback,
    /// Stop arguing and judge what exists (or, for a failed judge, finish without a ruling).
    EndAndJudge,
}

/// From the screen to the debate engine.
#[derive(Debug)]
pub enum DebateCmd {
    /// List the models that can be picked, with their prices.
    Catalog,
    /// Price a debate (events come back stamped with the id). Nothing is sent until `Approve`.
    Prepare(Setup, u64),
    /// Price the Squad Leader's summary. Nothing is sent until `Approve`.
    PrepareSummary(SummaryJob, u64),
    /// Spend what the last quote showed.
    Approve,
    /// Drop the last quote.
    Decline,
    /// The answer to a [`TurnEv::Failed`].
    Decide(Decision),
    /// Abort whatever is running.
    Stop,
    /// Bound the Squad Leader's summary of a debate that has not been argued yet, from turns of
    /// the longest allowed length. Answers `DebateEv::Quote { summary: true }` stamped with the
    /// id; leaves a pending quote alone. For the MCP server.
    EstimateSummary(Setup, u64),
}

/// A model that can be picked.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelRow {
    pub id: String,
    pub label: String,
    /// USD per million tokens.
    pub prompt_m: f64,
    pub output_m: f64,
    pub context: u64,
}

#[derive(Clone, Debug)]
pub enum TurnEv {
    Running,
    /// The exact messages about to be sent.
    Prompt {
        label: String,
        model: String,
        system: Option<String>,
        user: String,
    },
    Text(String),
    Think(String),
    Retrying(String),
    /// A fallback model is being called.
    Fallback(String),
    Done {
        text: String,
        /// The model that really wrote it (a fallback, if one took over).
        model: String,
        cost: Cost,
        warning: Option<String>,
    },
    Failed {
        reason: String,
        cost: Cost,
        can_fallback: bool,
        seat: Option<Box<crate::engine::SeatProblem>>,
    },
}

/// From the debate engine to the screen.
#[derive(Clone, Debug)]
pub enum DebateEv {
    Catalog(Vec<ModelRow>),
    Seats(crate::cli_seats::plan::SeatQuote),
    SeatIssue {
        role: Role,
        problems: Vec<crate::engine::SeatProblem>,
    },
    SeatConsent {
        recovery: bool,
        can_fallback: bool,
        role: Role,
        quote: Quote,
    },
    CatalogFailed(String),
    Pricing,
    Quote {
        quote: Quote,
        summary: bool,
    },
    Failed(String),
    Started,
    Turn(usize, TurnEv),
    Judge(TurnEv),
    Summary(TurnEv),
    /// The debate and its judging are over.
    Finished,
    /// Any of the above, stamped with the id of the Prepare it belongs to. The screen drops
    /// the ones that are not its current id (a cancelled price, a stopped run).
    For(u64, Box<DebateEv>),
}

enum Pending {
    Debate {
        setup: Setup,
        total: Micros,
        id: u64,
    },
    Summary {
        plan: CallPlan,
        system: String,
        user: String,
        id: u64,
    },
}

struct Run {
    /// Set to stop the run: the call in flight is settled and every unused hold released.
    stop: watch::Sender<bool>,
    /// What was approved but not yet used by a call.
    pool: Arc<Mutex<Micros>>,
    decide: UnboundedSender<Decision>,
}

fn emit(s: &Shared, ev: DebateEv) {
    let _ = s.tx.send(Ev::Debate(ev));
}

fn emit_id(s: &Shared, id: u64, ev: DebateEv) {
    emit(s, DebateEv::For(id, Box::new(ev)));
}

/// Start the debate engine; the returned sender is where the main engine forwards commands.
pub(crate) fn spawn(shared: Arc<Shared>) -> UnboundedSender<DebateCmd> {
    let (tx, mut rx) = unbounded_channel::<DebateCmd>();
    tokio::spawn(async move {
        let seat_tx = super::seats::spawn(shared.clone());
        let mut seat_active = false;
        let mut pending: Option<Pending> = None;
        let mut run: Option<Run> = None;
        while let Some(cmd) = rx.recv().await {
            if matches!(
                cmd,
                DebateCmd::Prepare(_, _) | DebateCmd::PrepareSummary(_, _)
            ) {
                let next_seat =
                    super::seats::enabled(&shared, matches!(cmd, DebateCmd::PrepareSummary(_, _)));
                if next_seat != seat_active {
                    pending = None;
                    if let Some(old) = run.take() {
                        let _ = old.stop.send(true);
                        release_pool(&shared, &old.pool);
                    }
                    if seat_active {
                        let _ = seat_tx.send(DebateCmd::Stop);
                    }
                }
            }
            match &cmd {
                DebateCmd::Prepare(_, _) => seat_active = super::seats::enabled(&shared, false),
                DebateCmd::PrepareSummary(_, _) => {
                    seat_active = super::seats::enabled(&shared, true)
                }
                _ => {}
            }
            let routed = if matches!(cmd, DebateCmd::EstimateSummary(_, _)) {
                super::seats::enabled(&shared, true)
            } else {
                seat_active
            };
            if routed && !matches!(cmd, DebateCmd::Catalog) {
                let _ = seat_tx.send(cmd);
                continue;
            }
            match cmd {
                DebateCmd::Catalog => match catalog_rows(&shared).await {
                    Ok(rows) => emit(&shared, DebateEv::Catalog(rows)),
                    Err(e) => emit(&shared, DebateEv::CatalogFailed(e)),
                },
                DebateCmd::Prepare(setup, id) => {
                    pending = None;
                    emit_id(&shared, id, DebateEv::Pricing);
                    match quote_debate(&shared, &setup).await {
                        Ok((quote, total)) => {
                            pending = Some(Pending::Debate { setup, total, id });
                            emit_id(
                                &shared,
                                id,
                                DebateEv::Quote {
                                    quote,
                                    summary: false,
                                },
                            );
                        }
                        Err(e) => emit_id(&shared, id, DebateEv::Failed(e)),
                    }
                }
                DebateCmd::PrepareSummary(job, id) => {
                    pending = None;
                    emit_id(&shared, id, DebateEv::Pricing);
                    match quote_summary(&shared, &job).await {
                        Ok((quote, plan, system, user)) => {
                            pending = Some(Pending::Summary {
                                plan,
                                system,
                                user,
                                id,
                            });
                            emit_id(
                                &shared,
                                id,
                                DebateEv::Quote {
                                    quote,
                                    summary: true,
                                },
                            );
                        }
                        Err(e) => emit_id(&shared, id, DebateEv::Failed(e)),
                    }
                }
                DebateCmd::EstimateSummary(setup, id) => {
                    let turn = "x".repeat(TURN_CHARS);
                    let job = SummaryJob {
                        prompt: setup.prompt.clone(),
                        rounds: setup.rounds,
                        transcript: (0..setup.rounds * 2)
                            .map(|t| Turn {
                                backend: None,
                                round: rules::round_of(t),
                                side: rules::speaker(t),
                                text: turn.clone(),
                            })
                            .collect(),
                        ruling: "x".repeat(rules::JUDGE_TOKENS as usize * 3),
                    };
                    match quote_summary(&shared, &job).await {
                        Ok((quote, ..)) => emit_id(
                            &shared,
                            id,
                            DebateEv::Quote {
                                quote,
                                summary: true,
                            },
                        ),
                        Err(e) => emit_id(&shared, id, DebateEv::Failed(e)),
                    }
                }
                DebateCmd::Decline => pending = None,
                DebateCmd::Approve => {
                    let Some(job) = pending.take() else { continue };
                    let (need, id) = match &job {
                        Pending::Debate { total, id, .. } => (*total, *id),
                        Pending::Summary { plan, id, .. } => (plan.max_micros, *id),
                    };
                    let held = shared
                        .ledger
                        .lock()
                        .map_err(|_| crate::money::Refusal::Storage)
                        .and_then(|mut l| l.reserve(need, shared.cap()));
                    if let Err(refusal) = held {
                        emit_id(&shared, id, DebateEv::Failed(refusal.to_string()));
                        continue;
                    }
                    if let Some(old) = run.take() {
                        // A second Approve replaces the run: stop the old one and free its money.
                        let _ = old.stop.send(true);
                        release_pool(&shared, &old.pool);
                    }
                    let pool = Arc::new(Mutex::new(need));
                    let (decide, decide_rx) = unbounded_channel();
                    let s = shared.clone();
                    let p = pool.clone();
                    let (stop, stop_rx) = watch::channel(false);
                    match job {
                        Pending::Debate { setup, .. } => {
                            tokio::spawn(async move {
                                run_debate(s, id, setup, p, decide_rx, stop_rx).await
                            });
                        }
                        Pending::Summary {
                            plan, system, user, ..
                        } => {
                            tokio::spawn(async move {
                                run_summary(s, id, plan, system, user, p, stop_rx).await
                            });
                        }
                    }
                    run = Some(Run { stop, pool, decide });
                }
                DebateCmd::Decide(decision) => {
                    if let Some(r) = &run {
                        let _ = r.decide.send(decision);
                    }
                }
                DebateCmd::Stop => {
                    pending = None;
                    if let Some(r) = run.take() {
                        // Not aborted: the call in flight is settled at what it can cost, and the
                        // run releases whatever is left of its approved money, then goes quiet.
                        let _ = r.stop.send(true);
                        release_pool(&shared, &r.pool);
                    }
                }
            }
        }
    });
    tx
}

pub(crate) fn release_pool(s: &Shared, pool: &Mutex<Micros>) {
    let left = pool
        .lock()
        .map(|mut p| std::mem::take(&mut *p))
        .unwrap_or(0);
    s.release(left);
}

/// Take `need` out of the approved pool; false when the pool is short (the call then holds its own).
pub(crate) fn take(pool: &Mutex<Micros>, need: Micros) -> bool {
    match pool.lock() {
        Ok(mut p) if *p >= need => {
            *p -= need;
            true
        }
        _ => false,
    }
}

async fn catalog_rows(s: &Shared) -> Result<Vec<ModelRow>, String> {
    let catalog = s.catalog().await?;
    Ok(catalog
        .0
        .values()
        .filter(|m| m.context_length >= 16_000)
        .map(|m| ModelRow {
            id: m.id.clone(),
            label: rules::label(&m.id),
            prompt_m: openrouter::per_million(m.prompt),
            output_m: openrouter::per_million(m.output_rate()),
            context: m.context_length,
        })
        .collect())
}

pub(crate) fn plan_for(
    catalog: &Catalog,
    model: &str,
    chars: usize,
    cap: u64,
) -> Result<CallPlan, String> {
    catalog
        .priced(model)
        .and_then(|info| money::plan_call_capped(info, chars, cap, money::MEMBER_EFFORT))
}

/// The most a prior turn can add to a later prompt: a full allowance of output tokens.
const TURN_CHARS: usize = rules::TURN_TOKENS as usize * 3;

/// Shared bounded quote requests. Keep the original byte/count arithmetic: earlier
/// turns contribute only their output allowance, not transcript formatting overhead.
/// These placeholders price a run; actual calls always use the real transcript.
pub(crate) fn quote_requests(setup: &Setup) -> Vec<(Role, String, String, String)> {
    let positions = rules::positions(&setup.prompt);
    let mut result = Vec::new();
    for t in 0..setup.rounds * 2 {
        let side = rules::speaker(t);
        let mut user = rules::debater_user(&setup.prompt, t, setup.rounds, &[]);
        user.push_str(&"x".repeat(t * TURN_CHARS));
        result.push((
            if side == Side::A { Role::A } else { Role::B },
            if side == Side::A {
                setup.a.clone()
            } else {
                setup.b.clone()
            },
            rules::debater_system(side, &positions, &setup.prompt),
            user,
        ));
    }
    let mut user = rules::judge_user(&setup.prompt, &positions, setup.rounds, &[]);
    user.push_str(&"x".repeat(setup.rounds * 2 * TURN_CHARS));
    result.push((
        Role::Judge,
        setup.judge.clone(),
        rules::judge_system(),
        user,
    ));
    result
}

pub(crate) fn turn_label(t: usize, rounds: usize) -> String {
    format!(
        "Round {} of {} · Debater {}",
        rules::round_of(t),
        rounds,
        rules::speaker(t).letter()
    )
}
pub(crate) fn judge_label() -> &'static str {
    "The judge's ruling"
}
pub(crate) fn summary_label() -> &'static str {
    "The Squad Leader's summary"
}
pub(crate) fn request_label(role: Role, t: usize, rounds: usize) -> String {
    match role {
        Role::A | Role::B => turn_label(t, rounds),
        Role::Judge => judge_label().into(),
        Role::Summary => summary_label().into(),
    }
}
pub(crate) fn quote_title(setup: &Setup) -> String {
    let names = rules::names(&setup.a, &setup.b);
    format!(
        "Model Debate: {} round{}, {} vs {}",
        setup.rounds,
        if setup.rounds == 1 { "" } else { "s" },
        names[0],
        names[1]
    )
}
pub(crate) fn quote_label(role: Role, turns: usize) -> String {
    match role {
        Role::A | Role::B => format!(
            "Debater {} · {} {}",
            if role == Role::A { "A" } else { "B" },
            turns,
            if turns == 1 { "turn" } else { "turns" }
        ),
        Role::Judge => "Judge".into(),
        Role::Summary => "Squad Leader".into(),
    }
}
async fn quote_debate(s: &Shared, setup: &Setup) -> Result<(Quote, Micros), String> {
    let catalog = s.catalog().await?;
    let mut sides = [(0usize, 0u64); 2];
    let mut judge_micros = 0;
    for (role, model, system, user) in quote_requests(setup) {
        let cap = if role == Role::Judge {
            rules::JUDGE_TOKENS
        } else {
            rules::TURN_TOKENS
        };
        let plan = plan_for(
            &catalog,
            &model,
            system.chars().count() + user.chars().count(),
            cap,
        )?;
        match role {
            Role::A | Role::B => {
                let slot = &mut sides[usize::from(role == Role::B)];
                slot.0 += 1;
                slot.1 += plan.max_micros;
            }
            _ => judge_micros = plan.max_micros,
        }
    }
    let mut quote = Quote {
        title: quote_title(setup),
        lines: vec![
            QuoteLine {
                label: quote_label(Role::A, sides[0].0),
                model: setup.a.clone(),
                micros: sides[0].1,
            },
            QuoteLine {
                label: quote_label(Role::B, sides[1].0),
                model: setup.b.clone(),
                micros: sides[1].1,
            },
            QuoteLine {
                label: "Judge".into(),
                model: setup.judge.clone(),
                micros: judge_micros,
            },
        ],
        contingent: vec![],
        extra: None,
    };
    let total = quote.base_total();
    quote.extra = (total > 0).then(|| QuoteLine {
        label: "If a call fails: up to 3 tries each".into(),
        model: String::new(),
        micros: total * 2,
    });
    Ok((quote, total))
}

pub(crate) fn summary_prompt(job: &SummaryJob) -> (String, String) {
    (
        rules::summary_system(),
        rules::summary_user(
            &job.prompt,
            &rules::positions(&job.prompt),
            job.rounds,
            &job.transcript,
            &job.ruling,
        ),
    )
}
async fn quote_summary(
    s: &Shared,
    job: &SummaryJob,
) -> Result<(Quote, CallPlan, String, String), String> {
    let catalog = s.catalog().await?;
    let (system, user) = summary_prompt(job);
    let info = catalog.priced(&s.cfg.leader)?;
    let plan = money::plan_call_capped(
        info,
        system.chars().count() + user.chars().count(),
        rules::SUMMARY_TOKENS,
        money::LEADER_EFFORT,
    )?;
    let quote = Quote {
        title: "Summarize the debate".into(),
        lines: vec![QuoteLine {
            label: "Squad Leader".into(),
            model: s.cfg.leader.clone(),
            micros: plan.max_micros,
        }],
        contingent: vec![],
        extra: (plan.max_micros > 0).then(|| QuoteLine {
            label: "If the Squad Leader fails: up to 3 tries, same model".into(),
            model: String::new(),
            micros: plan.max_micros * 2,
        }),
    };
    Ok((quote, plan, system, user))
}

pub(crate) fn output_warning(truncated: bool) -> Option<String> {
    truncated.then(|| "The model hit its output limit, so this turn may be cut off.".to_owned())
}

/// One call through the retry chain, reporting as a [`TurnEv`] stream.
struct Call<'a> {
    s: &'a Shared,
    steps: Vec<Step>,
    system: String,
    user: String,
    label: String,
    prepaid: bool,
    /// Announce every step's first attempt as a fallback (the steps are all fallbacks).
    all_fallbacks: bool,
    /// Set when the run is stopped.
    stop: watch::Receiver<bool>,
}
type Won = (String, String, Cost, Option<String>);
impl Call<'_> {
    /// The text, the model that wrote it, the cost and any warning; or why it failed.
    async fn run(self, emit_turn: impl Fn(TurnEv)) -> Result<Won, (String, Cost)> {
        let chain = self
            .s
            .run_chain_skippable(
                &self.steps,
                Some(self.system.clone()),
                self.user.clone(),
                self.prepaid,
                &self.label,
                |delta| {
                    send_delta(
                        &delta,
                        |t| emit_turn(TurnEv::Text(t)),
                        |t| emit_turn(TurnEv::Think(t)),
                    );
                },
                |info: AttemptInfo| {
                    if info.attempt == 1 && (info.step > 0 || self.all_fallbacks) {
                        emit_turn(TurnEv::Fallback(short_model(&info.model).to_owned()));
                    }
                    emit_turn(TurnEv::Prompt {
                        label: info.label,
                        model: info.model,
                        system: Some(self.system.clone()),
                        user: self.user.clone(),
                    });
                },
                |note| emit_turn(TurnEv::Retrying(note)),
                Some(self.stop.clone()),
            )
            .await;
        match chain.result {
            Ok((completion, step)) => {
                let warning = output_warning(completion.truncated());
                Ok((
                    completion.text.trim().to_owned(),
                    self.steps[step].model.clone(),
                    chain.cost,
                    warning,
                ))
            }
            Err(reason) => Err((reason, chain.cost)),
        }
    }
}

/// Wait for the user's answer to a failure. Answers given earlier (a stale "finish and judge")
/// are dropped first; `None` means the run was stopped or the screen went away.
enum RecoveryDecision {
    Retry,
    Fallback,
    End,
}
async fn ask(
    decide: &mut UnboundedReceiver<Decision>,
    stop: &mut watch::Receiver<bool>,
) -> Option<RecoveryDecision> {
    while decide.try_recv().is_ok() {}
    loop {
        let d = tokio::select! { d = decide.recv() => d?, () = skipped(stop) => return None };
        match d {
            Decision::Retry => return Some(RecoveryDecision::Retry),
            Decision::Fallback => return Some(RecoveryDecision::Fallback),
            Decision::EndAndJudge => return Some(RecoveryDecision::End),
            _ => {}
        }
    }
}

async fn run_debate(
    s: Arc<Shared>,
    id: u64,
    setup: Setup,
    pool: Arc<Mutex<Micros>>,
    mut decide: UnboundedReceiver<Decision>,
    mut stop: watch::Receiver<bool>,
) {
    let emit = |s: &Shared, ev: DebateEv| emit_id(s, id, ev);
    emit(&s, DebateEv::Started);
    let catalog = match s.catalog().await {
        Ok(c) => c,
        Err(e) => {
            emit(&s, DebateEv::Failed(e));
            release_pool(&s, &pool);
            return;
        }
    };
    let positions = rules::positions(&setup.prompt);
    let mut models = [setup.a.clone(), setup.b.clone()];
    let mut transcript: Vec<Turn> = Vec::new();
    'turns: for t in 0..setup.rounds * 2 {
        if *stop.borrow() {
            release_pool(&s, &pool);
            return;
        }
        // "Finish and judge" can be pressed while a turn is in flight; it waits here.
        while let Ok(decision) = decide.try_recv() {
            if decision == Decision::EndAndJudge {
                break 'turns;
            }
        }
        let side = rules::speaker(t);
        let turn = |ev: TurnEv| emit(&s, DebateEv::Turn(t, ev));
        let system = rules::debater_system(side, &positions, &setup.prompt);
        let user = rules::debater_user(&setup.prompt, t, setup.rounds, &transcript);
        let chars = system.chars().count() + user.chars().count();
        let label = turn_label(t, setup.rounds);
        let (mut first, mut fallback) = (true, false);
        loop {
            turn(TurnEv::Running);
            let steps: Result<Vec<Step>, String> = if fallback {
                Ok(s.fallback_steps(chars).await)
            } else {
                plan_for(&catalog, &models[side.index()], chars, rules::TURN_TOKENS).map(|plan| {
                    vec![Step {
                        model: models[side.index()].clone(),
                        plan,
                    }]
                })
            };
            let result = match steps {
                Ok(steps) if !steps.is_empty() => {
                    let prepaid = first && !fallback && take(&pool, steps[0].plan.max_micros);
                    Call {
                        s: &s,
                        steps,
                        system: system.clone(),
                        user: user.clone(),
                        label: label.clone(),
                        prepaid,
                        all_fallbacks: fallback,
                        stop: stop.clone(),
                    }
                    .run(&turn)
                    .await
                }
                Ok(_) => Err((
                    "None of the fallback models is listed and priced, so none was called."
                        .to_owned(),
                    Cost::default(),
                )),
                Err(reason) => Err((reason, Cost::default())),
            };
            first = false;
            if *stop.borrow() {
                release_pool(&s, &pool);
                return;
            }
            match result {
                Ok((text, model, cost, warning)) => {
                    models[side.index()] = model.clone();
                    transcript.push(Turn {
                        backend: None,
                        round: rules::round_of(t),
                        side,
                        text: text.clone(),
                    });
                    turn(TurnEv::Done {
                        text,
                        model,
                        cost,
                        warning,
                    });
                    break;
                }
                Err((reason, cost)) => {
                    turn(TurnEv::Failed {
                        reason,
                        cost,
                        can_fallback: !s.cfg.fallback_models.is_empty(),
                        seat: None,
                    });
                    match ask(&mut decide, &mut stop).await {
                        Some(RecoveryDecision::Retry) => {}
                        Some(RecoveryDecision::Fallback) => fallback = true,
                        Some(RecoveryDecision::End) | None => break 'turns,
                    }
                }
            }
        }
    }
    if *stop.borrow() {
        release_pool(&s, &pool);
        return;
    }
    // An answer given while the last turn was running belongs to that turn, not to the judge.
    while decide.try_recv().is_ok() {}
    if transcript.is_empty() {
        release_pool(&s, &pool);
        emit(&s, DebateEv::Finished);
        return;
    }
    // Only the rounds that were argued: an early end must not leave the judge scoring empty ones.
    let played = transcript.last().map_or(setup.rounds, |t| t.round);
    let judge = |ev: TurnEv| emit(&s, DebateEv::Judge(ev));
    let system = rules::judge_system();
    let user = rules::judge_user(&setup.prompt, &positions, played, &transcript);
    let chars = system.chars().count() + user.chars().count();
    let mut first = true;
    loop {
        judge(TurnEv::Running);
        let result = match plan_for(&catalog, &setup.judge, chars, rules::JUDGE_TOKENS) {
            Ok(plan) => {
                let prepaid = first && take(&pool, plan.max_micros);
                Call {
                    s: &s,
                    steps: vec![Step {
                        model: setup.judge.clone(),
                        plan,
                    }],
                    system: system.clone(),
                    user: user.clone(),
                    label: judge_label().into(),
                    prepaid,
                    all_fallbacks: false,
                    stop: stop.clone(),
                }
                .run(&judge)
                .await
            }
            Err(reason) => Err((reason, Cost::default())),
        };
        first = false;
        if *stop.borrow() {
            release_pool(&s, &pool);
            return;
        }
        match result {
            Ok((text, model, cost, warning)) => {
                judge(TurnEv::Done {
                    text,
                    model,
                    cost,
                    warning,
                });
                break;
            }
            Err((reason, cost)) => {
                judge(TurnEv::Failed {
                    reason,
                    cost,
                    can_fallback: false,
                    seat: None,
                });
                match ask(&mut decide, &mut stop).await {
                    Some(RecoveryDecision::Retry) => {}
                    _ => break,
                }
            }
        }
    }
    release_pool(&s, &pool);
    if !*stop.borrow() {
        emit(&s, DebateEv::Finished);
    }
}

async fn run_summary(
    s: Arc<Shared>,
    id: u64,
    plan: CallPlan,
    system: String,
    user: String,
    pool: Arc<Mutex<Micros>>,
    stop: watch::Receiver<bool>,
) {
    let summary = |ev: TurnEv| emit_id(&s, id, DebateEv::Summary(ev));
    summary(TurnEv::Running);
    let prepaid = take(&pool, plan.max_micros);
    let result = Call {
        s: &s,
        steps: vec![Step {
            model: s.cfg.leader.clone(),
            plan,
        }],
        system,
        user,
        label: summary_label().into(),
        prepaid,
        all_fallbacks: false,
        stop: stop.clone(),
    }
    .run(&summary)
    .await;
    match result {
        Ok((text, model, cost, warning)) => summary(TurnEv::Done {
            text,
            model,
            cost,
            warning,
        }),
        Err((reason, cost)) => summary(TurnEv::Failed {
            reason,
            cost,
            can_fallback: false,
            seat: None,
        }),
    }
    release_pool(&s, &pool);
}
