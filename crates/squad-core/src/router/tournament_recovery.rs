//! One-use, state-bound recovery of saved tournament answers.
use super::{bounds, tournaments as gate};
use crate::orchestrator::tournament::LIVE_WORK_SQL;
use crate::prompts::PromptPack;
use rusqlite::{OptionalExtension, Transaction, params};
use squad_protocol::*;
use squad_store::{Result, commit::CommitGroup};
use std::collections::BTreeMap;

fn dollars(micros: i64) -> String {
    format!("{}.{:06}", micros / 1_000_000, micros % 1_000_000)
}

const SCOPE: &str = "tournament.recovery";

struct Choice {
    token: EventId,
    contest: ContestId,
    version: u64,
    action: String,
    approved: bool,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct Offer {
    token: EventId,
    version: u64,
    retry: Option<Quote>,
    keep: Option<Quote>,
    #[serde(default)]
    approval: Option<Approval>,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct Approval {
    token: EventId,
    action: String,
}
#[derive(serde::Serialize, serde::Deserialize, PartialEq)]
struct Quote {
    fingerprint: String,
    micros: i64,
    #[serde(default)]
    estimated_usd: Option<f64>,
    settings: serde_json::Value,
}
impl Quote {
    fn exceeds_threshold(&self, threshold: f64) -> bool {
        self.micros as f64 / 1e6 > threshold
    }
}

fn store_map(
    tx: &Transaction<'_>,
    contest: ContestId,
    scope: &str,
    value: serde_json::Value,
) -> Result<()> {
    tx.execute("INSERT INTO contest_private_maps(contest_id,scope_key,map_json) VALUES (?,?,?) ON CONFLICT(contest_id,scope_key) DO UPDATE SET map_json=excluded.map_json", params![contest.to_string(),scope,serde_json::to_string(&value)?])?;
    Ok(())
}
fn load_entries(tx: &Transaction<'_>, s: &TournamentState) -> Result<Vec<TournamentEntry>> {
    Ok(
        squad_store::tournaments::entries(tx, s.contest_id, s.round, s.replay)?
            .into_iter()
            .map(|(_, e)| e)
            .collect(),
    )
}
fn price(tx: &Transaction<'_>, s: &TournamentState, retry: bool) -> Result<Quote> {
    // A rejected preflight has never allocated seats or their frozen contexts;
    // it must use normal admission, not a runtime-recovery quote.
    let initialized: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM tournament_rounds WHERE contest_id=?)",
        [s.contest_id.to_string()],
        |r| r.get(0),
    )?;
    if !initialized {
        return Err(gate::invalid());
    }
    let entries = load_entries(tx, s)?;
    let setup = squad_store::tournaments::setup(tx, s.contest_id)?;
    let raw: String = tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.prompts'", [s.contest_id.to_string()], |r| r.get(0))?;
    let pack: PromptPack = serde_json::from_str(&raw)?;
    let raw: String = tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.bindings'", [s.contest_id.to_string()], |r| r.get(0))?;
    let mut bindings: BTreeMap<String, ExecutorBinding> = serde_json::from_str(&raw)?;
    // The executor applies only this accepted per-contest mapping at claim.
    // Price the same effective models without rewriting frozen source bindings.
    for binding in bindings.values_mut() {
        if let Some(paid) =
            squad_store::free_quota::paid_binding(tx, Some(s.contest_id), binding.model.as_str())?
        {
            binding.model = Text::new(paid).map_err(|_| gate::invalid())?;
        }
    }
    let history: i64 = tx.query_row(&format!("SELECT COALESCE(MAX(bytes),0) FROM (SELECT SUM(length(CAST(h.content AS BLOB))+80) bytes FROM history h WHERE h.excluded=0 AND h.context_id IN (SELECT context_id FROM work WHERE contest_id=?1 AND kind='reply' AND debate_id IS NULL AND {LIVE_WORK_SQL}) AND ((h.pos<=COALESCE((SELECT json_extract(map_json,'$.through') FROM contest_private_maps WHERE contest_id=?1 AND scope_key='tournament.history'),9223372036854775807) AND h.projection_key NOT GLOB 'tournament.*') OR h.event_seq IN (SELECT event_seq FROM contest_events WHERE contest_id=?1)) GROUP BY h.context_id)"), [s.contest_id.to_string()], |r| r.get(0))?;
    let history = u64::try_from(history).map_err(|_| gate::invalid())?;
    let mut steps = gate::planned_steps_with_limit(
        &pack,
        &s.survivors,
        &setup.prompt,
        history,
        setup.jury,
        setup
            .entry_tokens
            .unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS),
    )?;
    let frozen: Option<String> = tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.member_prompts'",[s.contest_id.to_string()],|r|r.get(0)).optional()?;
    let system_extra = frozen
        .as_deref()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
        .and_then(|v| {
            v["systems"].as_object().map(|m| {
                m.values()
                    .filter_map(|v| v.as_str())
                    .map(str::len)
                    .max()
                    .unwrap_or(0)
            })
        })
        .unwrap_or(0)
        .saturating_sub(
            pack.template("room.system")
                .map_err(|_| gate::invalid())?
                .len(),
        ) as u64;
    let identities:String=tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.identities'",[s.contest_id.to_string()],|r|r.get(0))?;
    let identities: serde_json::Value = serde_json::from_str(&identities)?;
    let tokens: Vec<String> = serde_json::from_value(identities["tokens"].clone())?;
    let blind = crate::orchestrator::tournament::redact(&setup.prompt, &tokens);
    let blind_extra = bounds::json_text(&blind).saturating_sub(bounds::json_text(&setup.prompt));
    for step in &mut steps {
        step.data = step.data.saturating_add(if step.kind == WorkKind::Reply {
            system_extra
        } else {
            blind_extra
        });
    }
    // First recovered round reuses accepted answers. Continue reuses them in
    // every remaining round; retry resumes the usual elimination after this round.
    let failed: Vec<_> = s
        .survivors
        .iter()
        .filter(|n| {
            !entries.iter().any(|e| {
                &e.entrant == *n && matches!(e.outcome, DebateTurnOutcome::Completed { .. })
            })
        })
        .cloned()
        .collect();
    let mut first = true;
    for step in &mut steps {
        if step.kind == WorkKind::Reply {
            if !retry || (first && failed.is_empty()) {
                step.calls = 0;
            } else if first {
                step.target = failed[0].to_string();
                step.alternatives = failed[1..].iter().map(ToString::to_string).collect();
                step.calls = failed.len() as u32;
            }
            first = false;
        }
    }
    steps.retain(|s| s.calls > 0);
    let priced = bounds::price(tx, &bindings, &steps)?;
    Ok(Quote {
        fingerprint: squad_store::commit::digest(&(
            s,
            &entries,
            &setup,
            &bindings,
            history,
            &pack,
            &frozen,
            &identities,
        ))?,
        micros: priced.reserved_micros,
        estimated_usd: Some(super::expected_cost::expected(tx, &bindings, &steps)?),
        settings: priced.settings(),
    })
}

fn draft_source(s: &TournamentState, token: EventId, action: &str) -> Result<SavedFollowup> {
    Ok(SavedFollowup {
        mode: match action {
            "retry" => FollowupMode::RepeatOriginal,
            "continue" => FollowupMode::Ask,
            "stop" => FollowupMode::Patch,
            _ => return Err(gate::invalid()),
        },
        question: token,
        plan: None,
        final_entries: vec![],
        findings: vec![],
        participants: s.survivors.clone(),
        leader: s.survivors.first().cloned(),
        summary: false,
        prd_staged: false,
        prd_free_roster: false,
    })
}

/// Only a persisted token identifies recovery; ordinary saved follow-ups continue
/// through their normal resolver. Older cores reject the missing source event.
pub fn submit_followup(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    source: &SavedFollowup,
    max: i64,
    threshold: f64,
) -> Result<Option<RequestResult>> {
    let row:Option<(String,String)>=tx.query_row("SELECT contest_id,map_json FROM contest_private_maps WHERE scope_key=?1 AND (json_extract(map_json,'$.token')=?2 OR json_extract(map_json,'$.approval.token')=?2)",params![SCOPE,source.question.to_string()],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
    let Some((contest, raw)) = row else {
        return Ok(None);
    };
    let saved: Offer = serde_json::from_str(&raw)?;
    let contest: ContestId = contest.parse().map_err(|_| gate::invalid())?;
    let state = squad_store::tournaments::state(tx, contest)?;
    let mut approved = false;
    let action = if let Some(approval) = saved
        .approval
        .as_ref()
        .filter(|a| a.token == source.question)
    {
        let expected = draft_source(&state, approval.token, &approval.action)?;
        let back_action = if approval.action == "retry" {
            "continue"
        } else {
            "retry"
        };
        if source == &expected {
            approved = true;
            approval.action.as_str()
        } else if source == &draft_source(&state, approval.token, "stop")? {
            "stop"
        } else if source == &draft_source(&state, approval.token, back_action)? {
            "back"
        } else {
            return Err(gate::invalid());
        }
    } else {
        let action = match source.mode {
            FollowupMode::RepeatOriginal => "retry",
            FollowupMode::Ask => "continue",
            FollowupMode::Patch => "stop",
            _ => return Err(gate::invalid()),
        };
        if &draft_source(&state, saved.token, action)? != source {
            return Err(gate::invalid());
        }
        action
    };
    let choice = Choice {
        token: saved.token,
        contest,
        version: saved.version,
        action: action.into(),
        approved,
    };
    submit_choice(tx, group, id, choice, max, threshold).map(Some)
}

/// Called after the terminal state and reservation release are durable in this
/// transaction. Pricing failure never prevents a tournament from ending.
pub fn offer(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    s: &TournamentState,
) -> Result<()> {
    let token = EventId::new();
    let entries = load_entries(tx, s)?;
    let has_answers = entries
        .iter()
        .any(|e| matches!(e.outcome, DebateTurnOutcome::Completed { .. }));
    let offer = Offer {
        token,
        version: s.state_version,
        approval: None,
        retry: price(tx, s, true).ok(),
        keep: if has_answers {
            price(tx, s, false).ok()
        } else {
            None
        },
    };
    store_map(tx, s.contest_id, SCOPE, serde_json::to_value(&offer)?)?;
    let option = |action: &str, label: String, selected: bool| -> Result<RecoveryOption> {
        Ok(RecoveryOption {
            entry_tokens: None,
            key: match action {
                "retry" => "1",
                "continue" => "2",
                _ => "3",
            }
            .into(),
            label,
            selected,
            action: RecoveryAction::Submit,
            draft: Some(serde_json::to_string(&draft_source(s, token, action)?)?),
        })
    };
    let paid_cap_stop = matches!(
        s.terminal_reason.as_deref(),
        Some("DAILY_MAX_REACHED" | "COST_EXCEEDED_APPROVAL")
    ) && tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM contests c JOIN contest_private_maps m USING(contest_id)
             WHERE c.contest_id=? AND m.scope_key='quota.paid'
             AND json_type(c.plan_json,'$.base.settings.remainingBudgetCapMicros')='integer')",
        [s.contest_id.to_string()],
        |row| row.get::<_, bool>(0),
    )?;
    let mut options = Vec::new();
    // Even unavailable choices execute a precise refusal and retain this menu;
    // they never silently change models, price class, or the spending limit.
    options.push(option(
        "retry",
        offer.retry.as_ref().map_or_else(
            || "Retry failed seats (quote unavailable)".into(),
            |q| {
                if paid_cap_stop {
                    format!("Approve a new amount to retry failed seats (at most ${}; keep accepted answers)", dollars(q.micros))
                } else {
                    format!("Retry failed seats (at most ${}; keep accepted answers)", dollars(q.micros))
                }
            },
        ),
        false,
    )?);
    options.push(option(
        "continue",
        offer.keep.as_ref().map_or_else(
            || "Continue with existing answers (none usable or quote unavailable)".into(),
            |q| {
                if paid_cap_stop {
                    format!(
                        "Approve a new amount to continue with existing answers (at most ${})",
                        dollars(q.micros)
                    )
                } else {
                    format!(
                        "Continue with existing answers (at most ${})",
                        dollars(q.micros)
                    )
                }
            },
        ),
        false,
    )?);
    options.push(option(
        "stop",
        if paid_cap_stop {
            "Stop and keep saved answers (recommended; no new calls)".into()
        } else {
            "Stop (recommended: safest; no new calls)".into()
        },
        true,
    )?);
    if paid_cap_stop {
        options.push(RecoveryOption {
            key: "Esc".into(),
            label: "Cancel and return to the room".into(),
            action: RecoveryAction::Cancel,
            selected: false,
            draft: None,
            entry_tokens: None,
        });
    }
    let reason = if paid_cap_stop {
        "a later call could not fit the approved contest amount and the current daily limit"
    } else {
        s.terminal_reason.as_deref().unwrap_or("cannot continue")
    };
    let mut error = super::error(
        ErrorCode::INVALID_STATE_TRANSITION,
        format!(
            "Tournament {}: {}. Saved answers, charges and recovery choices are retained. Choose a recovery action or stop.",
            if s.state == TournamentStatus::Stopped {
                "stopped"
            } else {
                "failed"
            },
            reason
        ),
    );
    error.contest_id = Some(s.contest_id);
    error.recovery = Some(RecoveryDecision {
        options,
        details: serde_json::json!({"tournamentRecovery":true,"contestId":s.contest_id,"stateVersion":s.state_version,"quoteId":token}),
    });
    gate::emit(tx, group, id, s.contest_id, EnvelopePayload::Error(error))?;
    Ok(())
}

fn refusal(
    tx: &Transaction<'_>,
    id: EventId,
    s: &TournamentState,
    code: ErrorCode,
    message: impl Into<String>,
) -> Result<RequestResult> {
    let raw: Option<String> = tx.query_row("SELECT e.payload FROM events e JOIN contest_events c ON c.event_seq=e.seq WHERE c.contest_id=? AND e.kind='error' ORDER BY e.seq DESC LIMIT 1",[s.contest_id.to_string()],|r|r.get(0)).optional()?;
    let mut error = raw
        .map(|raw| serde_json::from_str::<ErrorPayload>(&raw))
        .transpose()?
        .unwrap_or_else(|| super::error(code, "Tournament recovery unavailable"));
    error.code = code;
    error.text = Text::new(message.into()).map_err(|_| gate::invalid())?;
    error.contest_id = Some(s.contest_id);
    Ok(RequestResult::Rejected {
        request_id: id,
        error,
    })
}

/// Add aliases above every existing physical key. The original logical-round
/// instructions and all earlier aliases remain byte-for-byte unchanged.
fn prepare_rounds(tx: &Transaction<'_>, s: &TournamentState) -> Result<u32> {
    let raw:String=tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.member_prompts'",[s.contest_id.to_string()],|r|r.get(0))?;
    let mut frozen: serde_json::Value = serde_json::from_str(&raw)?;
    let original_scope = "tournament.recovery.original_prompts";
    let exists: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM contest_private_maps WHERE contest_id=? AND scope_key=?)",
        params![s.contest_id.to_string(), original_scope],
        |r| r.get(0),
    )?;
    if !exists {
        store_map(tx, s.contest_id, original_scope, frozen.clone())?;
    }
    let setup = squad_store::tournaments::setup(tx, s.contest_id)?;
    let instructions = frozen["instructions"]
        .as_object_mut()
        .ok_or_else(gate::invalid)?;
    let high = instructions
        .keys()
        .filter_map(|k| k.parse::<u32>().ok())
        .max()
        .unwrap_or(s.round)
        .max(s.round);
    let start = high.checked_add(1).ok_or_else(gate::invalid)?;
    let remaining = u32::try_from(s.survivors.len())
        .map_err(|_| gate::invalid())?
        .checked_sub(1)
        .ok_or_else(gate::invalid)?;
    let logical = setup
        .total_rounds
        .checked_sub(remaining)
        .and_then(|r| r.checked_add(1))
        .ok_or_else(gate::invalid)?;
    let mapping:Option<String>=tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.recovery.rounds'",[s.contest_id.to_string()],|r|r.get(0)).optional()?;
    let mut mapping: serde_json::Value = mapping
        .map(|raw| serde_json::from_str(&raw))
        .transpose()?
        .unwrap_or_else(|| serde_json::json!({}));
    for offset in 0..remaining {
        let physical = start.checked_add(offset).ok_or_else(gate::invalid)?;
        let logical = logical.checked_add(offset).ok_or_else(gate::invalid)?;
        let value = instructions
            .get(&logical.to_string())
            .cloned()
            .ok_or_else(gate::invalid)?;
        instructions.insert(physical.to_string(), value);
        mapping[physical.to_string()] = logical.into();
    }
    store_map(tx, s.contest_id, "tournament.member_prompts", frozen)?;
    store_map(tx, s.contest_id, "tournament.recovery.rounds", mapping)?;
    Ok(start)
}

/// A validated saved-followup choice uses the normal request receipt transaction.
fn submit_choice(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    choice: Choice,
    max: i64,
    threshold: f64,
) -> Result<RequestResult> {
    let mut s = squad_store::tournaments::state(tx, choice.contest)?;
    let raw: Option<String> = tx
        .query_row(
            "SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key=?",
            params![choice.contest.to_string(), SCOPE],
            |r| r.get(0),
        )
        .optional()?;
    let saved: Offer = serde_json::from_str(&raw.ok_or_else(gate::invalid)?)?;
    if !matches!(
        s.state,
        TournamentStatus::Failed | TournamentStatus::Stopped
    ) || s.state_version != choice.version
        || saved.version != choice.version
        || saved.token != choice.token
    {
        if matches!(
            s.state,
            TournamentStatus::Failed | TournamentStatus::Stopped
        ) {
            return refusal(
                tx,
                id,
                &s,
                ErrorCode::CONTEST_PLAN_STALE,
                "This recovery quote is stale. Use the current choices, or Stop.",
            );
        }
        return Err(gate::invalid());
    }
    if choice.action == "back" {
        offer(tx, group, id, &s)?;
        return refusal(
            tx,
            id,
            &s,
            ErrorCode::INVALID_STATE_TRANSITION,
            "Choose a recovery action, or Stop. No new work was started.",
        );
    }
    if choice.action == "stop" {
        let ids = tx
            .prepare(
                "SELECT work_id FROM work WHERE contest_id=? AND status IN ('queued','running')",
            )?
            .query_map([s.contest_id.to_string()], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        super::stop::cancel_work(tx, group, id, ids)?;
        s.state = TournamentStatus::Stopped;
        s.terminal_reason =
            Some("Stopped after failure; saved answers and recovery choices retained".into());
    } else {
        let busy: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM contests WHERE active=1 AND contest_id<>?)",
            [s.contest_id.to_string()],
            |r| r.get(0),
        )?;
        if busy {
            return refusal(
                tx,
                id,
                &s,
                ErrorCode::CONTEST_BUSY,
                "Another contest is active. Finish or stop it, then use these recovery choices; no new work was started.",
            );
        }
        let quote = match choice.action.as_str() {
            "retry" => saved.retry.as_ref(),
            "continue" => saved.keep.as_ref(),
            _ => return Err(gate::invalid()),
        };
        let Some(quote) = quote else {
            offer(tx, group, id, &s)?;
            return refusal(
                tx,
                id,
                &s,
                ErrorCode::INVALID_STATE_TRANSITION,
                "This choice has no usable saved answers or bounded quote. Choose another recovery action, or Stop.",
            );
        };
        let fresh = price(tx, &s, choice.action == "retry");
        if fresh.as_ref().ok() != Some(quote) {
            // Regeneration invalidates every draft from the old quote. The
            // changed price must be explicitly chosen, never silently funded.
            offer(tx, group, id, &s)?;
            return refusal(
                tx,
                id,
                &s,
                ErrorCode::CONTEST_PLAN_STALE,
                "The recovery price or saved material changed. Review the refreshed choices; no provider call was started.",
            );
        }
        // Refuse while any abandoned provider operation is still leased. Its
        // settlement remains owned by the original immutable attempt.
        let pending: bool = tx.query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM work WHERE contest_id=? AND status IN ('queued','running') AND {LIVE_WORK_SQL})"),
            [s.contest_id.to_string()],
            |r| r.get(0),
        )?;
        if pending {
            return refusal(
                tx,
                id,
                &s,
                ErrorCode::INVALID_STATE_TRANSITION,
                "Earlier tournament work is still pending. Retry after it settles, choose another action, or Stop.",
            );
        }
        // Recheck the live configured threshold on every selection; an initial
        // price-labelled action is not the separate approval required above it.
        let micros = quote.micros;
        if !choice.approved && quote.exceeds_threshold(threshold) {
            let mut saved = saved;
            let token = EventId::new();
            saved.approval = Some(Approval {
                token,
                action: choice.action.clone(),
            });
            let back_action = if choice.action == "retry" {
                "continue"
            } else {
                "retry"
            };
            let make_option =
                |key: &str, label: String, action: &str, selected| -> Result<RecoveryOption> {
                    Ok(RecoveryOption {
                        key: key.into(),
                        label,
                        selected,
                        action: RecoveryAction::Submit,
                        entry_tokens: None,
                        draft: Some(serde_json::to_string(&draft_source(&s, token, action)?)?),
                    })
                };
            let options = vec![
                make_option(
                    "1",
                    format!("Confirm {} (at most ${})", choice.action, dollars(micros)),
                    &choice.action,
                    false,
                )?,
                make_option("2", "Back to recovery choices".into(), back_action, false)?,
                make_option(
                    "3",
                    "Stop (recommended: safest; no new calls)".into(),
                    "stop",
                    true,
                )?,
            ];
            store_map(tx, s.contest_id, SCOPE, serde_json::to_value(&saved)?)?;
            let mut error = super::error(
                ErrorCode::INVALID_STATE_TRANSITION,
                "This recovery exceeds the configured confirmation threshold. Confirm the bounded cost, go Back, or Stop; no new work was started.",
            );
            error.contest_id = Some(s.contest_id);
            error.recovery = Some(RecoveryDecision {
                options,
                details: serde_json::json!({"tournamentRecovery":true,"confirmationRequired":true,"quoteId":token}),
            });
            gate::emit(
                tx,
                group,
                id,
                s.contest_id,
                EnvelopePayload::Error(error.clone()),
            )?;
            return Ok(RequestResult::Rejected {
                request_id: id,
                error,
            });
        }
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        let plan = PlanId::new();
        if let Err(error) = squad_store::accounting::reserve(
            tx,
            &format!("plan:{plan}"),
            None,
            &day,
            quote.micros,
            max,
        ) {
            if let Some(code) = error.domain_code() {
                return refusal(
                    tx,
                    id,
                    &s,
                    code,
                    format!(
                        "{error}. Choose another recovery action, or Stop; no provider call was started."
                    ),
                );
            }
            return Err(error);
        }
        tx.execute(
            "UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",
            params![
                s.contest_id.to_string(),
                plan.to_string(),
                format!("plan:{plan}")
            ],
        )?;
        let old: String = tx.query_row(
            "SELECT plan_json FROM contests WHERE contest_id=?",
            [s.contest_id.to_string()],
            |r| r.get(0),
        )?;
        let mut preflight: TournamentPreflight = serde_json::from_str(&old)?;
        squad_store::contest_steps::private_map(
            tx,
            s.contest_id,
            &format!("tournament.plan.{}", preflight.base.plan_id),
            &serde_json::from_str::<serde_json::Value>(&old)?,
        )?;
        preflight.base.plan_id = plan;
        let settings = preflight
            .base
            .settings
            .as_object_mut()
            .ok_or_else(gate::invalid)?;
        settings.remove("rollingReservation");
        settings.extend(
            quote
                .settings
                .as_object()
                .ok_or_else(gate::invalid)?
                .clone(),
        );
        settings.insert(
            "worstCaseUsd".into(),
            serde_json::json!(quote.micros as f64 / 1e6),
        );
        settings.insert(
            "recoveryQuoteId".into(),
            serde_json::to_value(choice.token)?,
        );
        // Use the same settled ledger as provider-start admission, including
        // conservative missing-ID estimates as well as actual receipts.
        // Existing unresolved attempts reduce available headroom until settled;
        // their later refunds cannot authorize more than the new quote.
        let spent: i64 = tx.query_row(
            "SELECT COALESCE(SUM(settled_cost_micros),0) FROM attempts WHERE contest_id=?",
            [s.contest_id.to_string()],
            |r| r.get(0),
        )?;
        preflight.base.settings["remainingBudgetCapMicros"] = spent
            .checked_add(quote.micros)
            .ok_or_else(gate::invalid)?
            .into();
        preflight.base.estimate.reserved_usd = quote.micros as f64 / 1e6;
        tx.execute(
            "UPDATE contests SET plan_json=?,plan_id=? WHERE contest_id=?",
            params![
                serde_json::to_string(&preflight)?,
                plan.to_string(),
                s.contest_id.to_string()
            ],
        )?;
        let mut entries = load_entries(tx, &s)?;
        for nick in &s.survivors {
            if entries.iter().any(|e| &e.entrant == nick) {
                continue;
            }
            let work_id = crate::orchestrator::tournament::live_reply_id(
                tx,
                s.contest_id,
                s.round,
                s.replay,
                nick,
            )?;
            if let Some(work_id) = work_id {
                let (mut work, _) =
                    squad_store::work::template(tx, work_id.parse().map_err(|_| gate::invalid())?)?
                        .ok_or_else(gate::invalid)?;
                work.attempt = tx.query_row(
                    "SELECT MAX(attempt,1) FROM work WHERE work_id=?",
                    [work.work_id.to_string()],
                    |r| r.get(0),
                )?;
                entries.push(TournamentEntry {
                    generation: GenerationIdentity {
                        work_id: work.work_id,
                        message_id: work.message_id,
                        trigger_event_id: work.trigger_event_id,
                        attempt: work.attempt.max(1),
                    },
                    contest_id: s.contest_id,
                    round: s.round,
                    replay: s.replay,
                    entrant: nick.clone(),
                    outcome: gate::entry_forfeit(tx, &work, group.accepted_at)?,
                });
                squad_store::accounting::release_unstarted_work(tx, work.work_id)?;
            }
        }
        s.round = prepare_rounds(tx, &s)?;
        s.replay = 0;
        store_map(
            tx,
            s.contest_id,
            "tournament.recovery.carry",
            serde_json::json!({"round":s.round,"continue":choice.action=="continue","entries":entries}),
        )?;
        s.state = TournamentStatus::Answering;
        s.terminal_reason = None;
    }
    let old = s.state_version;
    s.state_version = s.state_version.checked_add(1).ok_or_else(gate::invalid)?;
    tx.execute(
        "DELETE FROM contest_private_maps WHERE contest_id=? AND scope_key=?",
        params![s.contest_id.to_string(), SCOPE],
    )?;
    gate::save(tx, group, id, &s, Some(old))?;
    if s.state == TournamentStatus::Stopped {
        // Stop buys nothing and preserves a fresh, state-bound opportunity to
        // decide later. It must not destroy Retry or Continue merely because
        // it is the recommended zero-cost choice.
        offer(tx, group, id, &s)?;
    }
    Ok(group.accepted(id))
}

fn carry_entry(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    entry: TournamentEntry,
) -> Result<()> {
    // A copied completed answer retains its original member authorship and
    // generation identity. System authorship is reserved for forfeits.
    let actor = if matches!(entry.outcome, DebateTurnOutcome::Completed { .. }) {
        Actor::Member(entry.entrant.clone())
    } else {
        Actor::System
    };
    let contest = entry.contest_id;
    let seq = group.push(
        tx,
        super::envelope(
            id,
            actor,
            vec![Recipient::Me],
            EnvelopePayload::TournamentEntry(entry),
        ),
    )?;
    squad_store::contests::associate(tx, contest, ContestKind::Tournament, seq)
}

/// Copy only canonical saved entry evidence; never insert or reset old work.
pub fn carry(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    s: &TournamentState,
) -> Result<Vec<MemberNick>> {
    // The already-admitted judge replay reuses all settled evidence, even
    // when this round itself followed an earlier explicit recovery.
    if s.replay == 1 {
        let mut copied = Vec::new();
        for (_, mut entry) in squad_store::tournaments::entries(tx, s.contest_id, s.round, 0)? {
            copied.push(entry.entrant.clone());
            entry.replay = 1;
            carry_entry(tx, group, id, entry)?;
        }
        return Ok(copied);
    }
    let raw: Option<String> = tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.recovery.carry'",[s.contest_id.to_string()],|r|r.get(0)).optional()?;
    let Some(raw) = raw else {
        return Ok(Vec::new());
    };
    let saved: serde_json::Value = serde_json::from_str(&raw)?;
    let keep = saved["continue"].as_bool().unwrap_or(false);
    if saved["round"].as_u64() != Some(u64::from(s.round)) && !keep {
        return Ok(Vec::new());
    }
    let entries: Vec<TournamentEntry> = serde_json::from_value(saved["entries"].clone())?;
    let mut copied = Vec::new();
    for mut entry in entries {
        if !s.survivors.contains(&entry.entrant)
            || (!keep && !matches!(entry.outcome, DebateTurnOutcome::Completed { .. }))
        {
            continue;
        }
        copied.push(entry.entrant.clone());
        entry.round = s.round;
        entry.replay = s.replay;
        carry_entry(tx, group, id, entry)?;
    }
    Ok(copied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_threshold_uses_the_full_quote() {
        let quote = Quote {
            fingerprint: String::new(),
            micros: 6_000_000,
            estimated_usd: Some(0.80),
            settings: serde_json::Value::Null,
        };
        assert!(quote.exceeds_threshold(2.0));
        assert!(!quote.exceeds_threshold(6.0));
    }

    #[test]
    fn recovery_dollars_preserve_every_microdollar() {
        for micros in 1..=49 {
            assert_eq!(dollars(micros), format!("0.{micros:06}"));
        }
        assert_eq!(dollars(123449), "0.123449");
        assert_eq!(dollars(1_000_000), "1.000000");
        assert_eq!(dollars(i64::MAX), "9223372036854.775807");
    }

    #[test]
    fn saved_draft_shape_is_inert_in_the_old_followup_resolver() {
        let store = squad_store::Store::open(":memory:").unwrap();
        let state = TournamentState {
            contest_id: ContestId::new(),
            state: TournamentStatus::Failed,
            state_version: 7,
            round: 1,
            replay: 0,
            survivors: vec![
                "alice".parse().unwrap(),
                "bob".parse().unwrap(),
                "carol".parse().unwrap(),
            ],
            eliminated: vec![],
            terminal_reason: Some("judge_failed".into()),
        };
        let roster = state.survivors.clone();
        state.validate().unwrap();
        let id = EventId::new();
        store.commit(id,"test".into(),squad_store::commit::digest(&state).unwrap(),move |tx,group| {
            tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES (?,'tournament',1,?,?,0)",params![state.contest_id.to_string(),state.state_version as i64,serde_json::to_string(&state)?])?;
            gate::emit(tx,group,id,state.contest_id,EnvelopePayload::TournamentState(state.clone()))?;
            offer(tx,group,id,&state)?;
            Ok(group.accepted(id))
        }).unwrap();
        let drafts = store
            .call(|db| {
                let raw: String = db.query_row(
                    "SELECT payload FROM events WHERE kind='error' ORDER BY seq DESC LIMIT 1",
                    [],
                    |r| r.get(0),
                )?;
                let error: ErrorPayload = serde_json::from_str(&raw)?;
                Ok(error
                    .recovery
                    .unwrap()
                    .options
                    .into_iter()
                    .map(|option| option.draft.unwrap())
                    .collect::<Vec<_>>())
            })
            .unwrap();
        assert_eq!(drafts.len(), 3);
        for draft in drafts {
            assert!(draft.starts_with('{'));
            let source: SavedFollowup = serde_json::from_str(&draft).unwrap();
            let token = source.question;
            let request = Request::FollowupStart {
                request_id: EventId::new(),
                source: source.clone(),
            };
            assert!(matches!(request, Request::FollowupStart { .. }));
            let roster = roster.clone();
            store
                .call(move |db| {
                    assert!(squad_store::events::by_id(db, token)?.is_none());
                    let bindings = roster
                        .iter()
                        .map(|n| {
                            (
                                n.to_string(),
                                ExecutorBinding {
                                    model: Text::diagnostic("fixture/model"),
                                    effort: ReasoningEffort::Medium,
                                },
                            )
                        })
                        .collect();
                    let error = super::super::followups::resolve(
                        db,
                        EventId::new(),
                        source,
                        &roster,
                        &bindings,
                    )
                    .err()
                    .expect("old resolver must reject the non-event token");
                    assert_eq!(error.domain_code(), Some(ErrorCode::INVALID_REFERENCE));
                    for table in ["work", "attempts", "reservations"] {
                        assert_eq!(
                            db.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r
                                .get::<_, i64>(0))?,
                            0
                        );
                    }
                    Ok(())
                })
                .unwrap();
        }
    }
}
