//! Read-only whole-job bounds for question-first Debate and Grill.
use super::bounds::{self, Step};
use crate::{
    orchestrator::{
        judge,
        preflight::{self, ContextBounds},
        types::{DebatePlan, FrozenModel, FrozenPrompts, FrozenSources},
    },
    prompts::PromptPack,
};
use rusqlite::{Transaction, params};
use squad_protocol::*;
use squad_store::{Result, StoreError, commit::CommitGroup};
use std::collections::BTreeMap;

pub(super) struct Quote {
    pub estimate: DebateEstimate,
    pub collection: DebateEstimate,
    pub contest: DebateEstimate,
}

fn invalid(message: &'static str) -> StoreError {
    StoreError::Domain(ErrorCode::COST_UNKNOWN, message)
}
fn zero() -> DebateEstimate {
    DebateEstimate {
        estimated_usd: 0.,
        reserved_usd: 0.,
        remaining_usd: 0.,
        model_calls: 0,
    }
}
fn maximum(total: &mut DebateEstimate, candidate: &DebateEstimate) {
    total.estimated_usd = total.estimated_usd.max(candidate.estimated_usd);
    total.reserved_usd = total.reserved_usd.max(candidate.reserved_usd);
    total.model_calls = total.model_calls.max(candidate.model_calls);
}

/// All initial answers, plus the dearest admissible later participant selection.
/// Hypothetical output ceilings are monetary projections, never dispatch grants.
pub(super) fn build(
    tx: &Transaction<'_>,
    input: &UserMessageInput,
    parsed: &ParsedInput,
    bindings: &BTreeMap<String, ExecutorBinding>,
    config: Option<&SquadConfig>,
    fresh: bool,
    collection_bindings: Option<&BTreeMap<String, ExecutorBinding>>,
) -> Result<Quote> {
    let ParsedInput::QuestionFirst {
        input: conversation,
        mode,
        candidates,
        question,
        rounds,
        ..
    } = parsed
    else {
        return Err(invalid("Whole-job quote requires a question-first command"));
    };
    if candidates.len() < 2 || !(1..=10).contains(rounds) {
        return Err(invalid(
            "Question-first quote needs candidates and valid rounds",
        ));
    }
    if candidates
        .iter()
        .any(|nick| !bindings.contains_key(nick.as_str()))
    {
        return Err(StoreError::Domain(
            ErrorCode::MODEL_UNAVAILABLE,
            "Question-first member binding is unavailable",
        ));
    }
    // Zero price is independent of prompts, context size and participant choice.
    // Preserve free collection even in the lower-level router without a runtime
    // configuration; any unproven/paid binding takes the full checked path.
    let collection_bindings = collection_bindings.unwrap_or(bindings);
    if all_free(tx, bindings) && all_free(tx, collection_bindings) {
        let members = u32::try_from(candidates.len())
            .map_err(|_| invalid("Question-first roster is too large"))?;
        let mut collection = zero();
        collection.model_calls = members;
        let mut contest = zero();
        contest.model_calls = match mode {
            parser::QuestionFirstMode::Debate => u32::from(*rounds) * 3 + 1,
            parser::QuestionFirstMode::Grill => (members - 1)
                .checked_mul(2)
                .and_then(|n| n.checked_add(1))
                .and_then(|n| n.checked_mul(u32::from(*rounds)))
                .ok_or_else(|| invalid("Question-first call count overflow"))?,
        };
        let mut estimate = zero();
        estimate.model_calls = collection
            .model_calls
            .checked_add(contest.model_calls)
            .ok_or_else(|| invalid("Question-first call count overflow"))?;
        return Ok(Quote {
            estimate,
            collection,
            contest,
        });
    }
    let config=config.ok_or(StoreError::Domain(ErrorCode::NOT_READY,"Runtime configuration is required to price this paid question-first job. Configure the room or cancel."))?;
    let pack = PromptPack::from_override_dir(config.prompts.directory.as_deref())
        .map_err(|_| invalid("Question-first prompt pack is unavailable"))?;
    let references = super::references::quotes(tx, &conversation.quote)?;
    let content = super::references::content(question, &references);
    let mut steps = Vec::with_capacity(candidates.len());
    let mut future_history = BTreeMap::new();
    for nick in candidates {
        let binding = collection_bindings
            .get(nick.as_str())
            .ok_or(StoreError::Domain(
                ErrorCode::MODEL_UNAVAILABLE,
                "Question-first member binding is unavailable",
            ))?;
        let member = config
            .agents
            .iter()
            .find(|member| member.nick == *nick)
            .ok_or_else(|| invalid("Question-first member configuration is unavailable"))?;
        let system =
            crate::runtime::render_member_system(&pack, config, member, binding.model.as_str())
                .map_err(|_| invalid("Question-first member system prompt cannot be rendered"))?;
        let entries: i64 = tx.query_row(
            "SELECT COUNT(*) FROM history WHERE context_id=?",
            [nick.as_str()],
            |row| row.get(0),
        )?;
        let entries = u64::try_from(entries)
            .map_err(|_| invalid("Question-first history count is invalid"))?;
        // One provider message per retained history entry; 128 bytes covers
        // the actual nick/name and the estimator's sixteen-byte framing.
        let retained_history =
            bounds::history_bytes(tx, nick)?.saturating_add(entries.saturating_mul(128));
        let history = if fresh { 0 } else { retained_history };
        steps.push(Step {
            repair_extra: Some(2048),
            kind: WorkKind::Reply,
            target: nick.to_string(),
            alternatives: vec![],
            template: (system.len() as u64).max(bounds::template(&pack, "reply")?),
            schema: 0,
            data: history
                .saturating_add(content.len() as u64)
                .saturating_add(512),
            visible: constants::REPLY_VISIBLE_TOKENS,
            calls: 1,
            attempts: u32::from(constants::REPLY_ATTEMPTS),
        });
        future_history.insert(
            nick.clone(),
            // The native Debate planner reads the ordinary nick history even
            // for a fresh collection, so retain that monetary upper bound too.
            retained_history
                .saturating_add(content.len() as u64)
                .saturating_add(bounds::artifact(constants::REPLY_VISIBLE_TOKENS))
                .saturating_add(system.len() as u64)
                .saturating_add(512),
        );
    }
    // Repair/output ceilings are a price projection; ordinary dispatch still
    // validates each actual request against its real context window.
    let priced = bounds::price_projection(tx, collection_bindings, &steps)?;
    let collection = DebateEstimate {
        estimated_usd: priced.estimated_usd,
        reserved_usd: priced.reserved_usd(),
        remaining_usd: 0.,
        model_calls: priced.calls,
    };
    // A visible output is bounded in UTF-8 bytes by the same artifact contract
    // used by native mode pricing. Control characters maximize JSON escaping.
    let answer = "\u{0001}".repeat(
        usize::try_from(
            u64::from(constants::REPLY_VISIBLE_TOKENS) * bounds::OUTPUT_BYTES_PER_TOKEN,
        )
        .map_err(|_| invalid("Question-first answer bound is too large"))?,
    );
    let contest = match mode {
        parser::QuestionFirstMode::Debate => debate(
            tx,
            candidates,
            question,
            *rounds,
            &answer,
            &future_history,
            bindings,
            config,
            &pack,
        )?,
        parser::QuestionFirstMode::Grill => grill(
            tx, input, candidates, question, *rounds, &answer, bindings, config,
        )?,
    };
    let estimate = DebateEstimate {
        estimated_usd: collection.estimated_usd + contest.estimated_usd,
        reserved_usd: collection.reserved_usd + contest.reserved_usd,
        remaining_usd: 0.,
        model_calls: collection
            .model_calls
            .checked_add(contest.model_calls)
            .ok_or_else(|| invalid("Question-first call count overflow"))?,
    };
    if !estimate.estimated_usd.is_finite() || !estimate.reserved_usd.is_finite() {
        return Err(invalid("Question-first cost exceeds the supported range"));
    }
    Ok(Quote {
        estimate,
        collection,
        contest,
    })
}

fn model(
    tx: &Transaction<'_>,
    nick: &str,
    bindings: &BTreeMap<String, ExecutorBinding>,
) -> Result<FrozenModel> {
    let binding = bindings.get(nick).ok_or(StoreError::Domain(
        ErrorCode::MODEL_UNAVAILABLE,
        "Question-first model is unavailable",
    ))?;
    let (length, pricing, supported): (i64, String, String) = tx.query_row(
        "SELECT context_length,pricing_json,supported_params_json FROM catalog WHERE slug=?",
        [binding.model.as_str()],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    let context_tokens = u64::try_from(length)
        .ok()
        .filter(|length| *length > 0)
        .ok_or_else(|| invalid("Question-first model context length is invalid"))?;
    let pricing: serde_json::Value = serde_json::from_str(&pricing)?;
    let supported: Vec<String> = serde_json::from_str(&supported)?;
    let prices = squad_store::accounting::CatalogPrices::for_model(
        binding.model.as_str(),
        &pricing,
        &supported,
    )?;
    Ok(FrozenModel {
        nick: MemberNick::new(nick).ok(),
        resolved_slug: binding.model.to_string(),
        context_tokens,
        fixed_usd_per_call: prices.fixed,
        input_usd_per_million: prices.prompt * 1e6,
        output_usd_per_million: prices.completion * 1e6,
        reasoning_tokens: bounds::reasoning_budget(binding.effort),
        reasoning_effort: Some(binding.effort),
    })
}

#[allow(clippy::too_many_arguments)]
fn debate(
    tx: &Transaction<'_>,
    candidates: &[MemberNick],
    question: &str,
    rounds: u8,
    answer: &str,
    history: &BTreeMap<MemberNick, u64>,
    bindings: &BTreeMap<String, ExecutorBinding>,
    config: &SquadConfig,
    pack: &PromptPack,
) -> Result<DebateEstimate> {
    let fallbacks = config
        .judge
        .conflict_fallbacks
        .iter()
        .filter_map(|nick| model(tx, nick.as_str(), bindings).ok())
        .collect::<Vec<_>>();
    let default = model(tx, "judge", bindings)
        .ok()
        .or_else(|| fallbacks.first().cloned())
        .ok_or(StoreError::Domain(
            ErrorCode::MODEL_UNAVAILABLE,
            judge::NO_ELIGIBLE_JUDGE,
        ))?;
    let mut maximum_estimate = zero();
    let mut possible = false;
    for left in 0..candidates.len() {
        for right in left + 1..candidates.len() {
            let nicks = [candidates[left].clone(), candidates[right].clone()];
            let mut members = [
                model(tx, nicks[0].as_str(), bindings)?,
                model(tx, nicks[1].as_str(), bindings)?,
            ];
            let Ok((mut selected_judge, _)) = judge::select_model(&default, &fallbacks, &members)
            else {
                // An ineligible pair cannot dispatch a native contest. Other
                // pairs may still have the independent judge they require.
                continue;
            };
            // Only this discarded future-source projection bypasses context-fit
            // refusal; it never changes input prices or authorizes a request.
            for member in &mut members {
                member.context_tokens = u64::MAX;
            }
            selected_judge.context_tokens = u64::MAX;
            let mut plan = DebatePlan {
                preflight: DebatePreflight {
                    judge_only: false,
                    debate_id: ContestId::new(),
                    plan_id: PlanId::new(),
                    expires_at: chrono::Utc::now(),
                    estimate: zero(),
                    judge_model: Some(selected_judge.resolved_slug.clone()),
                    warning: None,
                    confirmation_required: false,
                    debaters: nicks.clone(),
                    rounds: u32::from(rounds),
                    // picks::pick converts QuestionFirst into a judged Debate.
                    judge_requested: true,
                    opening_round_required: false,
                },
                sources: FrozenSources {
                    topic_message_id: MessageId::new(),
                    topic: question.into(),
                    instruction: question.into(),
                    solutions: Some(nicks.clone().map(|nick| DebateSolution {
                        nick,
                        message_id: MessageId::new(),
                        text: answer.into(),
                    })),
                    cutoff: u64::MAX,
                },
                members,
                judge: Some(selected_judge),
                prompts: FrozenPrompts {
                    pack_version: pack.version().into(),
                    composition_hashes: pack
                        .composition_hashes()
                        .map_err(|_| invalid("Question-first debate prompts are unavailable"))?,
                    turn_words: config.prompts.limits.turn_words,
                    final_turn_words: config.prompts.limits.final_turn_words,
                },
                script_version: "debate-v1".into(),
                calls: vec![],
                prior_terminal: None,
            };
            let members = nicks.map(|nick| {
                history
                    .get(&nick)
                    .copied()
                    .unwrap_or(0)
                    .saturating_add((question.len() as u64).saturating_mul(2))
                    .saturating_add(4096)
            });
            preflight::freeze(
                &mut plan,
                ContextBounds {
                    members,
                    judge: (question.len() as u64).saturating_add(8192),
                },
                f64::MAX,
                0.,
                chrono::Utc::now(),
            )
            .map_err(|_| invalid("Question-first debate projection cannot be priced"))?;
            possible = true;
            maximum(&mut maximum_estimate, &plan.preflight.estimate);
        }
    }
    if !possible {
        return Err(StoreError::Domain(
            ErrorCode::MODEL_UNAVAILABLE,
            judge::NO_ELIGIBLE_JUDGE,
        ));
    }
    Ok(maximum_estimate)
}

#[allow(clippy::too_many_arguments)]
fn grill(
    tx: &Transaction<'_>,
    input: &UserMessageInput,
    candidates: &[MemberNick],
    question: &str,
    rounds: u8,
    answer: &str,
    bindings: &BTreeMap<String, ExecutorBinding>,
    config: &SquadConfig,
) -> Result<DebateEstimate> {
    let mut maximum_estimate = zero();
    for leader in candidates {
        tx.execute_batch("SAVEPOINT question_first_quote_projection")?;
        let projected = (|| {
            // Confirmation reprices while its own unstarted quote is active.
            // Ignore only such markers inside this discarded projection, never
            // an unrelated active native contest. Rollback restores the marker.
            tx.execute("UPDATE contests SET active=0 WHERE active=1 AND json_extract(pending_request_json,'$.questionFirstQuote')=1", [])?;
            // Context fit is unknown until the actual answer is selected. The
            // native builder prices this maximum-size answer in a rollback-only
            // catalog projection; actual admission still enforces real limits.
            for nick in candidates {
                let binding = bindings
                    .get(nick.as_str())
                    .ok_or_else(|| invalid("Question-first grill binding is unavailable"))?;
                tx.execute(
                    "UPDATE catalog SET context_length=? WHERE slug=?",
                    params![i64::MAX, binding.model.as_str()],
                )?;
            }
            let setup = GrillSetup {
                contest_id: ContestId::new(),
                leader: leader.clone(),
                grillers: candidates
                    .iter()
                    .filter(|nick| *nick != leader)
                    .cloned()
                    .collect(),
                source_message_id: MessageId::new(),
                initial_plan: answer.into(),
                focus: question.into(),
                total_rounds: u32::from(rounds),
            };
            let mut group = CommitGroup::speculative(tx)?;
            // Keep the synthetic message and event identities equal, as required
            // by UserMessage validation, without colliding with the restored input.
            let projection_id = EventId::new();
            let mut projection_input = input.clone();
            projection_input.message_id = projection_id
                .to_string()
                .parse()
                .map_err(|_| invalid("Invalid projection identity"))?;
            match super::grill::prepare(
                tx,
                &mut group,
                // A restored collection already committed the original input ID.
                // This discarded projection needs its own synthetic event identity.
                projection_id,
                projection_input,
                setup,
                bindings,
                i64::MAX,
                -1.,
                false,
                config,
                false,
            )? {
                RequestResult::PendingConfirmation {
                    preflight: PendingPreflight::Contest(plan),
                    ..
                } => Ok(plan.estimate),
                RequestResult::Rejected { error, .. } => Err(StoreError::Refusal(Box::new(error))),
                _ => Err(invalid(
                    "Question-first grill projection did not produce a quote",
                )),
            }
        })();
        let rollback = tx.execute_batch("ROLLBACK TO question_first_quote_projection");
        let release = tx.execute_batch("RELEASE question_first_quote_projection");
        rollback?;
        release?;
        maximum(&mut maximum_estimate, &projected?);
    }
    Ok(maximum_estimate)
}

fn all_free(tx: &Transaction<'_>, bindings: &BTreeMap<String, ExecutorBinding>) -> bool {
    !bindings.is_empty()
        && bindings.values().all(|binding| {
            let row: rusqlite::Result<(String, String)> = tx.query_row(
                "SELECT pricing_json,supported_params_json FROM catalog WHERE slug=?",
                [binding.model.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            );
            row.ok()
                .and_then(|(prices, supported)| {
                    let prices = serde_json::from_str::<serde_json::Value>(&prices).ok()?;
                    let supported = serde_json::from_str::<Vec<String>>(&supported).ok()?;
                    squad_store::accounting::CatalogPrices::for_model(
                        binding.model.as_str(),
                        &prices,
                        &supported,
                    )
                    .ok()
                })
                .is_some_and(|prices| {
                    prices.prompt == 0. && prices.completion == 0. && prices.fixed == 0.
                })
        })
}
