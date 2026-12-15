//! Plan-seat debates use a private decision channel, including preflight and paid recovery.
//! Gemini and Antigravity admission covers PRD writers only; debate is a separate role.
use super::{
    rules::{self, Side, Turn},
    runner::*,
};
use crate::{
    cli_seats::{
        self, FailurePolicy,
        plan::{CliLine, Savings, SeatQuote},
    },
    engine::{Ev, QuoteErr, Shared, Step, send_delta, skipped},
    money::{self, CallPlan, Quote, QuoteLine},
    openrouter::Catalog,
};
use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex},
};
use tokio::sync::{
    mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    watch,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    A,
    B,
    Judge,
    Summary,
}
impl Role {
    fn seat(self) -> &'static str {
        match self {
            Self::A => "debate_a",
            Self::B => "debate_b",
            Self::Judge => "debate_judge",
            Self::Summary => "leader",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::A => "Debater A",
            Self::B => "Debater B",
            Self::Judge => "Judge",
            Self::Summary => "Squad Leader",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::A => "Debater A seat problem",
            Self::B => "Debater B seat problem",
            Self::Judge => "Judge seat problem",
            Self::Summary => "The summary failed",
        }
    }
    pub fn choices(self) -> [&'static str; 3] {
        if self == Self::Summary {
            [
                "Write the summary on OpenRouter (price shown next) (recommended)",
                "Check again",
                "Back",
            ]
        } else {
            [
                "Use the OpenRouter model picked for this debate (price shown next) (recommended)",
                "Check again",
                "Stop the debate",
            ]
        }
    }
}
pub(crate) fn enabled(s: &Shared, summary: bool) -> bool {
    if summary {
        s.seat_kind("leader").is_some()
    } else {
        ["debate_a", "debate_b", "debate_judge"]
            .iter()
            .any(|k| s.seat_kind(k).is_some())
    }
}
fn emit(s: &Shared, id: u64, ev: DebateEv) {
    let _ = s.tx.send(Ev::Debate(DebateEv::For(id, Box::new(ev))));
}
#[derive(Clone)]
enum Job {
    Debate(Setup),
    Summary(SummaryJob),
}
impl Job {
    fn summary(&self) -> bool {
        matches!(self, Self::Summary(_))
    }
}
pub(super) fn spawn(s: Arc<Shared>) -> UnboundedSender<DebateCmd> {
    let (tx, mut rx) = unbounded_channel();
    tokio::spawn(async move {
        let mut active: Option<(UnboundedSender<DebateCmd>, watch::Sender<bool>)> = None;
        while let Some(cmd) = rx.recv().await {
            let next = match &cmd {
                DebateCmd::Prepare(v, id) => Some((Job::Debate(v.clone()), *id, false)),
                DebateCmd::PrepareSummary(v, id) => Some((Job::Summary(v.clone()), *id, false)),
                DebateCmd::EstimateSummary(v, id) => {
                    let text = "x".repeat(rules::TURN_TOKENS as usize * 3);
                    Some((
                        Job::Summary(SummaryJob {
                            prompt: v.prompt.clone(),
                            rounds: v.rounds,
                            transcript: (0..v.rounds * 2)
                                .map(|t| Turn {
                                    round: rules::round_of(t),
                                    side: rules::speaker(t),
                                    text: text.clone(),
                                })
                                .collect(),
                            ruling: "x".repeat(rules::JUDGE_TOKENS as usize * 3),
                        }),
                        *id,
                        true,
                    ))
                }
                _ => None,
            };
            if let Some((job, id, estimate)) = next {
                let (input, input_rx) = unbounded_channel();
                let (stop, stop_rx) = watch::channel(false);
                if !estimate {
                    if let Some((_, old)) = active.take() {
                        let _ = old.send(true);
                    }
                    active = Some((input, stop));
                }
                let s = s.clone();
                tokio::spawn(async move {
                    session(s, id, job, input_rx, stop_rx, estimate).await;
                });
            } else if let Some((input, stop)) = &active {
                if matches!(cmd, DebateCmd::Stop | DebateCmd::Decline) {
                    let _ = stop.send(true);
                } else {
                    let _ = input.send(cmd);
                }
            }
        }
        if let Some((_, stop)) = active {
            let _ = stop.send(true);
        }
    });
    tx
}
async fn input(
    rx: &mut UnboundedReceiver<DebateCmd>,
    stop: &mut watch::Receiver<bool>,
) -> Option<DebateCmd> {
    tokio::select! { cmd = rx.recv() => cmd, () = skipped(stop) => None }
}
fn paid(
    catalog: &Catalog,
    model: &str,
    system: &str,
    user: &str,
    role: Role,
) -> Result<CallPlan, QuoteErr> {
    let cap = match role {
        Role::Summary => rules::SUMMARY_TOKENS,
        Role::Judge => rules::JUDGE_TOKENS,
        _ => rules::TURN_TOKENS,
    };
    let chars = system.chars().count() + user.chars().count();
    if role != Role::Summary {
        return plan_for(catalog, model, chars, cap).map_err(QuoteErr::Msg);
    }
    Ok(money::plan_call_capped(
        catalog.priced(model)?,
        chars,
        cap,
        money::LEADER_EFFORT,
    )?)
}
async fn plan(
    s: &Shared,
    catalog: &Catalog,
    model: &str,
    role: Role,
    system: &str,
    user: &str,
    off: &BTreeSet<&'static str>,
) -> Result<(CallPlan, Option<CliLine>), QuoteErr> {
    if !off.contains(role.seat())
        && let Some(kind) = s.seat_kind(role.seat())
    {
        if matches!(
            kind,
            cli_seats::CliKind::Gemini | cli_seats::CliKind::Antigravity
        ) {
            const DETAIL: &str = "This CLI is admitted for PRD writers only; debate roles require separate admission. Choose priced OpenRouter (recommended), check again after changing seats, or stop.";
            return Err(QuoteErr::Seat(vec![s.seat_problem(
                role.seat(),
                model,
                kind,
                cli_seats::health::CliOutcome::NotAdmitted,
                DETAIL,
            )]));
        }
        let (mut p, line) = s
            .plan_seat_capped(
                role.seat(),
                model,
                catalog.0.get(model),
                system,
                user,
                None,
                match role {
                    Role::Summary => rules::SUMMARY_TOKENS,
                    Role::Judge => rules::JUDGE_TOKENS,
                    _ => rules::TURN_TOKENS,
                },
            )
            .await?;
        // A debate never inherits a repository pack from a preceding code run.
        p.prefix = None;
        return Ok((p, line));
    }
    Ok((paid(catalog, model, system, user, role)?, None))
}
fn summary_prompt(job: &SummaryJob) -> (String, String) {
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
fn requests(job: &Job, leader: &str) -> Vec<(Role, String, String, String)> {
    match job {
        Job::Summary(job) => {
            let (system, user) = summary_prompt(job);
            vec![(Role::Summary, leader.into(), system, user)]
        }
        Job::Debate(setup) => quote_requests(setup),
    }
}
async fn quote(
    s: &Shared,
    catalog: &Catalog,
    job: &Job,
    off: &BTreeSet<&'static str>,
) -> Result<(Quote, Option<SeatQuote>), (Role, QuoteErr)> {
    let mut quote = Quote {
        title: if job.summary() {
            "Summarize the debate"
        } else {
            "Model Debate"
        }
        .into(),
        lines: vec![],
        contingent: vec![],
        extra: None,
    };
    let mut cli = Vec::new();
    let mut baseline = Some(0u64);
    let mut cli_baseline = Some(0u64);
    let mut retries = 0;
    let mut bounds = 0;
    let mut role_bounds = std::collections::BTreeMap::new();
    let mut actual_typical = 0;
    for (role, model, system, user) in requests(job, &s.cfg.leader) {
        let (p, line) = plan(s, catalog, &model, role, &system, &user, off)
            .await
            .map_err(|e| (role, e))?;
        // Baseline uses the same bounded prompt and chosen OpenRouter role model.
        let counter = catalog.priced(&model).ok().and_then(|info| {
            let worst = paid(catalog, &model, &system, &user, role).ok()?.max_micros;
            let output = match role {
                Role::Summary => rules::SUMMARY_TOKENS,
                Role::Judge => rules::JUDGE_TOKENS,
                _ => rules::TURN_TOKENS,
            };
            Some(
                money::usd_up(money::typical_call_usd(
                    info,
                    money::input_tokens(system.chars().count() + user.chars().count()),
                    0,
                    false,
                    output,
                ))
                .min(worst),
            )
        });
        baseline = baseline.zip(counter).map(|(a, b)| a + b);
        let display_model = line.as_ref().map(|l| {
            format!(
                "{} · {}",
                rules::label(&format!("cli:{}", l.kind.bin_name())),
                l.model
            )
        });
        if let Some(mut line) = line {
            line.who = role.label().into();
            cli_baseline = cli_baseline.zip(counter).map(|(a, b)| a + b);
            if !cli.iter().any(|l: &CliLine| l.who == line.who) {
                cli.push(line);
            }
            if p.cli.as_ref().is_some_and(|c| {
                matches!(
                    c.on_failure,
                    FailurePolicy::OpenRouter | FailurePolicy::Fallbacks
                )
            }) {
                let bound = paid(catalog, &model, &system, &user, role)
                    .map_err(|e| (role, e))?
                    .max_micros
                    * 3;
                let previous = role_bounds.entry(role.seat()).or_insert(0u64);
                bounds += bound.saturating_sub(*previous);
                *previous = (*previous).max(bound);
            }
        } else {
            actual_typical += counter.unwrap_or(p.max_micros);
            retries += p.max_micros * 2;
        }
        if let Some(line) = quote.lines.iter_mut().find(|l| l.label == role.label()) {
            line.micros += p.max_micros;
        } else {
            quote.lines.push(QuoteLine {
                label: role.label().into(),
                model: display_model.unwrap_or(model),
                micros: p.max_micros,
            });
        }
    }
    if retries + bounds > 0 {
        let label = if bounds > 0 {
            "OpenRouter retries: up to 3 tries each; automatic plan fallback: up to 3 tries per role"
        } else {
            "OpenRouter retries: up to 3 tries each; plan failures require a new choice"
        };
        quote.extra = Some(QuoteLine {
            label: label.into(),
            model: String::new(),
            micros: retries + bounds,
        });
    }
    let or = actual_typical;
    let seats = (!cli.is_empty()).then(|| SeatQuote {
        cli,
        savings: Savings {
            openrouter_typical: or,
            baseline_typical: baseline,
            cli_typical: cli_baseline,
            pct: baseline
                .filter(|n| *n > 0)
                .map(|n| ((n.saturating_sub(or)) * 100 / n) as u8),
        },
    });
    Ok((quote, seats))
}
async fn session(
    s: Arc<Shared>,
    id: u64,
    job: Job,
    mut rx: UnboundedReceiver<DebateCmd>,
    mut stop: watch::Receiver<bool>,
    estimate: bool,
) {
    let catalog = match s.catalog().await {
        Ok(c) => c,
        Err(e) => {
            emit(&s, id, DebateEv::Failed(e));
            return;
        }
    };
    let mut off = BTreeSet::new();
    let (total, approved_paid) = loop {
        emit(&s, id, DebateEv::Pricing);
        let result = tokio::select! {
            result = quote(&s, &catalog, &job, &off) => result,
            () = skipped(&mut stop) => return,
        };
        match result {
            Ok((quote, seats)) => {
                let total = quote.base_total();
                let approved_paid: BTreeSet<String> = quote
                    .lines
                    .iter()
                    .filter(|l| l.micros > 0)
                    .map(|l| l.label.clone())
                    .collect();
                if let Some(seats) = seats {
                    emit(&s, id, DebateEv::Seats(seats));
                }
                emit(
                    &s,
                    id,
                    DebateEv::Quote {
                        quote,
                        summary: job.summary(),
                    },
                );
                if estimate {
                    return;
                }
                match input(&mut rx, &mut stop).await {
                    Some(DebateCmd::Approve) => break (total, approved_paid),
                    Some(DebateCmd::Decide(Decision::Recheck)) => s.clear_debate_health(),
                    _ => return,
                }
            }
            Err((role, QuoteErr::Seat(problems))) => {
                emit(&s, id, DebateEv::SeatIssue { role, problems });
                match input(&mut rx, &mut stop).await {
                    Some(DebateCmd::Decide(Decision::Fallback)) => {
                        off.insert(role.seat());
                    }
                    Some(DebateCmd::Decide(Decision::Recheck)) => s.clear_debate_health(),
                    _ => return,
                }
            }
            Err((_, e)) => {
                emit(&s, id, DebateEv::Failed(error(e)));
                return;
            }
        }
    };
    let held = s
        .ledger
        .lock()
        .map_err(|_| money::Refusal::Storage)
        .and_then(|mut ledger| ledger.reserve(total, s.cap()));
    if let Err(e) = held {
        emit(&s, id, DebateEv::Failed(e.to_string()));
        return;
    }
    let pool = Mutex::new(total);
    let preapproved = off.clone();
    let mut failed = false;
    if let Job::Debate(setup) = &job {
        emit(&s, id, DebateEv::Started);
        let positions = rules::positions(&setup.prompt);
        let mut transcript = Vec::new();
        let mut models = [setup.a.clone(), setup.b.clone()];
        'turns: for t in 0..setup.rounds * 2 {
            while let Ok(cmd) = rx.try_recv() {
                if matches!(cmd, DebateCmd::Decide(Decision::EndAndJudge)) {
                    break 'turns;
                }
            }
            let side = rules::speaker(t);
            let role = if side == Side::A { Role::A } else { Role::B };
            let model = &models[side.index()];
            let system = rules::debater_system(side, &positions, &setup.prompt);
            let user = rules::debater_user(&setup.prompt, t, setup.rounds, &transcript);
            let turn = |ev| emit(&s, id, DebateEv::Turn(t, ev));
            if let Some((text, actual_model)) = step(
                &s,
                id,
                &catalog,
                role,
                model,
                &system,
                &user,
                &mut off,
                &preapproved,
                &approved_paid,
                &pool,
                &mut rx,
                &mut stop,
                &mut failed,
                turn,
            )
            .await
            {
                if !actual_model.starts_with("cli:") {
                    models[side.index()] = actual_model;
                }
                transcript.push(Turn {
                    round: rules::round_of(t),
                    side,
                    text,
                });
            } else {
                break;
            }
        }
        // Decisions queued during the last turn cannot answer judge recovery.
        while rx.try_recv().is_ok() {}
        if !failed && !*stop.borrow() && !transcript.is_empty() {
            let played = transcript.last().unwrap().round;
            let user = rules::judge_user(&setup.prompt, &positions, played, &transcript);
            step(
                &s,
                id,
                &catalog,
                Role::Judge,
                &setup.judge,
                &rules::judge_system(),
                &user,
                &mut off,
                &preapproved,
                &approved_paid,
                &pool,
                &mut rx,
                &mut stop,
                &mut failed,
                |ev| emit(&s, id, DebateEv::Judge(ev)),
            )
            .await;
        }
        if !failed && !*stop.borrow() {
            emit(&s, id, DebateEv::Finished);
        }
    } else if let Job::Summary(job) = &job {
        let (system, user) = summary_prompt(job);
        step(
            &s,
            id,
            &catalog,
            Role::Summary,
            &s.cfg.leader,
            &system,
            &user,
            &mut off,
            &preapproved,
            &approved_paid,
            &pool,
            &mut rx,
            &mut stop,
            &mut failed,
            |ev| emit(&s, id, DebateEv::Summary(ev)),
        )
        .await;
    }
    let left = std::mem::take(&mut *pool.lock().unwrap());
    s.release(left);
}
fn error(e: QuoteErr) -> String {
    match e {
        QuoteErr::Msg(s) => s,
        QuoteErr::Fit(_) => {
            "The OpenRouter model cannot hold this debate. Choose another model or Back.".into()
        }
        QuoteErr::Seat(p) => p
            .into_iter()
            .map(|p| p.detail)
            .collect::<Vec<_>>()
            .join("; "),
    }
}
#[allow(clippy::too_many_arguments)]
async fn step(
    s: &Shared,
    id: u64,
    catalog: &Catalog,
    role: Role,
    model: &str,
    system: &str,
    user: &str,
    off: &mut BTreeSet<&'static str>,
    preapproved: &BTreeSet<&'static str>,
    approved_paid: &BTreeSet<String>,
    pool: &Mutex<u64>,
    rx: &mut UnboundedReceiver<DebateCmd>,
    stop: &mut watch::Receiver<bool>,
    failed: &mut bool,
    turn: impl Fn(TurnEv),
) -> Option<(String, String)> {
    // Explicit overrides remain priced decisions on every later call, even when
    // the pool still holds money for a different role.
    let mut consent = off.contains(role.seat()) && !preapproved.contains(role.seat());
    let mut fallback = false;
    loop {
        if *stop.borrow() {
            return None;
        }
        let planned = tokio::select! {
            result = plan(s, catalog, model, role, system, user, off) => result,
            () = skipped(stop) => return None,
        };
        let (p, _) = match planned {
            Ok(p) => p,
            Err(QuoteErr::Seat(problems)) => {
                emit(s, id, DebateEv::SeatIssue { role, problems });
                match input(rx, stop).await {
                    Some(DebateCmd::Decide(Decision::Fallback)) => {
                        off.insert(role.seat());
                        consent = true;
                        continue;
                    }
                    Some(DebateCmd::Decide(Decision::Recheck)) => {
                        s.clear_debate_health();
                        continue;
                    }
                    _ => return None,
                }
            }
            Err(e) => {
                *failed = true;
                emit(s, id, DebateEv::Failed(error(e)));
                return None;
            }
        };
        if consent || (p.cli.is_none() && p.max_micros > 0 && !approved_paid.contains(role.label()))
        {
            let quote = Quote {
                title: format!("{} on OpenRouter", role.title()),
                lines: vec![QuoteLine {
                    label: role.label().into(),
                    model: model.into(),
                    micros: p.max_micros,
                }],
                contingent: vec![],
                extra: Some(QuoteLine {
                    label: "Up to 3 tries, same picked model".into(),
                    model: String::new(),
                    micros: p.max_micros * 2,
                }),
            };
            emit(s, id, DebateEv::SeatConsent { role, quote });
            if !matches!(
                input(rx, stop).await,
                Some(DebateCmd::Decide(Decision::Consent))
            ) {
                return None;
            }
            consent = false;
        }
        let mut steps = if fallback {
            s.fallback_steps(system.chars().count() + user.chars().count())
                .await
        } else {
            vec![Step {
                model: p.model.clone(),
                plan: p.clone(),
            }]
        };
        if p.cli.as_ref().is_some_and(|c| {
            matches!(
                c.on_failure,
                FailurePolicy::OpenRouter | FailurePolicy::Fallbacks
            )
        }) {
            let paid = match paid(catalog, model, system, user, role) {
                Ok(p) => p,
                Err(e) => {
                    *failed = true;
                    emit(s, id, DebateEv::Failed(error(e)));
                    return None;
                }
            };
            steps.push(Step {
                model: model.into(),
                plan: paid,
            });
        }
        if steps.is_empty() {
            *failed = true;
            const NO_FALLBACK: &str =
                "None of the fallback models is listed and priced. Choose another model or Back.";
            emit(s, id, DebateEv::Failed(NO_FALLBACK.into()));
            return None;
        }
        let prepaid = !fallback && {
            let mut pool = pool.lock().unwrap();
            if *pool >= p.max_micros {
                *pool -= p.max_micros;
                true
            } else {
                false
            }
        };
        turn(TurnEv::Running);
        let chain = s
            .run_chain_skippable(
                &steps,
                Some(system.into()),
                user.into(),
                prepaid,
                role.seat(),
                |d| send_delta(&d, |t| turn(TurnEv::Text(t)), |t| turn(TurnEv::Think(t))),
                |a| {
                    if a.step > 0 || fallback {
                        turn(TurnEv::Fallback(a.model.clone()));
                    }
                    turn(TurnEv::Prompt {
                        label: a.label,
                        model: a.model,
                        system: Some(system.into()),
                        user: a.cli_user.unwrap_or_else(|| user.into()),
                    });
                },
                |n| turn(TurnEv::Retrying(n)),
                Some(stop.clone()),
            )
            .await;
        if *stop.borrow() {
            return None;
        }
        match chain.result {
            Ok((completion, index)) => {
                let text = completion.text.trim().to_owned();
                turn(TurnEv::Done {
                    text: text.clone(),
                    model: steps[index].model.clone(),
                    cost: chain.cost,
                    warning: completion
                        .truncated()
                        .then(|| "The answer hit its output limit.".into()),
                });
                if p.cli.is_some() && index > 0 {
                    // The quoted automatic paid allowance is once per role. Later paid
                    // turns require their own consent instead of silently reusing it.
                    off.insert(role.seat());
                }
                return Some((text, steps[index].model.clone()));
            }
            Err(reason) => {
                // Replies queued before this failure belong to the running call.
                while rx.try_recv().is_ok() {}
                let problem = p.cli.as_ref().filter(|_| !fallback).map(|c| {
                    let mut p = s.seat_problem(
                        role.seat(),
                        model,
                        c.kind,
                        chain
                            .cli
                            .unwrap_or(cli_seats::health::CliOutcome::Failed(-1)),
                        &reason,
                    );
                    p.during_run = true;
                    p
                });
                turn(TurnEv::Failed {
                    reason,
                    cost: chain.cost,
                    can_fallback: problem.is_some()
                        || (matches!(role, Role::A | Role::B) && !s.cfg.fallback_models.is_empty()),
                    seat: problem.clone().map(Box::new),
                });
                if problem.is_none() && role == Role::Summary {
                    // The original summary runner reports a failure and returns to
                    // the summary choices; it has no debater fallback menu.
                    return None;
                }
                if let Some(problem) = problem {
                    emit(
                        s,
                        id,
                        DebateEv::SeatIssue {
                            role,
                            problems: vec![problem],
                        },
                    );
                }
                match input(rx, stop).await {
                    Some(DebateCmd::Decide(Decision::Fallback)) => {
                        if p.cli.is_some() {
                            off.insert(role.seat());
                            consent = true;
                        } else if matches!(role, Role::A | Role::B)
                            && !s.cfg.fallback_models.is_empty()
                        {
                            fallback = true;
                        }
                    }
                    Some(DebateCmd::Decide(Decision::Retry | Decision::Recheck)) => {
                        s.clear_debate_health()
                    }
                    _ => return None,
                }
            }
        }
    }
}
