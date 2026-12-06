//! The step 1 flow: price, ask, write six PRDs at once, repair format if needed, combine.
//!
//! The engine runs as one task. The screen sends [`Cmd`]s and receives [`Ev`]s; neither
//! side shares state. Every provider call is sent once and never resent.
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
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Members,
    Combine,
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
}
struct PendingRetry {
    run: MemberRun,
    total: Micros,
}

struct Shared {
    cfg: Config,
    http: reqwest::Client,
    ledger: SharedLedger,
    tx: UnboundedSender<Ev>,
    cwd: PathBuf,
    catalog: Mutex<Option<Catalog>>,
}

/// Start the engine task. `cwd` is where `squad-prds/` is created.
pub fn spawn(
    cfg: Config,
    cwd: PathBuf,
    ledger: SharedLedger,
) -> Result<(UnboundedSender<Cmd>, UnboundedReceiver<Ev>), String> {
    let (cmd_tx, mut cmd_rx) = unbounded_channel::<Cmd>();
    let (tx, rx) = unbounded_channel::<Ev>();
    let shared = Arc::new(Shared {
        http: openrouter::http_client()?,
        cfg,
        ledger,
        tx,
        cwd,
        catalog: Mutex::new(None),
    });
    tokio::spawn(async move {
        let mut idea = String::new();
        let mut pending: Option<PendingMembers> = None;
        let mut combine: Option<PendingCombine> = None;
        let mut retry: Option<PendingRetry> = None;
        let mut dir: Option<OutputDir> = None;
        let mut plans: Vec<Option<String>> = Vec::new();
        // PRDs finish on their own tasks; this channel carries them back for combining.
        let (done_tx, mut done_rx) = unbounded_channel::<(usize, String)>();
        loop {
            tokio::select! {
                biased;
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
                                            tokio::spawn(async move { s.run_combine(prepared, dir, idea).await });
                                        }
                                        Err(()) => {
                                            let message = shared.cap_message(prepared.plan.max_micros);
                                            let _ = shared.tx.send(Ev::Failed { kind: Kind::Combine, message });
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
                        Cmd::Decline => {
                            pending = None;
                            combine = None;
                            retry = None;
                        }
                        Cmd::PrepareRetry(index) => {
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
                            let finished: Vec<String> = plans.iter().flatten().cloned().collect();
                            if finished.len() < 2 {
                                let _ = shared.tx.send(Ev::Failed {
                                    kind: Kind::Combine,
                                    message: "Combine needs at least two finished PRDs.".into(),
                                });
                                continue;
                            }
                            pending = None;
                            retry = None;
                            let _ = shared.tx.send(Ev::Pricing(Kind::Combine));
                            match shared.quote_combine(&idea, finished) {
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
    async fn catalog(&self) -> Result<Catalog, String> {
        if let Some(catalog) = self.catalog.lock().map_err(|_| "internal error")?.clone() {
            return Ok(catalog);
        }
        let catalog = openrouter::fetch_catalog(&self.http, &self.cfg).await?;
        *self.catalog.lock().map_err(|_| "internal error")? = Some(catalog.clone());
        Ok(catalog)
    }

    fn cap(&self) -> Micros {
        money::usd_up(self.cfg.daily_max_usd)
    }
    fn cap_message(&self, needs: Micros) -> String {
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
            title: "Six PRDs, written at the same time".into(),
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
        let total = quote.total();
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
        };
        if let Some(repair) = &repair {
            quote.contingent.push(QuoteLine {
                label: format!("{} format repair", member.nick),
                model: self.cfg.format_model.clone(),
                micros: repair.max_micros,
            });
        }
        let total = quote.total();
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
        let send = |ev: MemberEv| {
            let _ = self.tx.send(Ev::Member(index, ev));
        };
        send(MemberEv::Running);
        let repair_hold = run.repair.as_ref().map_or(0, |plan| plan.max_micros);
        send(MemberEv::Prompt {
            label: label.to_owned(),
            model: run.member.model.clone(),
            system: Some(system.clone()),
            user: user.clone(),
        });
        let result = self
            .call(&run.plan, Some(system), user, |delta| {
                send_delta(
                    &delta,
                    |t| send(MemberEv::Text(t)),
                    |t| send(MemberEv::Think(t)),
                );
            })
            .await;
        let mut cost = self.settle(run.plan.max_micros, &result);
        let completion = match result {
            Ok(completion) => completion,
            Err(error) => {
                // The repair hold was never needed.
                self.release(repair_hold);
                send(MemberEv::Failed {
                    reason: self.cfg.api_key.redact(&error.message),
                    cost,
                });
                return;
            }
        };
        let mut text = completion.text.trim().to_owned();
        let mut warning = completion
            .truncated()
            .then(|| "The model hit its output limit, so this PRD may be cut off.".to_owned());
        let path = folder.member_file(&run.member.nick);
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
                send(MemberEv::Prompt {
                    label: "Format repair".to_owned(),
                    model: self.cfg.format_model.clone(),
                    system: None,
                    user: message.clone(),
                });
                let result = self
                    .call(&plan, None, message, |delta| {
                        send_delta(
                            &delta,
                            |t| send(MemberEv::Text(t)),
                            |t| send(MemberEv::Think(t)),
                        );
                    })
                    .await;
                let repair_cost = self.settle(repair_hold, &result);
                cost.micros += repair_cost.micros;
                cost.unknown |= repair_cost.unknown;
                match result {
                    Ok(repaired) => {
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
                    Err(error) => {
                        warning = Some(join_warning(
                            warning,
                            format!(
                                "Missing sections {}. Format repair failed ({}); the original was kept.",
                                list(&missing),
                                self.cfg.api_key.redact(&error.message)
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

    fn release(&self, held: Micros) {
        if held > 0
            && let Ok(mut ledger) = self.ledger.lock()
        {
            ledger.settle(held, 0);
        }
    }

    fn quote_combine(
        &self,
        idea: &str,
        finished: Vec<String>,
    ) -> Result<(Quote, PendingCombine), String> {
        let catalog = self
            .catalog
            .lock()
            .map_err(|_| "internal error".to_owned())?
            .clone()
            .ok_or("The model list is not loaded.")?;
        let info = catalog.priced(&self.cfg.leader)?;
        let mut order: Vec<usize> = (0..finished.len()).collect();
        order.shuffle(&mut rand::rng());
        let plans: Vec<&str> = order.iter().map(|i| finished[*i].as_str()).collect();
        let user = prompts::leader_user_message(idea, &plans);
        let system = prompts::system_message();
        let plan = money::plan_call(info, user.chars().count() + system.chars().count())?;
        let quote = Quote {
            title: "Combine into the Ultimate PRD".into(),
            lines: vec![QuoteLine {
                label: "Squad Leader".into(),
                model: self.cfg.leader.clone(),
                micros: plan.max_micros,
            }],
            contingent: vec![],
        };
        Ok((quote, PendingCombine { plan, user }))
    }

    async fn run_combine(
        self: Arc<Self>,
        prepared: PendingCombine,
        folder: OutputDir,
        _idea: String,
    ) {
        let send = |ev: CombineEv| {
            let _ = self.tx.send(Ev::Combine(ev));
        };
        send(CombineEv::Running);
        let system = prompts::system_message();
        send(CombineEv::Prompt {
            label: "Combining into the Ultimate PRD".to_owned(),
            model: self.cfg.leader.clone(),
            system: Some(system.clone()),
            user: prepared.user.clone(),
        });
        let result = self
            .call(
                &prepared.plan,
                Some(system),
                prepared.user.clone(),
                |delta| {
                    send_delta(
                        &delta,
                        |t| send(CombineEv::Text(t)),
                        |t| send(CombineEv::Think(t)),
                    );
                },
            )
            .await;
        let cost = self.settle(prepared.plan.max_micros, &result);
        match result {
            Ok(completion) => {
                let text = completion.text.trim().to_owned();
                let mut warning = completion.truncated().then(|| {
                    "The leader hit its output limit, so this PRD may be cut off.".to_owned()
                });
                let path = folder.ultimate_file();
                if folder.save(&path, &text).is_err() {
                    warning = Some(join_warning(
                        warning,
                        "Squad could not save the Ultimate PRD.".into(),
                    ));
                }
                send(CombineEv::Done {
                    text,
                    warning,
                    cost,
                    path,
                });
            }
            Err(error) => send(CombineEv::Failed {
                reason: self.cfg.api_key.redact(&error.message),
                cost,
            }),
        }
    }
}

/// Pass on whichever halves of a network read have text in them.
fn send_delta(delta: &Delta, text: impl FnOnce(String), think: impl FnOnce(String)) {
    if !delta.reasoning.is_empty() {
        think(delta.reasoning.clone());
    }
    if !delta.text.is_empty() {
        text(delta.text.clone());
    }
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
