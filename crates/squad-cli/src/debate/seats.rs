//! Plan-seat debates use a private decision channel, including preflight and paid recovery.
//! Gemini covers PRD writers and Antigravity writers and attacks; debate is a separate role.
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
    collections::{BTreeMap, BTreeSet},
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
    fn output_cap(self) -> u64 {
        match self {
            Self::Summary => rules::SUMMARY_TOKENS,
            Self::Judge => rules::JUDGE_TOKENS,
            _ => rules::TURN_TOKENS,
        }
    }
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
    fn consent_title(self) -> &'static str {
        match self {
            Self::A => "Run Debater A on OpenRouter",
            Self::B => "Run Debater B on OpenRouter",
            Self::Judge => "Run the judge on OpenRouter",
            Self::Summary => "Write the summary on OpenRouter",
        }
    }
    pub fn recovery_choices(self, problems: &[crate::engine::SeatProblem]) -> [&'static str; 3] {
        let mut choices = self.choices();
        if problems
            .iter()
            .any(|p| p.detail.starts_with("The OpenRouter attempt failed:"))
        {
            choices[0] = "Retry the picked OpenRouter model (price shown next)";
            choices[1] = "Check again (recommended)";
        }
        // Actions follow position, so the order stays; both front ends
        // preselect the recommended choice.
        if problems.iter().any(|p| p.out_of_credits) {
            choices[0] = if self == Self::Summary {
                "Write the summary on OpenRouter (add credits first; price shown next)"
            } else if choices[0].starts_with("Retry") {
                "Retry the picked OpenRouter model (add credits first; price shown next)"
            } else {
                "Use the OpenRouter model picked for this debate (add credits first; price shown next)"
            };
            choices[1] = "Check again (recommended)";
        }
        choices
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
pub(crate) fn spawn(s: Arc<Shared>) -> UnboundedSender<DebateCmd> {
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
                                    backend: None,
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
async fn answer(
    rx: &mut UnboundedReceiver<DebateCmd>,
    stop: &mut watch::Receiver<bool>,
    accepts: impl Fn(&DebateCmd) -> bool,
) -> Option<DebateCmd> {
    loop {
        let cmd = input(rx, stop).await?;
        if accepts(&cmd) {
            return Some(cmd);
        }
    }
}
fn recovery_answer(cmd: &DebateCmd) -> bool {
    matches!(
        cmd,
        DebateCmd::Decide(
            Decision::Fallback | Decision::Recheck | Decision::Retry | Decision::EndAndJudge
        )
    )
}
// One automatic batch per role for the whole run. Dispatch consumes it even on failure.
#[derive(Default)]
struct Approval {
    paid: BTreeMap<String, u64>,
    automatic: BTreeMap<&'static str, u64>,
    used: BTreeSet<&'static str>,
}
fn paid(
    catalog: &Catalog,
    model: &str,
    system: &str,
    user: &str,
    role: Role,
) -> Result<CallPlan, QuoteErr> {
    let cap = role.output_cap();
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
#[allow(clippy::too_many_arguments)]
async fn plan(
    s: &Shared,
    catalog: &Catalog,
    model: &str,
    role: Role,
    system: &str,
    user: &str,
    off: &BTreeSet<&'static str>,
    independent: bool,
) -> Result<(CallPlan, Option<CliLine>), QuoteErr> {
    if !off.contains(role.seat())
        && let Some(kind) = s.seat_kind(role.seat())
    {
        if matches!(
            kind,
            cli_seats::CliKind::Gemini | cli_seats::CliKind::Antigravity
        ) || s.member_only(kind)
        {
            const DETAIL: &str = "This CLI is admitted for member seats only; debate roles require separate admission. Choose priced OpenRouter (recommended), check again after changing seats, or stop.";
            return Err(QuoteErr::Seat(vec![s.seat_problem(
                role.seat(),
                model,
                kind,
                cli_seats::health::CliOutcome::NotAdmitted,
                DETAIL,
            )]));
        }
        let cancel = if independent {
            tokio_util::sync::CancellationToken::new()
        } else {
            s.debate_prepare_cancel.lock().unwrap().clone()
        };
        let (mut p, line) = s
            .plan_seat_capped_with_cancel(
                role.seat(),
                model,
                catalog.0.get(model),
                system,
                user,
                None,
                role.output_cap(),
                Some(&cancel),
                crate::modes::Mode::Plan,
                false,
            )
            .await?;
        // A debate never inherits a repository pack from a preceding code run.
        p.prefix = None;
        return Ok((p, line));
    }
    Ok((paid(catalog, model, system, user, role)?, None))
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
    estimate: bool,
) -> Result<(Quote, Option<SeatQuote>, Approval), (Role, QuoteErr)> {
    let mut quote = Quote {
        title: match job {
            Job::Summary(_) => "Summarize the debate".into(),
            Job::Debate(setup) => quote_title(setup),
        },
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
    let mut approval = Approval::default();
    for (i, (role, model, system, user)) in requests(job, &s.cfg.leader).into_iter().enumerate() {
        let (p, line) = plan(s, catalog, &model, role, &system, &user, off, estimate)
            .await
            .map_err(|e| (role, e))?;
        if p.cli.is_none() {
            let label = match job {
                Job::Debate(setup) => request_label(role, i, setup.rounds),
                Job::Summary(_) => summary_label().into(),
            };
            approval.paid.insert(label, p.max_micros);
        }
        // Baseline uses the same bounded prompt and chosen OpenRouter role model.
        let counter = catalog.priced(&model).ok().and_then(|info| {
            let worst = paid(catalog, &model, &system, &user, role).ok()?.max_micros;
            let output = role.output_cap();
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
        let label = match job {
            Job::Debate(setup) => quote_label(role, setup.rounds),
            Job::Summary(_) => role.label().into(),
        };
        if let Some(line) = quote.lines.iter_mut().find(|l| l.label == label) {
            line.micros += p.max_micros;
        } else {
            quote.lines.push(QuoteLine {
                label,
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
        cli: cli.clone(),
        savings: Savings {
            openrouter_typical: or,
            baseline_typical: baseline,
            cli_typical: cli_baseline,
            pct: baseline
                .filter(|n| *n > 0)
                .map(|n| ((n.saturating_sub(or)) * 100 / n) as u8),
        },
    });
    if let Job::Debate(setup) = job {
        let name = |who: &str, model: &str| {
            cli.iter()
                .find(|line| line.who == who)
                .map(|line| rules::label(&format!("cli:{}", line.kind.bin_name())))
                .unwrap_or_else(|| rules::label(model))
        };
        quote.title = format!(
            "Model Debate: {} round{}, {} vs {}",
            setup.rounds,
            if setup.rounds == 1 { "" } else { "s" },
            name("Debater A", &setup.a),
            name("Debater B", &setup.b)
        );
    }
    // Only automatic batches actually included in this quote authorize dispatch.
    // A later configuration/policy change cannot create an unpriced allowance.
    approval.automatic = role_bounds
        .into_iter()
        .map(|(role, bound)| (role, bound / 3))
        .collect();
    Ok((quote, seats, approval))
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
    let (total, mut approval) = loop {
        emit(&s, id, DebateEv::Pricing);
        let result = tokio::select! {
            result = quote(&s, &catalog, &job, &off, estimate) => result,
            () = skipped(&mut stop) => return,
        };
        if *stop.borrow() {
            return;
        }
        match result {
            Ok((quote, seats, approval)) => {
                let total = quote.base_total();
                if *stop.borrow() {
                    return;
                }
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
                match answer(&mut rx, &mut stop, |c| matches!(c, DebateCmd::Approve)).await {
                    Some(DebateCmd::Approve) => break (total, approval),
                    _ => return,
                }
            }
            Err((role, QuoteErr::Seat(problems))) => {
                emit(&s, id, DebateEv::SeatIssue { role, problems });
                match answer(&mut rx, &mut stop, recovery_answer).await {
                    Some(DebateCmd::Decide(Decision::Fallback)) => {
                        off.insert(role.seat());
                    }
                    Some(DebateCmd::Decide(Decision::Retry | Decision::Recheck)) => {
                        s.clear_debate_health(role.seat())
                    }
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
                &turn_label(t, setup.rounds),
                model,
                &system,
                &user,
                &mut off,
                &preapproved,
                &mut approval,
                &pool,
                &mut rx,
                &mut stop,
                &mut failed,
                turn,
            )
            .await
            {
                if !actual_model.starts_with("cli:") {
                    models[side.index()] = actual_model.clone();
                }
                transcript.push(Turn {
                    backend: enabled(&s, false).then(|| actual_model.clone()),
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
                judge_label(),
                &setup.judge,
                &rules::judge_system(),
                &user,
                &mut off,
                &preapproved,
                &mut approval,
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
            summary_label(),
            &s.cfg.leader,
            &system,
            &user,
            &mut off,
            &preapproved,
            &mut approval,
            &pool,
            &mut rx,
            &mut stop,
            &mut failed,
            |ev| emit(&s, id, DebateEv::Summary(ev)),
        )
        .await;
    }
    release_pool(&s, &pool);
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
    label: &str,
    model: &str,
    system: &str,
    user: &str,
    off: &mut BTreeSet<&'static str>,
    preapproved: &BTreeSet<&'static str>,
    approval: &mut Approval,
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
    let mut approved_fallback = None;
    let seat_kind = s.seat_kind(role.seat());
    let mut recovery = Vec::new();
    loop {
        if *stop.borrow() {
            return None;
        }
        let planned = tokio::select! {
            result = plan(s, catalog, model, role, system, user, off, false) => result,
            () = skipped(stop) => return None,
        };
        let (p, _) = match planned {
            Ok(p) => p,
            Err(QuoteErr::Seat(problems)) => {
                recovery = problems.clone();
                emit(s, id, DebateEv::SeatIssue { role, problems });
                match answer(rx, stop, recovery_answer).await {
                    Some(DebateCmd::Decide(Decision::Fallback)) => {
                        off.insert(role.seat());
                        consent = true;
                        continue;
                    }
                    Some(DebateCmd::Decide(Decision::Retry | Decision::Recheck)) => {
                        s.clear_debate_health(role.seat());
                        continue;
                    }
                    _ => return None,
                }
            }
            Err(e) => {
                *failed = true;
                let reason = error(e);
                turn(TurnEv::Failed {
                    reason: reason.clone(),
                    cost: Default::default(),
                    can_fallback: false,
                    seat: None,
                });
                emit(s, id, DebateEv::Failed(reason));
                return None;
            }
        };
        // Alternatives are debate calls too: cap them for this role, then price
        // the entire selected retry chain before granting any paid authority.
        let alternatives: Vec<Step> = if seat_kind.is_none() && matches!(role, Role::A | Role::B) {
            s.cfg
                .fallback_models
                .iter()
                .filter_map(|model| {
                    paid(catalog, model, system, user, role)
                        .ok()
                        .map(|plan| Step {
                            model: model.clone(),
                            plan,
                        })
                })
                .collect()
        } else {
            vec![]
        };
        let alternative_bound: u64 = alternatives
            .iter()
            .map(|step| step.plan.max_micros * 3)
            .sum();
        if consent
            || (fallback
                && !alternatives.is_empty()
                && approved_fallback.is_none_or(|bound| alternative_bound > bound))
            || (!fallback
                && p.cli.is_none()
                && p.max_micros > approval.paid.get(label).copied().unwrap_or(0))
        {
            // Later overrides no longer carry the original CLI problem. Rebuild
            // its choices only for consent, not for unrelated paid failures.
            if recovery.is_empty()
                && let Some(kind) = seat_kind
            {
                recovery.push(s.seat_problem(
                    role.seat(), model, kind, cli_seats::health::CliOutcome::Failed(-1),
                    format!("{} runs on OpenRouter after an earlier CLI problem. Check again to retry the CLI.", role.label()),
                ));
            }
            let quote = if fallback {
                Quote {
                    title: "Run the configured debate alternatives".into(),
                    lines: alternatives
                        .iter()
                        .map(|step| QuoteLine {
                            label: format!("{}: up to 3 tries", role.label()),
                            model: step.model.clone(),
                            micros: step.plan.max_micros * 3,
                        })
                        .collect(),
                    contingent: vec![],
                    extra: None,
                }
            } else {
                Quote {
                    title: if seat_kind.is_none() {
                        "Debate price changed".into()
                    } else {
                        role.consent_title().into()
                    },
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
                }
            };
            let can_fallback = !fallback && seat_kind.is_none() && !alternatives.is_empty();
            emit(
                s,
                id,
                DebateEv::SeatConsent {
                    can_fallback,
                    role,
                    quote,
                    // A paid override approved in the opening quote needs a new
                    // price, not another grant of CLI fallback consent.
                    recovery: seat_kind.is_some()
                        && (consent || !preapproved.contains(role.seat())),
                },
            );
            match answer(rx, stop, |c| {
                matches!(c, DebateCmd::Decide(Decision::Consent | Decision::Back))
                    || (can_fallback && matches!(c, DebateCmd::Decide(Decision::Fallback)))
            })
            .await
            {
                Some(DebateCmd::Decide(Decision::Consent)) => {
                    if fallback {
                        approved_fallback = Some(alternative_bound);
                    } else {
                        approval.paid.insert(label.into(), p.max_micros);
                    }
                }
                Some(DebateCmd::Decide(Decision::Fallback)) if can_fallback => {
                    fallback = true;
                    consent = false;
                    continue;
                }
                Some(DebateCmd::Decide(Decision::Back)) => {
                    if seat_kind.is_none() {
                        *failed = true;
                        emit(
                            s,
                            id,
                            DebateEv::Failed(
                                if fallback { "The configured debate alternatives were not approved. Debate stopped." } else { "The changed OpenRouter price was not approved. Debate stopped." }
                                    .into(),
                            ),
                        );
                        return None;
                    }
                    emit(
                        s,
                        id,
                        DebateEv::SeatIssue {
                            role,
                            problems: recovery.clone(),
                        },
                    );
                    match answer(rx, stop, recovery_answer).await {
                        Some(DebateCmd::Decide(Decision::Fallback)) => {
                            consent = true;
                            continue;
                        }
                        Some(DebateCmd::Decide(Decision::Recheck | Decision::Retry)) => {
                            off.remove(role.seat());
                            s.clear_debate_health(role.seat());
                            consent = false;
                            continue;
                        }
                        _ => return None,
                    }
                }
                _ => return None,
            }
            consent = false;
        }
        let has_alternatives = !alternatives.is_empty();
        let mut steps = if fallback {
            alternatives
        } else {
            vec![Step {
                model: p.model.clone(),
                plan: p.clone(),
            }]
        };
        // §4.10's Debate row / case 38 takes precedence over generic D17 member
        // lists: both automatic policies use this debate role's pick. A roster's
        // writer fallback must never silently replace the chosen debater or judge.
        if !approval.used.contains(role.seat())
            && p.cli.as_ref().is_some_and(|c| {
                matches!(
                    c.on_failure,
                    FailurePolicy::OpenRouter | FailurePolicy::Fallbacks
                )
            })
        {
            let paid = match paid(catalog, model, system, user, role) {
                Ok(p) => p,
                Err(e) => {
                    *failed = true;
                    let reason = error(e);
                    turn(TurnEv::Failed {
                        reason: reason.clone(),
                        cost: Default::default(),
                        can_fallback: false,
                        seat: None,
                    });
                    emit(s, id, DebateEv::Failed(reason));
                    return None;
                }
            };
            if approval
                .automatic
                .get(role.seat())
                .is_some_and(|bound| paid.max_micros <= *bound)
            {
                steps.push(Step {
                    model: model.into(),
                    plan: paid,
                });
            }
        }
        if steps.is_empty() {
            const NO_FALLBACK: &str =
                "None of the fallback models is listed and priced. Choose another model or Back.";
            turn(TurnEv::Failed {
                reason: NO_FALLBACK.into(),
                cost: Default::default(),
                can_fallback: false,
                seat: None,
            });
            match answer(rx, stop, recovery_answer).await {
                Some(DebateCmd::Decide(Decision::Retry | Decision::Recheck)) => {
                    fallback = false;
                    continue;
                }
                _ => return None,
            }
        }
        let prepaid = !fallback && take(pool, p.max_micros);
        turn(TurnEv::Running);
        // An explicitly priced paid override also closes the automatic allowance.
        // Rechecking the CLI after that batch fails cannot mint another paid batch.
        let paid_override = p.cli.is_none() && off.contains(role.seat());
        let paid_started = std::sync::atomic::AtomicBool::new(false);
        let chain = s
            .run_chain_skippable(
                &steps,
                Some(system.into()),
                user.into(),
                prepaid,
                label,
                |d| send_delta(&d, |t| turn(TurnEv::Text(t)), |t| turn(TurnEv::Think(t))),
                |a| {
                    if paid_override || (p.cli.is_some() && a.step > 0) {
                        paid_started.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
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
        if paid_started.load(std::sync::atomic::Ordering::Relaxed) {
            approval.used.insert(role.seat());
        }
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
                    warning: output_warning(completion.truncated()),
                });
                return Some((text, steps[index].model.clone()));
            }
            Err(reason) => {
                // Replies queued before this failure belong to the running call.
                while rx.try_recv().is_ok() {}
                let problem = p
                    .cli
                    .as_ref()
                    .filter(|_| !fallback)
                    .map(|c| {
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
                        p.out_of_credits = chain.out_of_credits;
                        p
                    })
                    .or_else(|| {
                        (!fallback)
                            .then(|| recovery.first().cloned())
                            .flatten()
                            .map(|mut problem| {
                                problem.detail = format!("The OpenRouter attempt failed: {reason}");
                                problem.out_of_credits = chain.out_of_credits;
                                problem
                            })
                    });
                turn(TurnEv::Failed {
                    reason,
                    cost: chain.cost,
                    can_fallback: problem.is_some() || has_alternatives,
                    seat: problem.clone().map(Box::new),
                });
                if problem.is_none() && role == Role::Summary {
                    // The original summary runner reports a failure and returns to
                    // the summary choices; it has no debater fallback menu.
                    return None;
                }
                if let Some(problem) = problem {
                    recovery = vec![problem.clone()];
                    emit(
                        s,
                        id,
                        DebateEv::SeatIssue {
                            role,
                            problems: vec![problem],
                        },
                    );
                }
                match answer(rx, stop, recovery_answer).await {
                    Some(DebateCmd::Decide(Decision::Fallback)) => {
                        if p.cli.is_some() || s.seat_kind(role.seat()).is_some() {
                            off.insert(role.seat());
                            consent = true;
                        } else if matches!(role, Role::A | Role::B)
                            && !s.cfg.fallback_models.is_empty()
                        {
                            fallback = true;
                        }
                    }
                    Some(DebateCmd::Decide(Decision::Retry | Decision::Recheck)) => {
                        off.remove(role.seat());
                        consent = false;
                        s.clear_debate_health(role.seat())
                    }
                    _ => return None,
                }
            }
        }
    }
}
