//! Transactional tournament admission, versioned state and accepted outcomes.
use super::{envelope, error};
use crate::prompts::PromptPack;
use rusqlite::{OptionalExtension, Transaction, params};
use squad_protocol::human_money::{self, Rounding};
use squad_protocol::*;
use squad_store::{Result, StoreError, commit::CommitGroup};
use std::collections::BTreeMap;
pub fn invalid() -> StoreError {
    StoreError::Domain(
        ErrorCode::INVALID_STATE_TRANSITION,
        "Invalid tournament transition",
    )
}
pub fn emit(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    contest: ContestId,
    payload: EnvelopePayload,
) -> Result<CommittedEnvelope> {
    let recipients = if let EnvelopePayload::TournamentResult(r) = &payload {
        vec![Recipient::Me, Recipient::Member(r.entrant.clone())]
    } else {
        vec![Recipient::Me]
    };
    let seq = group.push(tx, envelope(id, Actor::System, recipients, payload))?;
    squad_store::contests::associate(tx, contest, ContestKind::Tournament, seq)?;
    squad_store::events::at(tx, seq.get())
}
pub fn save(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    state: &TournamentState,
    expected: Option<u64>,
) -> Result<()> {
    state.validate().map_err(|_| invalid())?;
    if let Some(v) = expected {
        if tx.execute("UPDATE contests SET state_json=?,state_version=?,active=? WHERE contest_id=? AND kind='tournament' AND state_version=?",params![serde_json::to_string(state)?,i64::try_from(state.state_version).map_err(|_| squad_store::StoreError::Domain(ErrorCode::INVALID_REFERENCE, "Stored state version overflow"))?,!state.state.is_terminal(),state.contest_id.to_string(),v as i64])?!=1 {return Err(invalid());}
    } else {
        tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES (?,'tournament',(SELECT epoch FROM room_meta),?,?,1)",params![state.contest_id.to_string(),i64::try_from(state.state_version).map_err(|_| squad_store::StoreError::Domain(ErrorCode::INVALID_REFERENCE, "Stored state version overflow"))?,serde_json::to_string(state)?])?;
    }
    let e = emit(
        tx,
        group,
        id,
        state.contest_id,
        EnvelopePayload::TournamentState(state.clone()),
    )?;
    tx.execute(
        "UPDATE contests SET updated_seq=? WHERE contest_id=?",
        params![e.commit.seq.get(), state.contest_id.to_string()],
    )?;
    if state.state.is_terminal() {
        super::stop::release_terminal_plan(tx, state.contest_id)?;
        squad_store::history::release(tx, state.contest_id)?;
        tx.execute("UPDATE work SET held_by_contest_id=NULL,runnable=1 WHERE held_by_contest_id=? AND status='queued'",[state.contest_id.to_string()])?;
    }
    if state.state == TournamentStatus::Failed {
        super::tournament_recovery::offer(tx, group, id, state)?;
    }
    Ok(())
}

/// Frozen tournament steps. Round `r` has `k - r + 1` entrants answering from
/// their own history, the prompt and their earlier answers and results, then one
/// blind judge call over every answer; each logical round may be replayed once.
pub fn steps(
    pack: &PromptPack,
    entrants: &[MemberNick],
    prompt: &str,
    history: u64,
) -> Result<Vec<super::bounds::Step>> {
    steps_with_limit(
        pack,
        entrants,
        prompt,
        history,
        constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS,
        true,
    )
}
fn steps_with_limit(
    pack: &PromptPack,
    entrants: &[MemberNick],
    prompt: &str,
    history: u64,
    visible: u32,
    replays: bool,
) -> Result<Vec<super::bounds::Step>> {
    use super::bounds::{Step, artifact, json_text, raw_templates, schema_bytes, template};
    let k = u32::try_from(entrants.len()).map_err(|_| invalid())?;
    let reply = visible;
    let judge = constants::FINAL_JUDGE_VISIBLE_TOKENS;
    let prompt = json_text(prompt).saturating_add(512);
    let entry = template(pack, "tournament.entry")?;
    let judge_template = raw_templates(pack, &["judge.system", "tournament.judge"])?;
    let judge_schema = schema_bytes(validation::schema::<TournamentJudgeResponse>());
    let result_frame = pack
        .template("tournament.result")
        .map_err(|_| invalid())?
        .len() as u64;
    let result_frame = result_frame.saturating_add(512);
    let mut out = vec![];
    for round in 1..k {
        let remaining = k - round + 1;
        out.push(Step {
            repair_extra: None,
            kind: WorkKind::Reply,
            target: entrants[0].to_string(),
            alternatives: entrants[1..].iter().map(ToString::to_string).collect(),
            template: entry,
            schema: 0,
            // Setup history and the final user task both carry the original question.
            // Saturating bounds deliberately overprice unrepresentable histories;
            // bounds::price then returns a context/budget refusal.
            data: history
                .saturating_add(prompt.saturating_mul(2))
                .saturating_add(
                    (u64::from(round - 1) * if replays { 2 } else { 1 } + u64::from(replays))
                        .saturating_mul(artifact(reply)),
                )
                .saturating_add(if round > 1 {
                    result_frame.saturating_add(1024)
                } else {
                    0
                }),
            visible: reply,
            calls: remaining,
            attempts: 4,
        });
        out.push(Step {
            repair_extra: Some(raw_templates(pack, &["tournament.repair"])?.saturating_add(1025)),
            kind: WorkKind::JudgeTournament,
            target: "judge".into(),
            alternatives: vec![],
            template: judge_template,
            schema: judge_schema,
            data: prompt.saturating_add(u64::from(remaining).saturating_mul(artifact(reply))),
            visible: judge,
            calls: 1,
            attempts: 6,
        });
    }
    Ok(out)
}
/// Compose exactly the steps used for pricing and alternative admission.
pub fn planned_steps(
    pack: &PromptPack,
    entrants: &[MemberNick],
    prompt: &str,
    history: u64,
    jury: TournamentJury,
) -> Result<Vec<super::bounds::Step>> {
    planned_steps_with_limit(
        pack,
        entrants,
        prompt,
        history,
        jury,
        constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS,
    )
}
pub(super) fn planned_steps_with_limit(
    pack: &PromptPack,
    entrants: &[MemberNick],
    prompt: &str,
    history: u64,
    jury: TournamentJury,
    visible: u32,
) -> Result<Vec<super::bounds::Step>> {
    let mut planned = steps_with_limit(
        pack,
        entrants,
        prompt,
        history,
        visible,
        jury == TournamentJury::Judge,
    )?;
    if jury == TournamentJury::Peers {
        for step in planned.iter_mut().filter(|s| s.kind == WorkKind::Reply) {
            step.attempts = 2;
            // The capability retains only the immediately preceding own result;
            // that entry can receive k-1 voter outputs plus an optional judge output.
            if step.data
                > history
                    .saturating_add(super::bounds::json_text(prompt).saturating_mul(2))
                    .saturating_add(1024)
            {
                // Base steps already allow one 1024-byte critique. Replace
                // that with k critiques (k-1 voters and a possible judge),
                // each with up to 64 bytes of labels/separators.
                step.data = step.data.saturating_add(
                    (entrants.len() as u64)
                        .saturating_sub(1)
                        .saturating_mul(1088)
                        .saturating_add(64),
                );
            }
        }
        for step in planned
            .iter_mut()
            .filter(|s| s.kind == WorkKind::JudgeTournament)
        {
            step.attempts = 3;
        }
        let votes = planned
            .iter()
            .filter(|s| s.kind == WorkKind::JudgeTournament)
            .cloned()
            .collect::<Vec<_>>();
        let first_vote_data = votes.first().map_or(0, |s| s.data);
        for vote in votes {
            for voter in entrants {
                let mut v = vote.clone();
                v.target = voter.to_string();
                v.calls = 1;
                v.attempts = 3;
                if vote.data == first_vote_data {
                    v.data = v.data.saturating_sub(super::bounds::artifact(visible));
                }
                v.template = v.template.saturating_add(
                    pack.template("tournament.voter")
                        .map_err(|_| invalid())?
                        .len() as u64,
                );
                planned.push(v);
            }
        }
    }
    Ok(planned)
}
pub(super) fn requires_confirmation(
    worst_case: f64,
    threshold: f64,
    entry_ceiling_requested: bool,
) -> bool {
    worst_case > threshold || entry_ceiling_requested
}

#[allow(clippy::too_many_arguments)]
pub fn prepare(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    input: UserMessageInput,
    conversation: &parser::ConversationalInput,
    entrants: &[MemberNick],
    prompt: &str,
    bindings: &BTreeMap<String, ExecutorBinding>,
    max: i64,
    threshold: f64,
    config: Option<&SquadConfig>,
    preconfirmed: bool,
    fresh: bool,
    quoted_contest: Option<ContestId>,
) -> Result<RequestResult> {
    let active: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM contests WHERE active=1)",
        [],
        |r| r.get(0),
    )?;
    if active {
        return Err(StoreError::Domain(
            ErrorCode::CONTEST_BUSY,
            "A contest is already running",
        ));
    }
    let tokens = parser::lexer::tokenize(&conversation.raw).map_err(|_| invalid())?;
    let default_field = parser::uses_default_tournament_field(&conversation.raw);
    let available = config.filter(|_| default_field).map(|config| {
        config
            .agents
            .iter()
            .filter(|agent| bindings.contains_key(agent.nick.as_str()))
            .map(|agent| agent.nick.clone())
            .collect::<Vec<_>>()
    });
    let default_members = available.as_deref().unwrap_or(entrants);
    let entrants = if default_field {
        &default_members[..default_members
            .len()
            .min(constants::DEFAULT_TOURNAMENT_FIELD_SIZE)]
    } else {
        entrants
    };
    if entrants.len() < 2 || !validation::unique(entrants) {
        return Err(StoreError::DomainOwned(
            ErrorCode::TOURNAMENT_ENTRANTS_REQUIRED,
            format!(
                "Tournament requires at least 2 distinct entrants; {} selected. Add entrants or choose different models; cancel to keep your draft.",
                entrants.len()
            ),
        ));
    }
    super::variables::apply(tx, group, id, &conversation.variable_updates)?;
    let jury = if tokens
        .iter()
        .any(|t| matches!(&t.kind, parser::lexer::TokenKind::Mention(n) if n == "judge"))
    {
        TournamentJury::Judge
    } else {
        TournamentJury::Peers
    };
    let judge = bindings.get("judge");
    if jury == TournamentJury::Judge && judge.is_none() {
        return Err(StoreError::Domain(
            ErrorCode::MODEL_UNAVAILABLE,
            "No judge is available. Choose a judge in /models, or run with participants judging.",
        ));
    }
    let missing = entrants
        .iter()
        .filter(|n| !bindings.contains_key(n.as_str()))
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(StoreError::DomainOwned(
            ErrorCode::MODEL_UNAVAILABLE,
            format!(
                "{} of {} entrants are unavailable: {}. Choose available models in /models, or cancel and keep your draft.",
                missing.len(),
                entrants.len(),
                missing.join(", ")
            ),
        ));
    }
    let entry_tokens = input
        .tournament_entry_tokens
        .unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS);
    if !(256..=constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS).contains(&entry_tokens) {
        return Err(StoreError::Domain(
            ErrorCode::CONFIG_INVALID,
            "Tournament entry tokens must be between 256 and 8192. Retry with a ceiling in that range, or cancel.",
        ));
    }
    let contest = quoted_contest.unwrap_or_default();
    let setup = TournamentSetup {
        entry_tokens: Some(entry_tokens),
        jury,
        contest_id: contest,
        prompt_message_id: input.message_id,
        prompt: prompt.into(),
        entrants: entrants.to_vec(),
        judge_model: judge.map_or_else(String::new, |judge| judge.model.to_string()),
        total_rounds: entrants.len() as u32 - 1,
    };
    let state = TournamentState {
        contest_id: contest,
        state: TournamentStatus::Preflight,
        state_version: 0,
        round: 1,
        replay: 0,
        survivors: entrants.to_vec(),
        eliminated: vec![],
        terminal_reason: None,
    };
    save(tx, group, id, &state, None)?;
    if fresh {
        super::fresh::mark(tx, contest)?;
    }
    squad_store::contest_steps::private_map(
        tx,
        contest,
        "tournament.setup",
        &serde_json::to_value(&setup)?,
    )?;
    squad_store::contest_steps::private_map(
        tx,
        contest,
        "tournament.bindings",
        &serde_json::to_value(bindings)?,
    )?;
    if let Some(config) = config {
        let pack = PromptPack::from_override_dir(config.prompts.directory.as_deref())
            .map_err(|_| invalid())?;
        squad_store::contest_steps::private_map(
            tx,
            contest,
            "tournament.prompts",
            &serde_json::to_value(&pack)?,
        )?;
        let roster = serde_json::json!(
            config
                .agents
                .iter()
                .map(|a| a.nick.as_str())
                .collect::<Vec<_>>()
        );
        let mut systems = serde_json::Map::new();
        for n in entrants {
            let agent = config
                .agents
                .iter()
                .find(|a| &a.nick == n)
                .ok_or_else(invalid)?;
            let inputs = crate::prompts::Inputs::from([
                ("nick".into(), serde_json::json!(n)),
                (
                    "model_slug".into(),
                    serde_json::json!(bindings[n.as_str()].model),
                ),
                ("member_nicks_json".into(), roster.clone()),
                ("user_name_json".into(), serde_json::json!(config.user.name)),
                ("persona_json".into(), serde_json::json!(agent.persona)),
                (
                    "room_word_limit".into(),
                    serde_json::json!(config.prompts.limits.room_words),
                ),
            ]);
            systems.insert(
                n.to_string(),
                serde_json::json!(
                    pack.render_template("room.system", &inputs)
                        .map_err(|_| invalid())?
                ),
            );
        }
        let mut instructions = serde_json::Map::new();
        for round in 1..=setup.total_rounds {
            let mut s = state.clone();
            s.round = round;
            s.survivors.truncate(entrants.len() + 1 - round as usize);
            let inputs = pack.tournament_entry_values(&s, config.prompts.limits.room_words as u16);
            instructions.insert(
                round.to_string(),
                serde_json::json!(format!(
                    "{}\n\nOriginal question:\n{}",
                    pack.render_template("tournament.entrant", &inputs)
                        .map_err(|_| invalid())?,
                    setup.prompt
                )),
            );
        }
        squad_store::contest_steps::private_map(
            tx,
            contest,
            "tournament.member_prompts",
            &serde_json::json!({"systems":systems,"instructions":instructions}),
        )?;
    }
    let mut tokens = Vec::new();
    if let Some(c) = config {
        for a in &c.agents {
            tokens.extend([a.nick.to_string(), a.model.clone(), a.persona.clone()]);
        }
    }
    for binding in bindings.values() {
        tokens.push(binding.model.to_string());
    }
    for token in tokens.clone() {
        tokens.extend(
            token
                .split(['/', '-', '_', '.', ':'])
                .filter(|p| !p.is_empty())
                .map(str::to_owned),
        );
    }
    squad_store::contest_steps::private_map(
        tx,
        contest,
        "tournament.identities",
        &serde_json::json!({"tokens":tokens}),
    )?;
    let (mut normal, mut reserved) = if setup.jury == TournamentJury::Peers {
        super::tournament_jury::call_counts(entrants.len() as u32)
    } else {
        crate::orchestrator::tournament::call_counts(entrants.len() as u32)
    };
    let honorary_calls =
        u32::from(jury == TournamentJury::Peers && judge.is_some()) * setup.total_rounds;
    if jury == TournamentJury::Peers {
        normal -= setup.total_rounds;
        if judge.is_none() {
            reserved -= setup.total_rounds * 3;
        }
    }
    let pack = PromptPack::from_override_dir(config.and_then(|c| c.prompts.directory.as_deref()))
        .map_err(|_| invalid())?;
    if setup.jury == TournamentJury::Peers {
        squad_store::contest_steps::private_map(
            tx,
            contest,
            "tournament.voter",
            &serde_json::json!({"prompt":pack.template("tournament.voter").map_err(|_|invalid())?}),
        )?;
    }
    // Freeze ordinary history at admission. Earlier in-flight replies can still
    // finish in the room, but cannot silently enlarge a quoted contest input.
    let history_through: i64 =
        tx.query_row("SELECT COALESCE(MAX(pos),0) FROM history", [], |r| r.get(0))?;
    squad_store::contest_steps::private_map(
        tx,
        contest,
        "tournament.history",
        &serde_json::json!({"through":history_through}),
    )?;
    let mut history = 0_u64;
    for n in entrants {
        // ScopedReaders drops attributed tournament projections from older
        // contests. Anonymous and ordinary rows remain, with framing included.
        let bytes: i64 = tx.query_row("SELECT COALESCE(SUM(length(CAST(content AS BLOB))+80),0) FROM history WHERE context_id=? AND excluded=0 AND COALESCE(json_extract(meta,'$.projectionKey'),'') NOT GLOB 'tournament.*'", [n.as_str()], |r| r.get(0))?;
        history = history.max(bytes as u64);
    }
    let frozen: Option<String> = tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.member_prompts'", [contest.to_string()], |r| r.get(0)).optional()?;
    let system_extra = frozen
        .as_deref()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
        .and_then(|v| {
            v["systems"].as_object().map(|systems| {
                systems
                    .values()
                    .filter_map(|v| v.as_str())
                    .map(str::len)
                    .max()
                    .unwrap_or(0)
            })
        })
        .unwrap_or(0)
        .saturating_sub(pack.template("room.system").map_err(|_| invalid())?.len())
        as u64;
    let blind_prompt = crate::orchestrator::tournament::redact(setup.prompt.as_str(), &tokens);
    let blind_extra = super::bounds::json_text(&blind_prompt)
        .saturating_sub(super::bounds::json_text(setup.prompt.as_str()));
    let plan_for = |roster: &[MemberNick], visible: u32| -> Result<Vec<super::bounds::Step>> {
        let mut steps = planned_steps_with_limit(
            &pack,
            roster,
            setup.prompt.as_str(),
            history,
            setup.jury,
            visible,
        )?;
        if judge.is_none() {
            steps.retain(|step| step.target != "judge");
        }
        for step in &mut steps {
            step.data = step.data.saturating_add(if step.kind == WorkKind::Reply {
                system_extra
            } else {
                blind_extra
            });
        }
        Ok(steps)
    };
    let planned = plan_for(entrants, entry_tokens)?;
    // Entries use each entrant's frozen effort. JudgeTournament already prices
    // high reasoning for both peer ballots and the separate fallback judge.
    let priced = match super::bounds::price(tx, bindings, &planned) {
        Ok(priced) => priced,
        Err(StoreError::Refusal(mut error)) => {
            // Removing all members whose work cannot fit is a real alternative
            // only if the remaining roster, judge and daily budget all admit.
            let failures =
                &error.recovery.as_ref().expect("context choices").details["contextFailures"];
            let survivors = entrants
                .iter()
                .filter(|n| {
                    !failures
                        .as_array()
                        .expect("failures")
                        .iter()
                        .any(|f| f["member"].as_str() == Some(n.as_str()))
                })
                .cloned()
                .collect::<Vec<_>>();
            if survivors.len() >= 2 && survivors.len() < entrants.len() {
                let alternate = plan_for(&survivors, entry_tokens)?;
                if let Ok(priced) = super::bounds::price(tx, bindings, &alternate) {
                    let forecast = super::expected_cost::expected(tx, bindings, &alternate)?;
                    let reserve = squad_store::accounting::reservation_micros(forecast * 1.5)
                        .map_err(|_| invalid())?
                        .max(priced.shares.values().copied().max().unwrap_or(0))
                        .min(priced.reserved_micros);
                    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
                    if squad_store::accounting::admit(tx, &day, reserve, max).is_ok() {
                        let draft = recovery_draft(&survivors, setup.jury, setup.prompt.as_str());
                        let recovery = error.recovery.as_mut().expect("context choices");
                        recovery.options[0].selected = false;
                        recovery.options[0].key = "2".into();
                        recovery.options.insert(
                            0,
                            RecoveryOption {
                                entry_tokens: Some(entry_tokens),
                                key: "1".into(),
                                label: format!(
                                    "Run with {} fitting entrants (forecast {}, reserve {})",
                                    survivors.len(),
                                    human_money::usd(forecast, Rounding::Nearest),
                                    human_money::micros(reserve, Rounding::Up)
                                ),
                                selected: true,
                                action: RecoveryAction::Submit,
                                draft: Some(draft),
                            },
                        );
                    }
                }
            }
            // Find the largest whole 256-token entry allowance which admits
            // every entrant, every round and the actual rolling reservation.
            for shorter in (1..entry_tokens.div_ceil(256)).rev().map(|n| n * 256) {
                let alternate = plan_for(entrants, shorter)?;
                if let Ok(priced) = super::bounds::price(tx, bindings, &alternate) {
                    let forecast = super::expected_cost::expected(tx, bindings, &alternate)?;
                    let reserve = squad_store::accounting::reservation_micros(forecast * 1.5)
                        .map_err(|_| invalid())?
                        .max(priced.shares.values().copied().max().unwrap_or(0))
                        .min(priced.reserved_micros);
                    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
                    if squad_store::accounting::admit(tx, &day, reserve, max).is_ok() {
                        let recovery = error.recovery.as_mut().expect("context choices");
                        let index = recovery
                            .options
                            .iter()
                            .position(|o| o.action == RecoveryAction::Models)
                            .unwrap_or(0);
                        recovery.options.insert(index, RecoveryOption { entry_tokens: Some(shorter), key: String::new(), label: format!("Shorter plans for all {} entrants ({} tokens, about {} words; forecast {})", entrants.len(), shorter, shorter / 2, human_money::usd(forecast, Rounding::Nearest)), selected: false, action: RecoveryAction::Submit, draft: Some(conversation.raw.clone()) });
                        recovery.details["shorterEntryTokens"] = shorter.into();
                        break;
                    }
                }
            }
            let recovery = error.recovery.as_mut().expect("context choices");
            for (i, option) in recovery.options.iter_mut().enumerate() {
                option.selected = i == 0;
                if option.action != RecoveryAction::Cancel {
                    option.key = (i + 1).to_string();
                }
            }
            return Err(StoreError::Refusal(error));
        }
        Err(other) => return Err(other),
    };
    let mut expected_steps = Vec::new();
    let mut estimated = 0.;
    for step in &planned {
        let cost = super::expected_cost::expected(tx, bindings, std::slice::from_ref(step))?;
        estimated += cost;
        expected_steps
            .push(serde_json::json!({"kind":step.kind,"calls":step.calls,"expectedUsd":cost}));
    }
    // Fund a buffered forecast, never less than the largest frozen attempt.
    // Dispatch tops this pool up atomically before every bounded provider call.
    let reserve_micros = squad_store::accounting::reservation_micros(estimated * 1.5)
        .map_err(|_| invalid())?
        .max(priced.shares.values().copied().max().unwrap_or(0))
        .min(priced.reserved_micros);
    let reserve = reserve_micros as f64 / 1e6;
    let worst_case = priced.reserved_usd();
    // The default-field picker requests a review even for a zero-cost field.
    // That display-only review is distinct from an adjusted entry ceiling.
    let free_field_review = default_field
        && worst_case == 0.0
        && input.tournament_entry_tokens == Some(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS);
    let confirmation_required = requires_confirmation(
        worst_case,
        threshold,
        input.tournament_entry_tokens.is_some() && !free_field_review,
    );
    let needs_review = confirmation_required || free_field_review;
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let used = squad_store::accounting::daily(tx, &day)?;
    let plan = TournamentPreflight {
        base: ContestPreflight {
            contest_id: contest,
            kind: ContestKind::Tournament,
            plan_id: PlanId::new(),
            expires_at: group.accepted_at
                + chrono::Duration::milliseconds(
                    squad_protocol::constants::PREFLIGHT_EXPIRY_MS as i64,
                ),
            estimate: DebateEstimate {
                estimated_usd: estimated,
                reserved_usd: reserve,
                remaining_usd: (max.saturating_sub(used.spent_micros).saturating_sub(used.reserved_micros)).max(0) as f64 / 1e6,
                model_calls: normal,
            },
            participants: entrants.to_vec(),
            confirmation_required,
            warning: Some(Text::new("Expected cost is a forecast. Reservations grow before bounded calls; the tournament can stop at the daily cap. Room history is frozen when you submit the brief.").expect("static warning")),
            settings: {
                let mut settings = priced.settings();
                settings["guidedChain"] = serde_json::to_value(super::guided_chain::forecast(tx,bindings,&pack,entrants,prompt,entry_tokens,&planned,(max.saturating_sub(used.spent_micros).saturating_sub(used.reserved_micros)).max(0) as f64/1e6,config)?)?;
                settings["expectedSteps"] = expected_steps.into();
                settings["worstCaseUsd"] = worst_case.into();
                settings["firstPassUpperBoundUsd"] = priced.estimated_usd.into();
                settings["rollingReservation"] = true.into();
                settings["estimateMethod"] = "roster-weighted first attempts; quarter-bound cold tokens; last 32 completed calls per model/kind with three prior observations".into();
                settings["reservedCalls"] = reserved.into();
                settings["jury"] = serde_json::to_value(setup.jury)?;
                if default_field {
                    settings["defaultField"] = serde_json::json!({
                        "selected": entrants.len(),
                        "available": default_members.len(),
                    });
                }
                if setup.jury == TournamentJury::Peers {
                    settings["honoraryJudgeCalls"] = honorary_calls.into();
                    settings["honoraryJudgeReservedCalls"] = (honorary_calls * 3).into();
                    settings["votingCalls"] = (entrants.len() * (entrants.len() - 1)).into();
                }
                settings["replays"] = if setup.jury == TournamentJury::Peers {
                    0.into()
                } else {
                    1.into()
                };
                settings["entryVisibleTokens"] = entry_tokens.into();
                settings["entryAttempts"] = 2.into();
                settings["judgeAttempts"] = 3.into();
                settings
            },
        },
        total_rounds: setup.total_rounds,
        entry_attempts: 2,
        judge_attempts: 3,
        replays: if setup.jury == TournamentJury::Peers {
            0
        } else {
            1
        },
    };
    tx.execute("UPDATE contests SET plan_id=?,plan_json=?,pending_request_json=?,expires_at=? WHERE contest_id=?",params![plan.base.plan_id.to_string(),serde_json::to_string(&plan)?,serde_json::json!({"input":input,"admissionMaxMicros":max,"confirmation":if preconfirmed {Confirmation::Preconfirmed}else if needs_review {Confirmation::Explicit}else{Confirmation::Automatic}}).to_string(),plan.base.expires_at.to_rfc3339(),contest.to_string()])?;
    let e = emit(
        tx,
        group,
        id,
        contest,
        EnvelopePayload::TournamentPreflight(plan.clone()),
    )?;
    // A request the daily cap cannot cover is refused outright: the error rolls
    // the whole admission back, so no FAILED contest card is ever created.
    if let Err(failure) = squad_store::accounting::admit(tx, &day, reserve_micros, max) {
        return Err(match failure {
            StoreError::Domain(ErrorCode::DAILY_MAX_REACHED, _)
            | StoreError::DomainOwned(ErrorCode::DAILY_MAX_REACHED, _) => StoreError::DomainOwned(
                ErrorCode::DAILY_MAX_REACHED,
                squad_store::accounting::preview_refusal_with_held(
                    estimated,
                    reserve_micros,
                    max,
                    used.spent_micros,
                    used.reserved_micros,
                ),
            ),
            other => other,
        });
    }
    if needs_review && !preconfirmed {
        return Ok(RequestResult::PendingConfirmation {
            request_id: id,
            preflight: PendingPreflight::Contest(plan.base),
            cursor: e.commit.seq,
        });
    }
    resolve(tx, group, id, contest, plan.base.plan_id, false, max)
}

enum PreflightDecision {
    Confirm,
    Cancel,
    Expire,
}

pub(crate) fn expire(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    contest: ContestId,
    plan_id: PlanId,
) -> Result<RequestResult> {
    resolve_preflight(
        tx,
        group,
        id,
        contest,
        plan_id,
        PreflightDecision::Expire,
        0,
    )
}

pub fn resolve(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    contest: ContestId,
    plan_id: PlanId,
    cancel: bool,
    current_max: i64,
) -> Result<RequestResult> {
    let decision = if cancel {
        PreflightDecision::Cancel
    } else {
        PreflightDecision::Confirm
    };
    resolve_preflight(tx, group, id, contest, plan_id, decision, current_max)
}

fn resolve_preflight(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    contest: ContestId,
    plan_id: PlanId,
    decision: PreflightDecision,
    current_max: i64,
) -> Result<RequestResult> {
    let mut state = squad_store::tournaments::state(tx, contest)?;
    let raw: String = tx.query_row(
        "SELECT plan_json FROM contests WHERE contest_id=?",
        [contest.to_string()],
        |r| r.get(0),
    )?;
    let plan: TournamentPreflight = serde_json::from_str(&raw)?;
    if state.state != TournamentStatus::Preflight || plan_id != plan.base.plan_id {
        return Err(invalid());
    }
    let status = if plan.base.expires_at <= group.accepted_at {
        PreflightStatus::Expired
    } else {
        match decision {
            PreflightDecision::Confirm => PreflightStatus::Confirmed,
            PreflightDecision::Cancel => PreflightStatus::Cancelled,
            PreflightDecision::Expire => return Err(invalid()),
        }
    };
    let raw: String = tx.query_row(
        "SELECT pending_request_json FROM contests WHERE contest_id=?",
        [contest.to_string()],
        |r| r.get(0),
    )?;
    let pending: serde_json::Value = serde_json::from_str(&raw)?;
    let confirmation: Confirmation = serde_json::from_value(pending["confirmation"].clone())?;
    if status == PreflightStatus::Confirmed {
        let max = pending["admissionMaxMicros"]
            .as_i64()
            .ok_or_else(invalid)?
            .min(current_max);
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        let approved_cap = if confirmation == Confirmation::Explicit {
            let whole_run = plan.base.settings["worstCaseUsd"]
                .as_f64()
                .ok_or_else(invalid)?;
            let whole_run =
                squad_store::accounting::reported_micros(whole_run).map_err(|_| invalid())?;
            Some(
                plan.base.settings["remainingBudgetCapMicros"]
                    .as_i64()
                    .map_or(whole_run, |cap| cap.min(whole_run)),
            )
        } else {
            None
        };
        // A rolling quote approves a whole-run ceiling, while the displayed
        // initial pool is drawn against today's limit and can grow only within
        // both the cap and the available daily headroom.
        let reserved_micros =
            squad_store::accounting::reservation_micros(plan.base.estimate.reserved_usd)
                .map_err(|_| invalid())?;
        if let Err(failure) = squad_store::accounting::reserve(
            tx,
            &format!("plan:{plan_id}"),
            None,
            &day,
            reserved_micros,
            max,
        ) {
            let (code, message) = match failure {
                StoreError::Domain(code, message) => (code, message.to_owned()),
                StoreError::DomainOwned(code, message) => (code, message),
                other => return Err(other),
            };
            let message = if code == ErrorCode::DAILY_MAX_REACHED {
                squad_store::accounting::preview_refusal_with_held(
                    plan.base.estimate.estimated_usd,
                    reserved_micros,
                    max,
                    squad_store::accounting::daily(tx, &day)?.spent_micros,
                    squad_store::accounting::daily(tx, &day)?.reserved_micros,
                )
            } else {
                message
            };
            let old = state.state_version;
            state.state_version = state.state_version.saturating_add(1);
            state.state = TournamentStatus::Failed;
            state.terminal_reason = Some(message.clone());
            save(tx, group, id, &state, Some(old))?;
            let mut failure = error(code, message);
            failure.contest_id = Some(contest);
            emit(
                tx,
                group,
                id,
                contest,
                EnvelopePayload::ContestPreflightResult(ContestPreflightResult {
                    contest_id: contest,
                    plan_id,
                    status: PreflightStatus::Rejected,
                    confirmation: None,
                    error: Some(failure.clone()),
                }),
            )?;
            return Ok(RequestResult::Rejected {
                request_id: id,
                error: failure,
            });
        }
        if let Some(cap) = approved_cap {
            tx.execute(
                "UPDATE contests SET plan_json=json_set(plan_json,
                    '$.base.settings.remainingBudgetCapMicros',?1,
                    '$.base.estimate.reservedUsd',?2)
                 WHERE contest_id=?3 AND plan_id=?4",
                params![
                    cap,
                    cap as f64 / 1e6,
                    contest.to_string(),
                    plan_id.to_string()
                ],
            )?;
        }
    }
    let confirmed = status == PreflightStatus::Confirmed;
    let terminal_reason = match status {
        PreflightStatus::Expired => Some("expired"),
        PreflightStatus::Cancelled => Some("cancelled"),
        _ => None,
    };
    emit(
        tx,
        group,
        id,
        contest,
        EnvelopePayload::ContestPreflightResult(ContestPreflightResult {
            contest_id: contest,
            plan_id,
            confirmation: confirmed.then_some(confirmation),
            status,
            error: None,
        }),
    )?;
    let old = state.state_version;
    state.state_version = state.state_version.saturating_add(1);
    if let Some(reason) = terminal_reason {
        state.state = TournamentStatus::Stopped;
        state.terminal_reason = Some(reason.into());
    } else {
        let v = pending;
        tx.execute(
            "UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",
            params![
                contest.to_string(),
                plan_id.to_string(),
                format!("plan:{plan_id}")
            ],
        )?;
        state.state = TournamentStatus::WaitingForEntrants;
        let setup = squad_store::tournaments::setup(tx, contest)?;
        let mut input: UserMessageInput = serde_json::from_value(v["input"].clone())?;
        input.quote = None;
        let mut user = envelope(
            id,
            Actor::Me,
            vec![Recipient::Me],
            EnvelopePayload::UserMessage(UserMessage {
                input: input.clone(),
                body: setup.prompt.clone(),
                resolved_quotes: vec![],
                debate_id: None,
                case_id: None,
                contest_id: Some(contest),
            }),
        );
        user.base.id = EventId::from_str(&input.message_id.to_string()).map_err(|_| invalid())?;
        let seq = group.push(tx, user)?;
        squad_store::contests::associate(tx, contest, ContestKind::Tournament, seq)?;
        let e = emit(
            tx,
            group,
            id,
            contest,
            EnvelopePayload::TournamentSetup(setup.clone()),
        )?;
        for n in setup.entrants {
            squad_store::history::project(
                tx,
                &squad_store::history::attributed(
                    &e,
                    super::fresh::context(tx, contest, &n)?,
                    "tournament.setup",
                    HistoryRole::User,
                    Some("squad".into()),
                    setup.prompt.clone(),
                )?,
            )?;
        }
    }
    save(tx, group, id, &state, Some(old))?;
    Ok(group.accepted(id))
}
use std::str::FromStr;
/// Accepting a ranking, own results, one elimination and a possible champion
/// is one writer transaction. The unique round row is the duplicate gate.
pub fn accept(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    work: &Work,
    judgment: &TournamentJudgment,
    _pack: &PromptPack,
) -> Result<()> {
    let frozen:String=tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.prompts'",[judgment.contest_id.to_string()],|r|r.get(0))?;
    let frozen: PromptPack = serde_json::from_str(&frozen)?;
    let pack = &frozen;
    if squad_store::tournaments::setup(tx, judgment.contest_id)?.jury == TournamentJury::Peers {
        return super::tournament_jury::accept(tx, group, id, work, judgment, pack)
            .inspect_err(|e| tracing::error!(error=?e,"Peer ballot commit failed"));
    }
    let mut state = squad_store::tournaments::validate_execution(tx, work)?;
    if judgment.contest_id != state.contest_id
        || judgment.round != state.round
        || judgment.replay != state.replay
        || Some(judgment.case_id) != work.case_id
    {
        return Err(invalid());
    }
    let ranking = squad_store::tournaments::decode(tx, work, &judgment.response)?;
    crate::orchestrator::tournament::step(tx, group, id, &state, ContestMove::Tally)?;
    finish(tx, group, id, work, judgment, &ranking, pack, &mut state)
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn finish(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    work: &Work,
    judgment: &TournamentJudgment,
    ranking: &TournamentRanking,
    pack: &PromptPack,
    state: &mut TournamentState,
) -> Result<()> {
    let e = emit(
        tx,
        group,
        id,
        state.contest_id,
        EnvelopePayload::TournamentRanking(ranking.clone()),
    )?;
    if tx.execute("UPDATE tournament_rounds SET ranking_event_seq=? WHERE contest_id=? AND round=? AND replay=? AND ranking_event_seq IS NULL AND judge_work_id=?",params![e.commit.seq.get(),state.contest_id.to_string(),state.round,state.replay,work.work_id.to_string()])?!=1{return Err(invalid());}
    let running: bool = tx.query_row(
        "SELECT status='running' FROM work WHERE work_id=?",
        [work.work_id.to_string()],
        |r| r.get(0),
    )?;
    if ranking.peer.is_none() || running {
        squad_store::work::finish(tx, work.work_id, WorkStatus::Completed, e.commit.seq)?;
        squad_store::cases::seal(tx, judgment.case_id, e.commit.seq)?;
    }
    let old = state.state_version;
    state.state = TournamentStatus::Eliminating;
    state.state_version = state.state_version.saturating_add(1);
    save(tx, group, id, state, Some(old))?;
    let entries =
        squad_store::tournaments::entries(tx, state.contest_id, state.round, state.replay)?;
    for row in &ranking.ranking {
        let result = TournamentResult {
            contest_id: state.contest_id,
            round: state.round,
            entrant: row.nick.clone(),
            rank: row.rank,
            remaining_before: ranking.ranking.len() as u32,
            score: row.score,
            critique: row.critique.clone(),
            survived: row.rank < ranking.ranking.len() as u32,
        };
        let e = emit(
            tx,
            group,
            id,
            state.contest_id,
            EnvelopePayload::TournamentResult(result.clone()),
        )?;
        let entry = entries
            .iter()
            .find(|(_, e)| e.entrant == row.nick)
            .ok_or_else(invalid)?;
        tx.execute(
            "INSERT INTO tournament_results VALUES (?,?,?,?,?,?,?,?,?)",
            params![
                state.contest_id.to_string(),
                state.round,
                row.nick.as_str(),
                entry.0.get(),
                e.commit.seq.get(),
                row.rank,
                row.score,
                row.critique,
                !result.survived
            ],
        )?;
        // Only this entrant's result notice enters its capability.
        let content = if let Some(score) = ranking
            .peer
            .as_ref()
            .and_then(|p| p.scores.iter().find(|s| s.entrant == row.nick))
        {
            pack.tournament_peer_result(&result, score.score)
        } else {
            pack.tournament_result(&result)
        }
        .map_err(|_| invalid())?;
        squad_store::history::project(
            tx,
            &squad_store::history::attributed(
                &e,
                super::fresh::context(tx, state.contest_id, &row.nick)?,
                "tournament.result",
                HistoryRole::User,
                Some("squad".into()),
                content,
            )?,
        )?;
    }
    let barrier =
        crate::orchestrator::tournament::step(tx, group, id, state, ContestMove::Barrier)?;
    let event = emit(
        tx,
        group,
        id,
        state.contest_id,
        EnvelopePayload::ContestReport(ContestReport {
            contest_id: state.contest_id,
            step_id: barrier,
            artifact_event_ids: vec![],
            skipped_work_ids: vec![],
            data: serde_json::json!({"round":state.round,"replay":state.replay}),
        }),
    )?;
    squad_store::contest_steps::barrier(tx, barrier, event.commit.seq)?;
    let loser = ranking.ranking.last().ok_or_else(invalid)?.nick.clone();
    state.survivors.retain(|n| n != &loser);
    state.eliminated.push(loser);
    if state.survivors.len() == 1 {
        crate::orchestrator::tournament::step(tx, group, id, state, ContestMove::Report)?;
        let champion = state.survivors[0].clone();
        tx.execute("INSERT INTO scores(nick,wins,losses,trophies) VALUES (?,0,0,1) ON CONFLICT(nick) DO UPDATE SET trophies=trophies+1",[champion.as_str()])?;
        let trophies: i64 = tx.query_row(
            "SELECT trophies FROM scores WHERE nick=?",
            [champion.as_str()],
            |r| r.get(0),
        )?;
        let mut placements = vec![TournamentPlacement {
            nick: champion.clone(),
            placement: 1,
        }];
        let total = state.eliminated.len() as u32 + 1;
        placements.extend(
            state
                .eliminated
                .iter()
                .enumerate()
                .map(|(i, n)| TournamentPlacement {
                    nick: n.clone(),
                    placement: total - i as u32,
                }),
        );
        placements.sort_by_key(|p| p.placement);
        let champion = TournamentChampion {
            contest_id: state.contest_id,
            champion,
            placements,
            trophies: trophies as u64,
        };
        let e = emit(
            tx,
            group,
            id,
            state.contest_id,
            EnvelopePayload::TournamentChampion(champion.clone()),
        )?;
        let content = pack.tournament_final(&champion).map_err(|_| invalid())?;
        for p in &champion.placements {
            squad_store::history::project(
                tx,
                &squad_store::history::attributed(
                    &e,
                    ContextId(p.nick.to_string()),
                    "tournament.final",
                    HistoryRole::User,
                    Some("squad".into()),
                    content.clone(),
                )?,
            )?;
        }
        state.state = TournamentStatus::Complete;
    } else {
        state.state = TournamentStatus::Answering;
        state.round += 1;
        state.replay = 0;
    }
    let old = state.state_version;
    state.state_version = state.state_version.saturating_add(1);
    save(tx, group, id, state, Some(old))
}

/// Preserve a plain-language cause in the durable entry, including deadline recovery.
pub fn entry_forfeit(
    db: &rusqlite::Connection,
    work: &Work,
    now: DateTime,
) -> Result<DebateTurnOutcome> {
    let (deadline, failure): (Option<String>, Option<String>) = db.query_row(
        "SELECT execution_deadline,error_json FROM work WHERE work_id=?",
        [work.work_id.to_string()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let failure: Option<ErrorPayload> = failure
        .map(|value| serde_json::from_str(&value))
        .transpose()?;
    let expired = deadline
        .as_deref()
        .map(str::parse::<DateTime>)
        .transpose()
        .map_err(|_| invalid())?
        .is_some_and(|deadline| deadline <= now);
    let timeout = failure
        .as_ref()
        .map_or(expired, |error| error.code == ErrorCode::PROVIDER_TIMEOUT);
    let cause = if let Some(failure) = &failure {
        if failure.recovery.as_ref().is_some_and(|recovery| {
            recovery
                .details
                .get("boundedReminderExhausted")
                .and_then(serde_json::Value::as_bool)
                == Some(true)
        }) {
            // This is the authenticated executor's local stage result. Keep
            // its original saved response, not a new inference from its prose.
            failure.text.as_str().to_owned()
        } else if timeout && failure.provider_message.is_none() {
            entry_timeout_text(work).trim_end_matches('.').replacen(
                &format!("{} ", work.target),
                "it ",
                1,
            )
        } else {
            crate::contest_failure::saved_reason(failure)
        }
    } else if timeout {
        entry_timeout_text(work).trim_end_matches('.').replacen(
            &format!("{} ", work.target),
            "it ",
            1,
        )
    } else {
        "no answer was received before this work ended".into()
    };
    let rate_retries = failure
        .as_ref()
        .and_then(|f| f.provider_message.as_deref())
        .and_then(|m| m.rsplit_once("rate-limit retries exhausted: "))
        .and_then(|(_, n)| n.split(';').next()?.trim().parse::<u32>().ok());
    let retries = rate_retries.unwrap_or_else(|| work.attempt.saturating_sub(1));
    let attempts = if retries > 0 {
        format!(
            "; its last {retries} {} did not get through",
            if retries == 1 { "retry" } else { "retries" }
        )
    } else {
        String::new()
    };
    let plan_note = if failure.as_ref().is_some_and(|error| {
        error
            .recovery
            .as_ref()
            .is_some_and(|r| r.details["boundedReminderExhausted"] == true)
    }) {
        " No accepted plan was saved."
    } else {
        ""
    };
    let text = format!(
        "{} is out of this round: {cause}{attempts}.{plan_note} The tournament continues with the other entries.",
        work.target
    );
    Ok(DebateTurnOutcome::Forfeit {
        reason_code: if timeout {
            ForfeitReason::Timeout
        } else {
            ForfeitReason::Error
        },
        text: Text::new(text).map_err(|_| invalid())?,
    })
}

pub(super) fn entry_timeout_text(work: &Work) -> String {
    let budget = squad_agents::agents::tournament::generation_timeout_ms(
        work.max_output_tokens
            .unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS),
    );
    let seconds = budget / 1000;
    let duration = if seconds.is_multiple_of(60) {
        format!("{} minutes", seconds / 60)
    } else {
        format!("{} minutes {} seconds", seconds / 60, seconds % 60)
    };
    format!(
        "{} ran out of time after {duration} of generation time.",
        work.target
    )
}

fn recovery_draft(entrants: &[MemberNick], jury: TournamentJury, prompt: &str) -> String {
    let mut literal = String::new();
    for ch in prompt.chars() {
        if matches!(ch, '@' | '$' | '\\' | '`') {
            literal.push('\\');
        }
        literal.push(ch);
    }
    format!(
        "{} {}$tournament {}",
        entrants
            .iter()
            .map(|n| format!("@{n}"))
            .collect::<Vec<_>>()
            .join(" "),
        if jury == TournamentJury::Judge {
            "@judge "
        } else {
            ""
        },
        literal
    )
}

/// Accept only usable, complete answers within the serialized-byte allowance.
/// The result handler retains the original Completed payload for billing before
/// this admission step converts unusable output to an explicit forfeit.
pub(crate) fn bound_entry(
    db: &rusqlite::Connection,
    work: &Work,
    entry: &mut TournamentEntry,
) -> Result<()> {
    let DebateTurnOutcome::Completed {
        content,
        finish_reason,
        ..
    } = &mut entry.outcome
    else {
        return Ok(());
    };
    // Accounting is committed before Result. A provider refusal remains a
    // separate durable fact even when it includes visible text and finish=stop.
    let model_declined: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM events WHERE kind='usage.record' AND json_extract(payload,'$.workId')=? AND json_extract(payload,'$.attempt')=? AND json_extract(payload,'$.providerMetadata.modelDeclined')=1)",
        params![entry.generation.work_id.to_string(), entry.generation.attempt], |r| r.get(0),
    )?;
    let unusable = if model_declined {
        Some("this model declined to answer")
    } else {
        match finish_reason {
            FinishReason::Length => Some("the answer was cut off by the output limit"),
            FinishReason::ContentFilter => Some("the provider filtered the content"),
            FinishReason::Stop if content.trim().is_empty() => {
                Some("the model returned an empty answer")
            }
            FinishReason::Stop => None,
        }
    };
    if let Some(reason) = unusable {
        entry.outcome = DebateTurnOutcome::Forfeit {
            reason_code: ForfeitReason::Error,
            text: Text::new(format!(
                "Rejected: {reason}. No accepted plan was saved.\n\nOriginal response:\n{content}"
            ))
            .map_err(|_| StoreError::Unavailable)?,
        };
        return Ok(());
    }
    let raw: String = db.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.identities'", [entry.contest_id.to_string()], |r| r.get(0))?;
    let tokens: Vec<String> =
        serde_json::from_value(serde_json::from_str::<serde_json::Value>(&raw)?["tokens"].clone())?;
    let judge_blind = crate::orchestrator::tournament::redact(content, &tokens);
    let blind = super::tournament_jury::redact_author(content, &entry.entrant, &tokens);
    let limit = u64::from(
        work.max_output_tokens
            .unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS),
    ) * super::bounds::OUTPUT_BYTES_PER_TOKEN;
    if super::bounds::json_text(content) > limit
        || super::bounds::json_text(&judge_blind) > limit
        || super::bounds::json_text(&blind) > limit
    {
        entry.outcome = DebateTurnOutcome::Forfeit {
            reason_code: ForfeitReason::Error,
            text: Text::new(format!("Rejected: {} exceeded the tournament plan length allowance (up to {limit} encoded bytes) No accepted plan was saved.", entry.entrant)).map_err(|_| StoreError::Unavailable)?,
        };
    }
    Ok(())
}

/// Publish an exhausted entrant immediately, without waiting for its siblings.
pub(crate) fn publish_forfeit(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    work: &Work,
) -> Result<()> {
    let (Some(contest), Some(round), Some(replay), Target::Member(nick)) =
        (work.contest_id, work.round, work.replay, &work.target)
    else {
        return Ok(());
    };
    if work.kind != WorkKind::Reply {
        return Ok(());
    }
    let tournament: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM contests WHERE contest_id=? AND kind='tournament' AND active=1)", [contest.to_string()], |r|r.get(0))?;
    if !tournament {
        return Ok(());
    }
    let entries = squad_store::tournaments::entries(tx, contest, round, replay)?;
    if entries.iter().any(|(_, e)| e.entrant == *nick) {
        return Ok(());
    }
    let entry = TournamentEntry {
        generation: GenerationIdentity {
            work_id: work.work_id,
            message_id: work.message_id,
            trigger_event_id: work.trigger_event_id,
            attempt: work.attempt,
        },
        contest_id: contest,
        round,
        replay,
        entrant: nick.clone(),
        outcome: entry_forfeit(tx, work, group.accepted_at)?,
    };
    emit(
        tx,
        group,
        id,
        contest,
        EnvelopePayload::TournamentEntry(entry),
    )?;
    Ok(())
}

#[cfg(test)]
mod bound_tests {
    use super::*;
    #[test]
    fn recovery_roster_change_preserves_literal_brief_control_characters() {
        let entrants = ["one", "two", "three"].map(|n| n.parse().unwrap()).to_vec();
        let prompt = "Review `x` @all $tournament \\server and a@b.com; cost $5.";
        let context = parser::ParseContext {
            roster: entrants.clone(),
            ..Default::default()
        };
        for jury in [TournamentJury::Judge, TournamentJury::Peers] {
            let raw = recovery_draft(&entrants, jury, prompt);
            let ParsedInput::Tournament {
                entrants: parsed_entrants,
                prompt: parsed_prompt,
                ..
            } = parse(&raw, &Default::default(), &context).unwrap()
            else {
                panic!()
            };
            assert_eq!(parsed_entrants, entrants);
            assert_eq!(parsed_prompt, prompt);
        }
    }
    #[test]
    fn unit_review4_entry_admission_uses_structured_facts_and_preserves_raw_text() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE contest_private_maps(contest_id TEXT,scope_key TEXT,map_json TEXT); CREATE TABLE events(kind TEXT,payload TEXT);",
        )
        .unwrap();
        let contest = ContestId::new();
        db.execute(
            "INSERT INTO contest_private_maps VALUES (?,'tournament.identities',?)",
            params![contest.to_string(), r#"{"tokens":["a"]}"#],
        )
        .unwrap();
        let state = TournamentState {
            contest_id: contest,
            state: TournamentStatus::Answering,
            state_version: 0,
            round: 1,
            replay: 0,
            survivors: vec!["member0".parse().unwrap()],
            eliminated: vec![],
            terminal_reason: None,
        };
        let setup = TournamentSetup {
            entry_tokens: Some(256),
            jury: TournamentJury::Peers,
            contest_id: contest,
            prompt_message_id: MessageId::new(),
            prompt: "question".into(),
            entrants: state.survivors.clone(),
            judge_model: "fixture/judge".into(),
            total_rounds: 2,
        };
        let pack = PromptPack::from_override_dir(None).unwrap();
        let work = crate::orchestrator::tournament::work(
            &state,
            &setup,
            EventId::new(),
            Target::Member("member0".parse().unwrap()),
            None,
            &pack,
        );
        let usage = Usage {
            input_tokens: 25,
            output_tokens: 256,
            cost_usd: Some(0.125),
        };
        for (text, finish_reason, replaced) in [
            ("x".repeat(1022), FinishReason::Stop, false),
            ("\"".repeat(511), FinishReason::Stop, false),
            ("a ".repeat(200), FinishReason::Stop, true),
            ("\u{0001}".repeat(200), FinishReason::Stop, true),
            ("A short partial plan".into(), FinishReason::Length, true),
            ("".into(), FinishReason::Stop, true),
            ("   ".into(), FinishReason::Stop, true),
            (
                "I cannot provide this".into(),
                FinishReason::ContentFilter,
                true,
            ),
            (
                "I’m sorry, but I cannot help with that request.".into(),
                FinishReason::Stop,
                false,
            ),
            (
                "I cannot assist with this request.".into(),
                FinishReason::Stop,
                false,
            ),
            (
                "As an AI language model, I am unable to provide the requested plan.".into(),
                FinishReason::Stop,
                false,
            ),
            (
                "I cannot use steel; use a timber frame.".into(),
                FinishReason::Stop,
                false,
            ),
            (
                "I cannot provide exact dimensions yet; survey the site first.".into(),
                FinishReason::Stop,
                false,
            ),
            ("Noted".into(), FinishReason::Stop, false),
            ("Sorry.".into(), FinishReason::Stop, false),
            (
                "I can't assist with this request.".into(),
                FinishReason::Stop,
                false,
            ),
            ("Did not answer: Noted".into(), FinishReason::Stop, false),
            ("42".into(), FinishReason::Stop, false),
            (
                "A plan that quotes Did not answer: as evidence".into(),
                FinishReason::Stop,
                false,
            ),
        ] {
            let mut entry = TournamentEntry {
                generation: GenerationIdentity {
                    message_id: work.message_id,
                    work_id: work.work_id,
                    trigger_event_id: work.trigger_event_id,
                    attempt: 1,
                },
                contest_id: contest,
                round: 1,
                replay: 0,
                entrant: setup.entrants[0].clone(),
                outcome: DebateTurnOutcome::Completed {
                    content: text.clone(),
                    model: Text::new("fixture/member").unwrap(),
                    finish_reason,
                    usage: Some(usage.clone()),
                },
            };
            bound_entry(&db, &work, &mut entry).unwrap();
            match entry.outcome {
                DebateTurnOutcome::Forfeit { text, .. } => {
                    assert!(replaced);
                    assert!(text.as_str().starts_with("Rejected:"));
                }
                DebateTurnOutcome::Completed {
                    content,
                    usage: retained_usage,
                    ..
                } => {
                    assert!(!replaced, "unusable answer admitted: {text:?}");
                    assert_eq!(retained_usage, Some(usage.clone()));
                    assert_eq!(content, text);
                    assert!(super::super::bounds::json_text(&content) <= 1024);
                }
            }
        }
    }
}
