//! Ask me first: the leader call that runs before a combine, and the approved combine that
//! waits for the answers.
//!
//! The approval holds the worst case of both calls. The question call settles its own part;
//! the combine's part stays held here until the combine starts or the request is dropped.
use super::*;
use crate::ask;
use tokio::task::JoinHandle;

/// The question call of an asking quote.
pub(super) struct PendingAsk {
    pub(super) plan: CallPlan,
    user: String,
    /// The plans in the order the combine sees them, to rebuild its prompt with the decisions.
    plans: Vec<String>,
}

/// An approved combine that has not started.
pub(super) struct Held {
    combine: PendingCombine,
    folder: OutputDir,
    plans: Vec<String>,
}

pub(super) enum Asking {
    Calling {
        held: Box<Held>,
        stop: watch::Sender<bool>,
        task: JoinHandle<Chain>,
    },
    Waiting {
        held: Box<Held>,
        questions: Vec<ask::Question>,
    },
}

/// The question call's chain, once it ends; never resolves when none is running.
pub(super) async fn finished(asking: &mut Option<Asking>) -> Option<Chain> {
    match asking {
        Some(Asking::Calling { task, .. }) => task.await.ok(),
        _ => std::future::pending().await,
    }
}

/// `user` with room for the largest decisions block, for a CLI seat's size cap. Four-byte
/// characters: the answers may be in any script, and the cap counts bytes.
pub(super) fn with_decision_room(user: &str) -> String {
    format!("{user}{}", "\u{10000}".repeat(ask::BLOCK_CAP_CHARS))
}

impl PendingAsk {
    pub(super) fn chars(&self) -> usize {
        ask::SYSTEM.chars().count() + self.user.chars().count()
    }
}

/// What the question call typically answers with, for the typical-cost line.
pub(super) const TYPICAL_ASK_OUT: u64 = 1_500;

impl Shared {
    pub(super) fn decisions(&self) -> Option<String> {
        self.decisions.lock().ok().and_then(|d| d.clone())
    }
    pub(super) fn decide_on(&self, decisions: Option<String>) {
        if let Ok(mut d) = self.decisions.lock() {
            *d = decisions;
        }
    }
    /// The idea as the stages after the combine are told it.
    pub(super) fn decided_idea(&self, idea: &str) -> String {
        ask::idea_with(idea, self.decisions().as_deref())
    }

    /// Price the question call, and check that the combine still fits once it has to make room
    /// for the decisions. Any error means: combine without questions.
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn plan_ask(
        &self,
        catalog: &Catalog,
        info: Option<&ModelInfo>,
        model: &str,
        idea: &str,
        plans: &[&str],
        system: &str,
        user: &str,
    ) -> Result<PendingAsk, QuoteErr> {
        let question = ask::user_message(idea, plans);
        let chars = ask::SYSTEM.chars().count() + question.chars().count();
        let room = system.chars().count() + user.chars().count() + ask::BLOCK_CAP_CHARS;
        let plan = if self.leader_seat_kind().is_some() {
            let (plan, _) = self
                .plan_seat_capped(
                    "leader",
                    model,
                    info,
                    ask::SYSTEM,
                    &question,
                    None,
                    ask::MAX_OUTPUT_TOKENS,
                )
                .await?;
            let padded = with_decision_room(user);
            let (mut combine, _) = self
                .plan_seat("leader", model, info, system, &padded)
                .await?;
            combine.max_tokens = COMBINE_MAX_OUTPUT_TOKENS;
            self.seat_paid_steps(catalog, &combine, model, room)?;
            plan
        } else {
            let info = info.ok_or_else(|| format!("{model} has no listed price"))?;
            if !self.fits(info, room, FIT_OUTPUT_TOKENS) {
                return Err("the combine would have no room for the decisions".into());
            }
            self.plan_with(info, room, COMBINE_MAX_OUTPUT_TOKENS, money::LEADER_EFFORT)?;
            self.plan_with(info, chars, ask::MAX_OUTPUT_TOKENS, money::LEADER_EFFORT)?
        };
        Ok(PendingAsk {
            plan,
            user: question,
            plans: plans.iter().map(|p| (*p).to_owned()).collect(),
        })
    }

    /// Start the question call; both calls are already held against the daily cap.
    pub(super) fn start_ask(
        self: &Arc<Self>,
        call: PendingAsk,
        combine: PendingCombine,
        folder: OutputDir,
    ) -> Asking {
        let _ = self.tx.send(Ev::Ask(AskEv::Running));
        let (stop, skip) = watch::channel(false);
        let shared = self.clone();
        let PendingAsk { plan, user, plans } = call;
        let task = tokio::spawn(async move {
            let step = Step {
                model: plan.model.clone(),
                plan,
            };
            shared
                .run_chain_skippable(
                    std::slice::from_ref(&step),
                    Some(ask::SYSTEM.to_owned()),
                    user,
                    true,
                    ask::QUOTE_LABEL,
                    |_| {},
                    |_| {},
                    |note| {
                        let _ = shared.tx.send(Ev::Ask(AskEv::Retrying(note)));
                    },
                    Some(skip),
                )
                .await
        });
        Asking::Calling {
            held: Box::new(Held {
                combine,
                folder,
                plans,
            }),
            stop,
            task,
        }
    }

    /// The question call ended: wait for answers, or combine at once when there is nothing to ask.
    pub(super) fn asked(
        self: &Arc<Self>,
        asking: &mut Option<Asking>,
        chain: Option<Chain>,
        ultimate: UnboundedSender<String>,
    ) {
        let Some(Asking::Calling { held, .. }) = asking.take() else {
            return;
        };
        let cost = chain.as_ref().map_or(
            Cost {
                micros: 0,
                unknown: true,
            },
            |c| c.cost,
        );
        let questions = match chain.map(|c| c.result) {
            Some(Ok((completion, _))) => ask::parse(&completion.text).map_err(
                |_| "The Squad Leader's questions could not be read, so it combines as before.",
            ),
            _ => Err("The question call failed, so the Squad Leader combines as before."),
        };
        let reason = match questions {
            Ok(questions) if !questions.is_empty() => {
                let _ = self.tx.send(Ev::Ask(AskEv::Questions {
                    questions: questions.clone(),
                    cost,
                }));
                *asking = Some(Asking::Waiting { held, questions });
                return;
            }
            Ok(_) => "The Squad Leader found nothing you need to decide, so it combines as before.",
            Err(reason) => reason,
        };
        let _ = self.tx.send(Ev::Ask(AskEv::Skipped {
            reason: reason.to_owned(),
            cost,
        }));
        self.start_combine(held.combine, held.folder, ultimate);
    }

    /// The answers are in: put them in the combine's prompt and start it on the existing hold.
    /// Ignored when nothing is waiting for them.
    pub(super) fn decide(
        self: &Arc<Self>,
        asking: &mut Option<Asking>,
        answers: &[ask::Answer],
        idea: &str,
        ultimate: UnboundedSender<String>,
    ) {
        match asking.take() {
            Some(Asking::Waiting { held, questions }) => {
                let Held {
                    mut combine,
                    folder,
                    plans,
                } = *held;
                if let Some(block) = ask::decisions_block(&questions, answers) {
                    let plans: Vec<&str> = plans.iter().map(String::as_str).collect();
                    combine.user = self.leader_user(&ask::idea_with(idea, Some(&block)), &plans);
                    combine.decisions = Some(block);
                }
                self.start_combine(combine, folder, ultimate);
            }
            other => *asking = other,
        }
    }

    pub(super) fn start_combine(
        self: &Arc<Self>,
        combine: PendingCombine,
        folder: OutputDir,
        ultimate: UnboundedSender<String>,
    ) {
        let shared = self.clone();
        tokio::spawn(async move {
            shared
                .run_combine(combine, folder, String::new(), ultimate)
                .await
        });
    }

    /// Give up on an asking combine and release its hold. `None` when there was none; the inner
    /// cost is what the question call had spent when it was stopped while running.
    pub(super) async fn drop_asking(&self, asking: &mut Option<Asking>) -> Option<Option<Cost>> {
        let (held, spent) = match asking.take()? {
            Asking::Calling { held, stop, task } => {
                // The call settles its own hold as it stops.
                let _ = stop.send(true);
                (held, task.await.ok().map(|chain| chain.cost))
            }
            Asking::Waiting { held, .. } => (held, None),
        };
        self.release(held.combine.plan.max_micros);
        Some(spent)
    }
}
