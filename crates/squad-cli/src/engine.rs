//! The step 1 flow: price, ask, write six PRDs at once, repair format if needed, combine.
//!
//! The engine runs as one task. The screen sends [`Cmd`]s and receives [`Ev`]s; neither
//! side shares state. A failed call is tried up to 3 times, then on each fallback model (members only).
use crate::{
    config::{Config, Member},
    files::OutputDir,
    money::{self, CallPlan, Cost, Micros, Quote, QuoteLine, SharedLedger},
    openrouter::{self, CallError, Catalog, Completion, Delta, Sent},
    prompts,
};
use rand::seq::SliceRandom;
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

/// From the screen to the engine.
#[derive(Debug)]
pub enum Cmd {
    /// The idea, exactly as typed.
    Submit(String),
    /// Spend what the last quote showed.
    Approve,
    /// Drop the last quote.
    Decline,
    /// Ask what combining the finished PRDs would cost.
    PrepareCombine,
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
    Pricing(Kind),
    Quote {
        kind: Kind,
        quote: Quote,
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
    Combine(CombineEv),
    /// One member's attack on the Ultimate PRD (same events as writing a PRD).
    Attack(usize, MemberEv),
    Rule(RuleEv),
    /// Model Debate: everything the engine tells its screen.
    Debate(crate::debate::runner::DebateEv),
}

/// Attempts on each model before moving on.
const ATTEMPTS: usize = 3;

/// Client errors that a retry of the same request cannot change: bad request, refused key,
/// forbidden, model not found, unprocessable. Rate limits (429), server errors and timeouts
/// are not in this list and keep their retries.
pub(crate) fn retry_cannot_help(status: Option<u16>) -> bool {
    matches!(status, Some(400 | 401 | 403 | 404 | 422))
}

/// One model a call may be sent to, with its worst-case plan.
#[derive(Clone)]
pub(crate) struct Step {
    pub(crate) model: String,
    pub(crate) plan: CallPlan,
}
pub(crate) struct AttemptInfo {
    pub(crate) step: usize,
    pub(crate) attempt: usize,
    pub(crate) model: String,
    pub(crate) label: String,
}
pub(crate) struct Chain {
    pub(crate) result: Result<(Completion, usize), String>,
    pub(crate) cost: Cost,
}
impl Chain {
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
}

/// Output ceiling for the combine: the leader writes analysis, master PRD and audit in one answer.
const COMBINE_MAX_OUTPUT_TOKENS: u64 = 128_000;
struct PendingBlow {
    idea: String,
    ultimate: String,
    attackers: Vec<AttackRun>,
    leader: CallPlan,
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
    let (cmd_tx, mut cmd_rx) = unbounded_channel::<Cmd>();
    let (tx, rx) = unbounded_channel::<Ev>();
    let shared = Arc::new(Shared {
        tuning,
        http: openrouter::http_client()?,
        cfg,
        ledger,
        tx,
        cwd,
        catalog: Mutex::new(None),
        used: Mutex::new(Default::default()),
        skips: Mutex::new(Default::default()),
    });
    let debate_tx = crate::debate::runner::spawn(shared.clone());
    tokio::spawn(async move {
        let mut idea = String::new();
        let mut pending: Option<PendingMembers> = None;
        let mut combine: Option<PendingCombine> = None;
        let mut retry: Option<PendingRetry> = None;
        let mut blow: Option<PendingBlow> = None;
        let mut ultimate: Option<String> = None;
        let mut dir: Option<OutputDir> = None;
        let mut plans: Vec<Option<String>> = Vec::new();
        // PRDs finish on their own tasks; this channel carries them back for combining.
        let (done_tx, mut done_rx) = unbounded_channel::<(usize, String)>();
        let (ult_tx, mut ult_rx) = unbounded_channel::<String>();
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
                cmd = cmd_rx.recv() => {
                    let Some(cmd) = cmd else { break };
                    match cmd {
                        Cmd::Submit(text) => {
                            idea = text;
                            pending = None;
                            combine = None;
                            retry = None;
                            blow = None;
                            ultimate = None;
                            let _ = shared.tx.send(Ev::Pricing(Kind::Members));
                            match shared.quote_members(&idea).await {
                                Ok((quote, skipped, prepared)) => {
                                    pending = Some(prepared);
                                    let _ = shared.tx.send(Ev::Quote { kind: Kind::Members, quote, skipped });
                                }
                                Err(message) => {
                                    let _ = shared.tx.send(Ev::Failed { kind: Kind::Members, message });
                                }
                            }
                        }
                        Cmd::Approve => {
                            if let Some(prepared) = pending.take() {
                                match shared.start_members(prepared, &mut dir, done_tx.clone()) {
                                    Ok(()) => {
                                        plans = vec![None; shared.cfg.members.len()];
                                    }
                                    Err(message) => {
                                        let _ = shared.tx.send(Ev::Failed { kind: Kind::Members, message });
                                    }
                                }
                            } else if let Some(prepared) = combine.take()
                                && let Some(dir) = &dir
                            {
                                    let reserve = shared.ledger.lock().map_err(|_| ()).and_then(|mut l| {
                                        l.reserve(prepared.plan.max_micros, money::usd_up(shared.cfg.daily_max_usd))
                                            .map_err(|_| ())
                                    });
                                    match reserve {
                                        Ok(()) => {
                                            let s = shared.clone();
                                            let dir = dir.clone();
                                            let idea = idea.clone();
                                            let ult = ult_tx.clone();
                                            tokio::spawn(async move { s.run_combine(prepared, dir, idea, ult).await });
                                        }
                                        Err(()) => {
                                            let message = shared.cap_message(prepared.plan.max_micros);
                                            let _ = shared.tx.send(Ev::Failed { kind: Kind::Combine, message });
                                        }
                                    }
                            } else if let Some(prepared) = blow.take()
                                && let Some(dir) = &dir
                            {
                                let reserve = shared.ledger.lock().map_err(|_| ()).and_then(|mut l| {
                                    l.reserve(prepared.total, money::usd_up(shared.cfg.daily_max_usd))
                                        .map_err(|_| ())
                                });
                                match reserve {
                                    Ok(()) => {
                                        let (s, dir) = (shared.clone(), dir.clone());
                                        tokio::spawn(async move { s.run_blow(prepared, dir).await });
                                    }
                                    Err(()) => {
                                        let message = shared.cap_message(prepared.total);
                                        let _ = shared.tx.send(Ev::Failed { kind: Kind::Blow, message });
                                    }
                                }
                            } else if let Some(prepared) = retry.take()
                                && let Some(dir) = &dir
                            {
                                let index = prepared.run.index;
                                let reserve = shared.ledger.lock().map_err(|_| ()).and_then(|mut l| {
                                    l.reserve(prepared.total, money::usd_up(shared.cfg.daily_max_usd))
                                        .map_err(|_| ())
                                });
                                match reserve {
                                    Ok(()) => {
                                        let s = shared.clone();
                                        let (dir, done) = (dir.clone(), done_tx.clone());
                                        let (system, user) = (prompts::system_message(), prompts::member_user_message(&idea));
                                        tokio::spawn(async move {
                                            s.run_member(prepared.run, system, user, dir, done, "Retry").await
                                        });
                                    }
                                    Err(()) => {
                                        let message = shared.cap_message(prepared.total);
                                        let _ = shared.tx.send(Ev::Failed { kind: Kind::Retry(index), message });
                                    }
                                }
                            }
                        }
                        Cmd::Debate(command) => {
                            let _ = debate_tx.send(command);
                        }
                        Cmd::SkipMember(index) => {
                            if let Ok(skips) = shared.skips.lock()
                                && let Some(flag) = skips.get(&index)
                            {
                                let _ = flag.send(true);
                            }
                        }
                        Cmd::Decline => {
                            blow = None;
                            pending = None;
                            combine = None;
                            retry = None;
                        }
                        Cmd::Restore(run) => {
                            let run = *run;
                            idea = run.idea;
                            dir = Some(run.dir);
                            plans = run.plans;
                            plans.resize(shared.cfg.members.len(), None);
                            ultimate = run.ultimate;
                            (pending, combine, retry, blow) = (None, None, None, None);
                        }
                        Cmd::PrepareBlow => {
                            let Some(text) = ultimate.clone().filter(|_| dir.is_some()) else {
                                let _ = shared.tx.send(Ev::Failed {
                                    kind: Kind::Blow,
                                    message: "Blow it up needs the Ultimate PRD first.".into(),
                                });
                                continue;
                            };
                            (pending, combine, retry, blow) = (None, None, None, None);
                            let _ = shared.tx.send(Ev::Pricing(Kind::Blow));
                            match shared.quote_blow(&idea, &text).await {
                                Ok((quote, skipped, prepared)) => {
                                    blow = Some(prepared);
                                    let _ = shared.tx.send(Ev::Quote { kind: Kind::Blow, quote, skipped });
                                }
                                Err(message) => {
                                    let _ = shared.tx.send(Ev::Failed { kind: Kind::Blow, message });
                                }
                            }
                        }
                        Cmd::PrepareRetry(index) => {
                            blow = None;
                            pending = None;
                            combine = None;
                            retry = None;
                            let kind = Kind::Retry(index);
                            let _ = shared.tx.send(Ev::Pricing(kind));
                            match shared.quote_retry(index, &idea, dir.is_some()).await {
                                Ok((quote, prepared)) => {
                                    retry = Some(prepared);
                                    let _ = shared.tx.send(Ev::Quote { kind, quote, skipped: vec![] });
                                }
                                Err(message) => {
                                    let _ = shared.tx.send(Ev::Failed { kind, message });
                                }
                            }
                        }
                        Cmd::PrepareCombine => {
                            let finished: Vec<(String, String)> = plans
                                .iter()
                                .zip(&shared.cfg.members)
                                .filter_map(|(plan, m)| {
                                    plan.clone().map(|text| (format!("{} ({})", m.nick, m.model), text))
                                })
                                .collect();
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
                            let _ = shared.tx.send(Ev::Pricing(Kind::Combine));
                            match shared.quote_combine(&idea, finished).await {
                                Ok((quote, prepared)) => {
                                    combine = Some(prepared);
                                    let _ = shared.tx.send(Ev::Quote { kind: Kind::Combine, quote, skipped: vec![] });
                                }
                                Err(message) => {
                                    let _ = shared.tx.send(Ev::Failed { kind: Kind::Combine, message });
                                }
                            }
                        }
                    }
                }
            }
        }
    });
    Ok((cmd_tx, rx))
}

impl Shared {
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
    pub(crate) fn cap_message(&self, needs: Micros) -> String {
        let spent = self.ledger.lock().map(|l| l.spent()).unwrap_or(0);
        money::Refusal::DailyCap {
            spent,
            cap: self.cap(),
            needs,
        }
        .to_string()
    }

    async fn quote_members(
        &self,
        idea: &str,
    ) -> Result<(Quote, Vec<(String, String)>, PendingMembers), String> {
        let catalog = self.catalog().await?;
        let system = prompts::system_message();
        let user = prompts::member_user_message(idea);
        let chars = system.chars().count() + user.chars().count();
        let repair_plan = self.repair_plan(&catalog);
        let mut runs = Vec::new();
        let mut skipped = Vec::new();
        let mut quote = Quote {
            title: format!(
                "{} written at the same time",
                count_phrase(self.cfg.members.len())
            ),
            ..Quote::default()
        };
        for (index, member) in self.cfg.members.iter().enumerate() {
            let planned = catalog
                .priced(&member.model)
                .and_then(|info| money::plan_call(info, chars));
            match planned {
                Ok(plan) => {
                    quote.lines.push(QuoteLine {
                        label: member.nick.clone(),
                        model: member.model.clone(),
                        micros: plan.max_micros,
                    });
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
            ));
        }
        quote.extra = self.extra_line(
            &catalog,
            &runs.iter().map(|r| r.plan.clone()).collect::<Vec<_>>(),
            chars,
            true,
        );
        let total = quote.base_total();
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
    ) -> Option<QuoteLine> {
        let mut micros: Micros = plans.iter().map(|p| p.max_micros * 2).sum();
        let mut names = Vec::new();
        if fallbacks {
            for model in &self.cfg.fallback_models {
                if let Ok(plan) = catalog
                    .priced(model)
                    .and_then(|info| money::plan_call(info, chars))
                {
                    micros += plan.max_micros * ATTEMPTS as u64 * plans.len() as u64;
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

    /// Worst case for a repair: a PRD that fills the whole output allowance, read back in.
    fn repair_plan(&self, catalog: &Catalog) -> Option<CallPlan> {
        let repair_chars = openrouter::MAX_OUTPUT_TOKENS as usize * 3 + 4000;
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
    ) -> Result<(Quote, PendingRetry), String> {
        if !started {
            return Err("There is nothing to retry yet.".into());
        }
        let member = self
            .cfg
            .members
            .get(index)
            .cloned()
            .ok_or("That member does not exist.")?;
        let catalog = self.catalog().await?;
        let system = prompts::system_message();
        let user = prompts::member_user_message(idea);
        let chars = system.chars().count() + user.chars().count();
        let plan = catalog
            .priced(&member.model)
            .and_then(|info| money::plan_call(info, chars))?;
        let repair = self.repair_plan(&catalog);
        let mut quote = Quote {
            title: format!("Call {} again", member.nick),
            lines: vec![QuoteLine {
                label: member.nick.clone(),
                model: member.model.clone(),
                micros: plan.max_micros,
            }],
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
        quote.extra = self.extra_line(&catalog, std::slice::from_ref(&plan), chars, true);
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
        let folder =
            OutputDir::create(&self.cwd, &prompts::slug(&prepared.idea)).map_err(|_| {
                // Nothing was sent, so the hold is returned.
                if let Ok(mut l) = self.ledger.lock() {
                    l.settle(prepared.total, 0);
                }
                "Squad cannot create the squad-prds folder here. Nothing was sent.".to_owned()
            })?;
        // The idea as typed, so a saved plan can be opened later with its exact words.
        let _ = std::fs::write(folder.idea_file(), format!("{}\n", prepared.idea.trim()));
        let _ = self.tx.send(Ev::Started {
            folder: folder.path.clone(),
        });
        *dir = Some(folder.clone());
        let system = prompts::system_message();
        let user = prompts::member_user_message(&prepared.idea);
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

    async fn call(
        &self,
        plan: &CallPlan,
        system: Option<String>,
        user: String,
        on_delta: impl FnMut(Delta),
    ) -> Result<Completion, CallError> {
        let request = plan.request(system, user);
        let total = Duration::from_millis(openrouter::entry_generation_timeout_ms(plan.max_tokens));
        openrouter::stream_chat(&self.http, &self.cfg, &request, total, on_delta).await
    }

    /// The steps a call walks through: its own model, then each fallback that is listed and priced.
    pub(crate) async fn fallback_steps(&self, chars: usize) -> Vec<Step> {
        let Ok(catalog) = self.catalog().await else {
            return Vec::new();
        };
        self.cfg
            .fallback_models
            .iter()
            .filter_map(|model| {
                let plan = catalog
                    .priced(model)
                    .and_then(|info| money::plan_call(info, chars))
                    .ok()?;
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
        let mut cost = Cost::default();
        let mut errors: Vec<String> = Vec::new();
        let fallbacks = steps.len().saturating_sub(1);
        for (si, step) in steps.iter().enumerate() {
            for attempt in 1..=ATTEMPTS {
                if !(prepaid && si == 0 && attempt == 1) {
                    let reserved = self.ledger.lock().map_err(|_| ()).and_then(|mut l| {
                        l.reserve(step.plan.max_micros, self.cap()).map_err(|_| ())
                    });
                    if reserved.is_err() {
                        errors.push(format!(
                            "Retrying stopped. {}",
                            self.cap_message(step.plan.max_micros)
                        ));
                        return Chain::failed(errors, cost);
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
                on_attempt(AttemptInfo {
                    step: si,
                    attempt,
                    model: step.model.clone(),
                    label,
                });
                if let Some(rx) = &skip
                    && *rx.borrow()
                {
                    self.release(step.plan.max_micros);
                    errors.push(SKIPPED.to_owned());
                    return Chain::failed(errors, cost);
                }
                let call = self.call(&step.plan, system.clone(), user.clone(), &mut on_delta);
                let result = match skip.as_mut() {
                    Some(rx) => tokio::select! {
                        r = call => r,
                        () = skipped(rx) => Err(CallError {
                            message: SKIPPED.to_owned(),
                            sent: Sent::Unknown,
                            usage: None,
                            status: None,
                            retry_after: None,
                        }),
                    },
                    None => call.await,
                };
                let was_skipped = result.as_ref().is_err_and(|e| e.message == SKIPPED);
                let spent = self.settle(step.plan.max_micros, &result);
                cost.micros += spent.micros;
                cost.unknown |= spent.unknown;
                if was_skipped {
                    cost.unknown |= spent.micros > 0;
                    errors.push(SKIPPED.to_owned());
                    return Chain::failed(errors, cost);
                }
                let error = match result {
                    Ok(completion) => {
                        return Chain {
                            result: Ok((completion, si)),
                            cost,
                        };
                    }
                    Err(error) => error,
                };
                let message = self.cfg.api_key.redact(&error.message);
                errors.push(format!("{} attempt {attempt}: {message}", step.model));
                let lead = match error.status {
                    Some(status) => format!("OpenRouter returned HTTP {status}: {message}"),
                    None => message.clone(),
                };
                if retry_cannot_help(error.status) {
                    if let Some(next) = steps.get(si + 1) {
                        let detail = crate::plain::ellipsize(&message, 140);
                        on_wait(format!(
                            "{} rejected the request (HTTP {}: {detail}), which retrying will not fix, so the fallback model takes over: {}",
                            step.model,
                            error.status.unwrap_or(0),
                            next.model
                        ));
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
                                    errors.push(SKIPPED.to_owned());
                                    return Chain::failed(errors, cost);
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
        Chain::failed(errors, cost)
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
            model: run.member.model.clone(),
            plan: run.plan.clone(),
        }];
        steps.extend(self.fallback_steps(chars).await);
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
                        user: user.clone(),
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
                send(MemberEv::Failed { reason, cost });
                return;
            }
        };
        let mut text = completion.text.trim().to_owned();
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
        let missing = prompts::missing_sections(&text);
        match (missing.is_empty(), run.repair) {
            (true, _) => self.release(repair_hold),
            (false, None) => {
                warning = Some(join_warning(
                    warning,
                    format!(
                        "Missing sections {}; format repair was unavailable.",
                        list(&missing)
                    ),
                ));
            }
            (false, Some(plan)) => {
                send(MemberEv::Repairing);
                let message = prompts::format_repair_message(&text);
                let mut repair_steps = vec![Step {
                    model: self.cfg.format_model.clone(),
                    plan,
                }];
                repair_steps.extend(self.fallback_steps(message.chars().count()).await);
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
                                user: message.clone(),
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
                        let repaired_text = repaired.text.trim().to_owned();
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
                            let still = prompts::missing_sections(&text);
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

    async fn quote_combine(
        &self,
        idea: &str,
        finished: Vec<(String, String)>,
    ) -> Result<(Quote, PendingCombine), String> {
        let catalog = self.catalog().await?;
        let info = catalog.priced(&self.cfg.leader)?;
        let mut order: Vec<usize> = (0..finished.len()).collect();
        order.shuffle(&mut rand::rng());
        let plans: Vec<&str> = order.iter().map(|i| finished[*i].1.as_str()).collect();
        let sources = order
            .iter()
            .enumerate()
            .map(|(k, i)| format!("{} = {}", prompts::plan_label(k), finished[*i].0))
            .collect();
        let user = prompts::leader_user_message(idea, &plans);
        let system = prompts::system_message();
        let plan = money::plan_call_capped(
            info,
            user.chars().count() + system.chars().count(),
            COMBINE_MAX_OUTPUT_TOKENS,
            money::LEADER_EFFORT,
        )?;
        let quote = Quote {
            title: "Combine into the Ultimate PRD".into(),
            lines: vec![QuoteLine {
                label: "Squad Leader".into(),
                model: self.cfg.leader.clone(),
                micros: plan.max_micros,
            }],
            contingent: vec![],
            extra: None,
        };
        let mut quote = quote;
        quote.extra = self.extra_line(&catalog, std::slice::from_ref(&plan), 0, false);
        Ok((
            quote,
            PendingCombine {
                plan,
                user,
                sources,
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
        let system = prompts::system_message();
        let step = Step {
            model: self.cfg.leader.clone(),
            plan: prepared.plan.clone(),
        };
        // The leader is tried up to three times and has no fallback.
        let chain = self
            .run_chain(
                &[step],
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
                        user: prepared.user.clone(),
                    });
                },
                |note| send(CombineEv::Retrying(note)),
            )
            .await;
        let cost = chain.cost;
        match chain.result {
            Ok((completion, _)) => {
                let parts = prompts::parse_combine(&completion.text);
                let text = parts.prd;
                let mut warning = completion.truncated().then(|| {
                    "The leader hit its output limit, so this PRD may be cut off.".to_owned()
                });
                if let Some(analysis) = parts.analysis {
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
                if let Some(audit) = parts.audit
                    && folder.save(&folder.combine_audit_file(), &audit).is_err()
                {
                    warning = Some(join_warning(
                        warning,
                        "Squad could not save the leader's audit.".into(),
                    ));
                }
                let path = folder.ultimate_file();
                if folder.save(&path, &text).is_err() {
                    warning = Some(join_warning(
                        warning,
                        "Squad could not save the Ultimate PRD.".into(),
                    ));
                }
                let _ = ultimate.send(text.clone());
                send(CombineEv::Done {
                    text,
                    warning,
                    cost,
                    path,
                });
            }
            Err(reason) => send(CombineEv::Failed { reason, cost }),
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
    ) -> Result<(Quote, Vec<(String, String)>, PendingBlow), String> {
        let catalog = self.catalog().await?;
        let system = prompts::system_message();
        let user = prompts::attack_user_message(idea, ultimate);
        let chars = prompts::reviewer_system().chars().count() + user.chars().count();
        let mut quote = Quote {
            title: "Blow it up: the members attack the Ultimate PRD, then the leader rules and rewrites"
                .into(),
            ..Quote::default()
        };
        let (mut attackers, mut skipped) = (Vec::new(), Vec::new());
        for (index, member) in self.cfg.members.iter().enumerate() {
            // A member whose PRD came from a fallback attacks with that same working model.
            let mut member = member.clone();
            if let Some(model) = self.used.lock().ok().and_then(|u| u.get(&index).cloned()) {
                member.model = model;
            }
            match catalog
                .priced(&member.model)
                .and_then(|info| money::plan_call(info, chars))
            {
                Ok(plan) => {
                    quote.lines.push(QuoteLine {
                        label: format!("{} attack", member.nick),
                        model: member.model.clone(),
                        micros: plan.max_micros,
                    });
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
        if attackers.len() < 2 {
            return Err(
                "Blow it up needs at least two members that can be priced, so nothing was sent."
                    .into(),
            );
        }
        // The leader reads every reviewer's list, each cut to a fixed size, so this is a bound.
        let leader_chars = system.chars().count()
            + idea.chars().count()
            + ultimate.chars().count()
            + 1500
            + attackers.len() * (prompts::DEFECT_CAP_CHARS + 80);
        let leader = catalog
            .priced(&self.cfg.leader)
            .and_then(|info| money::plan_leader_call(info, leader_chars))?;
        quote.lines.push(QuoteLine {
            label: "Squad Leader ruling + v2".into(),
            model: self.cfg.leader.clone(),
            micros: leader.max_micros,
        });
        quote.extra = self.extra_line(
            &catalog,
            &attackers.iter().map(|a| a.plan.clone()).collect::<Vec<_>>(),
            chars,
            true,
        );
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
        let total = quote.base_total();
        Ok((
            quote,
            skipped,
            PendingBlow {
                idea: idea.to_owned(),
                ultimate: ultimate.to_owned(),
                attackers,
                leader,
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
            model: run.member.model.clone(),
            plan: run.plan.clone(),
        }];
        steps.extend(self.fallback_steps(chars).await);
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
                        user: user.clone(),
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
            leader,
            ..
        } = prepared;
        let system = prompts::system_message();
        let user = prompts::attack_user_message(&idea, &ultimate);
        let reviewer_system = prompts::reviewer_system();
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
                let checked = prompts::check_findings(letter, &text, &ultimate);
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
                    &unanswered,
                    outcome,
                    rulings,
                    raw,
                    patched,
                );
                let path = folder.blow_file();
                let saved = folder.save(&path, &text).is_ok();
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
            let reason = "No finding quoted the PRD's own text, so all were dropped. The ruling was not sent.".to_owned();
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
        let user = prompts::ruling_user_message(&idea, &ultimate, &refs);
        send(RuleEv::Running);
        let chain = self
            .run_chain(
                &[Step {
                    model: self.cfg.leader.clone(),
                    plan: leader.clone(),
                }],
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
                        user: user.clone(),
                    });
                },
                |note| send(RuleEv::Retrying(note)),
            )
            .await;
        let cost = chain.cost;
        let completion = match chain.result {
            Ok((completion, _)) => completion,
            Err(reason) => {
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
        match prompts::parse_ruling(&answer) {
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
                    let spliced = prompts::splice_sections(&ultimate, &changed);
                    patched = patch_report(&spliced);
                    if spliced.replaced.is_empty() {
                        kept_v1 = Some("No changed section could be applied to v1.".to_owned());
                    } else if let Err(why) = prompts::guard_v2(&ultimate, &spliced.text) {
                        kept_v1 = Some(why);
                    } else {
                        let path = folder.ultimate_v2_file();
                        if folder.save(&path, &spliced.text).is_ok() {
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

/// `<idea>-blow-it-up.md`: every reviewer's defects, then the leader's rulings.
fn findings_text(
    idea: &str,
    reviewers: &[Reviewer],
    unanswered: &[(String, String)],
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
    if let Some(rulings) = rulings {
        text.push_str(&format!(
            "\n## The leader's rulings\n\n{}\n",
            rulings.trim()
        ));
        if !patched.is_empty() {
            text.push_str(&format!("\n## Sections replaced in v1\n\n{patched}"));
        }
    } else if let Some(raw) = raw {
        text.push_str(&format!(
            "\n## The leader's answer (could not be read as rulings plus changed sections)\n\n{}\n",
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
