//! Checked PRD continuations share material, model and spending admission.
use super::*;
use rusqlite::{Connection, OptionalExtension};
use squad_protocol::human_money::{self, Rounding};

/// Only seated, resolved models can be selected without another readiness scan.
fn free_seats(
    db: &Connection,
    bindings: &BTreeMap<String, ExecutorBinding>,
    roster: &[MemberNick],
) -> Result<Vec<(String, i64)>> {
    let mut free = Vec::new();
    for (nick, binding) in bindings {
        if nick == "judge" || !roster.iter().any(|n| n.as_str() == nick) {
            continue;
        }
        let row: Option<(i64, String)> = db
            .query_row(
                "SELECT context_length,pricing_json FROM catalog WHERE slug=?",
                [binding.model.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((context, pricing)) = row
            && pricing_is_free(&serde_json::from_str::<serde_json::Value>(&pricing)?)
        {
            free.push((nick.clone(), context));
        }
    }
    free.sort_by_key(|(nick, context)| (std::cmp::Reverse(*context), nick.clone()));
    Ok(free)
}

/// Freeze a free PRD judge into the same plan as the free participants. This
/// changes no room binding and is identical for speculative quotes and starts.
pub(super) fn bindings_for_source(
    db: &Connection,
    source: &SavedFollowup,
    bindings: &BTreeMap<String, ExecutorBinding>,
    roster: &[MemberNick],
) -> Result<BTreeMap<String, ExecutorBinding>> {
    let mut selected = bindings.clone();
    if !source.prd_free_roster {
        return Ok(selected);
    }
    if source.mode != FollowupMode::Prd || source.participants.len() < 3 {
        return Err(StoreError::Domain(
            ErrorCode::INVALID_COMMAND,
            "A free PRD needs at least three ready free members. Scan free models or edit the retained plan.",
        ));
    }
    let free = free_seats(db, bindings, roster)?;
    if source
        .participants
        .iter()
        .any(|n| !free.iter().any(|(nick, _)| nick == n.as_str()))
    {
        return Err(StoreError::Domain(
            ErrorCode::MODEL_UNAVAILABLE,
            "The requested free PRD roster includes a paid or unavailable member. Choose three ready free models, or edit the retained plan.",
        ));
    }
    // A spare seat may have a much smaller window than the selected members.
    // PRD judging can share a participant's free binding; freeze the largest
    // available context for both the quote and the admitted plan.
    let judge = free.first().ok_or(StoreError::Domain(
        ErrorCode::MODEL_UNAVAILABLE,
        "No ready free PRD judge is seated. Scan free models, or edit the retained plan.",
    ))?;
    selected.insert("judge".into(), bindings[&judge.0].clone());
    Ok(selected)
}

fn checked_reason(error: &StoreError) -> String {
    if let StoreError::Refusal(refusal) = error
        && let Some(rows) = refusal
            .recovery
            .as_ref()
            .and_then(|r| r.details.get("contextFailures"))
            .and_then(serde_json::Value::as_array)
        && let Some(row) = rows
            .iter()
            .max_by_key(|r| r["overBy"].as_u64().unwrap_or(0))
    {
        let member = row["member"].as_str().unwrap_or("A selected model");
        let member = row["model"]
            .as_str()
            .map_or_else(|| member.to_owned(), |model| format!("{member} ({model})"));
        let task = match row["step"]
            .as_str()
            .unwrap_or("")
            .rsplit('.')
            .next()
            .unwrap_or("")
        {
            "tree" => "write build plans",
            "freeze" => "agree on requirements",
            "merge" => "combine build plans",
            "review" => "review the draft",
            "revise" => "revise the draft",
            "must_have" => "check remaining requirements",
            _ => "assemble the PRD",
        };
        return format!(
            "{member}'s context is too small to {task}: the checked request needs up to {}; the model allows {}",
            row["requiredUpperBound"], row["contextTokens"]
        );
    }
    error.to_string()
}
impl Router {
    pub(super) fn prd_recovery(
        &mut self,
        source: SavedFollowup,
        mut failure: ErrorPayload,
    ) -> Result<ErrorPayload> {
        let original_text = failure.text.clone();
        let original_context = failure
            .recovery
            .as_ref()
            .and_then(|r| r.details.get("contextFailures"))
            .cloned();
        let original = self.checked_saved_quote(source.clone());
        let original_price = original.as_ref().ok().cloned();
        let budget_failure = failure.code == ErrorCode::DAILY_MAX_REACHED;
        let source_for_state = source.clone();
        let mut summary = source.clone();
        summary.summary = true;
        let mut staged = summary.clone();
        staged.prd_staged = true;
        let mut candidates = vec![
            (
                "Use an extractive summary sized to these models".to_owned(),
                "summary",
                summary,
            ),
            (
                "Generate smaller PRD stages and assemble the document".to_owned(),
                "staged",
                staged.clone(),
            ),
        ];
        let room_bindings = self.bindings.clone();
        let room_roster = self.roster.clone();
        let mut seats = self.store.call(move |db| {
            let mut seats = Vec::new();
            for nick in room_roster {
                if let Some(binding) = room_bindings.get(nick.as_str()) {
                    let row: Option<(i64, String)> = db
                        .query_row(
                            "SELECT context_length,pricing_json FROM catalog WHERE slug=?",
                            [binding.model.as_str()],
                            |r| Ok((r.get(0)?, r.get(1)?)),
                        )
                        .optional()?;
                    if let Some((context, pricing)) = row {
                        seats.push((
                            nick,
                            context,
                            pricing_is_free(&serde_json::from_str::<serde_json::Value>(&pricing)?),
                        ));
                    }
                }
            }
            Ok(seats)
        })?;
        seats.sort_by_key(|(_, context, _)| std::cmp::Reverse(*context));
        if let Some((smallest, _, _)) = seats
            .iter()
            .filter(|(n, _, _)| source.participants.contains(n))
            .min_by_key(|(_, size, _)| *size)
        {
            let mut without = source.clone();
            without.participants.retain(|n| n != smallest);
            without.leader = without.participants.first().cloned();
            candidates.push((format!("Run without {smallest}"), "members", without));
        }
        let mut larger = staged.clone();
        let mut occupied: std::collections::BTreeSet<_> =
            larger.participants.iter().cloned().collect();
        for nick in &mut larger.participants {
            let Some((_, size, class)) = seats.iter().find(|(n, _, _)| n == nick) else {
                continue;
            };
            if let Some((replacement, _, _)) = seats
                .iter()
                .find(|(n, context, free)| !occupied.contains(n) && context > size && free == class)
            {
                occupied.remove(nick);
                occupied.insert(replacement.clone());
                *nick = replacement.clone();
            }
        }
        if larger.participants != source.participants {
            larger.leader = larger.participants.first().cloned();
            candidates.insert(
                1,
                (
                    "Use larger-context room members with bounded PRD stages".into(),
                    "staged",
                    larger,
                ),
            );
        }
        let free_bindings = self.bindings.clone();
        let free_roster = self.roster.clone();
        let free = self
            .store
            .call(move |db| free_seats(db, &free_bindings, &free_roster))?;
        if free.len() >= 3 {
            let mut candidate = staged.clone();
            candidate.prd_free_roster = true;
            candidate.participants = free
                .iter()
                .take(3)
                .map(|(n, _)| n.parse().map_err(|_| StoreError::Unavailable))
                .collect::<Result<_>>()?;
            candidate.leader = candidate.participants.first().cloned();
            candidates.push((
                format!(
                    "Use proven free room members {} and a free judge (paid → free)",
                    candidate
                        .participants
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                "free_proven_roster",
                candidate,
            ));
        }
        // Include cheaper ready room seats even when the original PRD has only
        // three participants. Quotes use the actual bounded planner and judge.
        let ready: Vec<_> = seats.iter().map(|(nick, _, _)| nick.clone()).collect();
        if budget_failure && ready.len() >= 3 {
            let mut best: Option<(SavedFollowup, DebateEstimate)> = None;
            for a in 0..ready.len() {
                for b in a + 1..ready.len() {
                    for c in b + 1..ready.len() {
                        for smaller_stage in [false, true] {
                            let mut candidate = staged.clone();
                            candidate.prd_staged = smaller_stage;
                            candidate.participants = [a, b, c].map(|n| ready[n].clone()).to_vec();
                            candidate.leader = candidate.participants.first().cloned();
                            candidate.prd_free_roster = candidate.participants.iter().all(|nick| {
                                free.iter().any(|(free_nick, _)| free_nick == nick.as_str())
                            });
                            if let Ok(price) = self.checked_saved_quote(candidate.clone())
                                && best
                                    .as_ref()
                                    .is_none_or(|(_, p)| price.reserved_usd < p.reserved_usd)
                            {
                                best = Some((candidate, price));
                            }
                        }
                    }
                }
            }
            if let Some((candidate, _)) = best {
                candidates.push((
                    format!(
                        "Use the cheapest checked three-member PRD summary from this room ({})",
                        candidate
                            .participants
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    "staged",
                    candidate,
                ));
            }
        }
        let mut options = Vec::new();
        let mut disabled = serde_json::Map::new();
        let mut progression = serde_json::Map::new();
        let mut selected: Option<(usize, f64)> = None;
        for (label, kind, candidate) in candidates {
            let checked = self.checked_saved_quote(candidate.clone());
            let (price, reason) = match checked {
                Ok(price) if price.reserved_usd <= price.remaining_usd => (Some(price), None),
                Ok(price) => {
                    let [required, available] = human_money::compare_usd(
                        (price.reserved_usd, Rounding::Up),
                        (price.remaining_usd, Rounding::Down),
                    );
                    (
                        None,
                        Some(format!(
                            "PRD maximum {} exceeds the available {}",
                            required, available
                        )),
                    )
                }
                Err(error) => (None, Some(checked_reason(&error))),
            };
            let index = options.len();
            if let Some(price) = &price
                && selected
                    .as_ref()
                    .is_none_or(|(_, current)| budget_failure && price.reserved_usd < *current)
            {
                selected = Some((index, price.reserved_usd));
            }
            let label = if let Some(reason) = reason {
                disabled.insert(index.to_string(), reason.clone().into());
                format!("{label} — unavailable: {reason}")
            } else if let Some(price) = price {
                let [required, _] = human_money::compare_usd(
                    (price.reserved_usd, Rounding::Up),
                    (price.remaining_usd, Rounding::Down),
                );
                format!("{label} (maximum {})", required)
            } else {
                return Err(StoreError::Unavailable);
            };
            progression.insert(index.to_string(), kind.into());
            options.push(RecoveryOption {
                entry_tokens: None,
                key: (index + 1).to_string(),
                label,
                selected: false,
                action: RecoveryAction::Submit,
                draft: Some(serde_json::to_string(&candidate)?),
            });
        }
        let models = options.len();
        let mut model_source = staged.clone();
        model_source.prd_free_roster = false;
        progression.insert(models.to_string(), "free_proven_roster".into());
        options.push(RecoveryOption {
            entry_tokens: None,
            key: "m".into(),
            label: "Scan for a cheaper proven free PRD roster (paid → free; review before running)"
                .into(),
            selected: false,
            action: RecoveryAction::Models,
            draft: Some(serde_json::to_string(&model_source)?),
        });
        let edit = options.len();
        progression.insert(edit.to_string(), "edit".into());
        options.push(RecoveryOption {
            entry_tokens: None,
            key: "e".into(),
            label: "Edit the retained plan for the PRD".into(),
            selected: false,
            action: RecoveryAction::Edit,
            draft: Some(serde_json::to_string(&source)?),
        });
        if budget_failure && let Some(q) = &original_price {
            let extra = squad_store::accounting::reservation_micros(
                (q.reserved_usd - q.remaining_usd).max(0.),
            )
            .unwrap_or(i64::MAX);
            let raised =
                self.daily_max.saturating_add(extra).saturating_add(9_999) / 10_000 * 10_000;
            options.push(RecoveryOption {
                entry_tokens: None,
                key: "l".into(),
                label: format!(
                    "Raise session limit to {} and review the PRD again",
                    human_money::micros(raised, Rounding::Up)
                ),
                selected: false,
                action: RecoveryAction::RaiseLimit,
                draft: Some(raised.to_string()),
            });
        }
        let preferred = selected.map(|(i, _)| i).unwrap_or(models);
        options[preferred].selected = true;
        options[preferred].label.push_str(" (recommended)");
        options.push(RecoveryOption {
            entry_tokens: None,
            key: "q".into(),
            label: "Back to the saved result".into(),
            selected: false,
            action: RecoveryAction::Cancel,
            draft: None,
        });
        let message = if let Some(quote) = &original_price {
            let [required, available] = human_money::compare_usd(
                (quote.reserved_usd, Rounding::Up),
                (quote.remaining_usd, Rounding::Down),
            );
            format!(
                "This PRD requires up to {}; {} is available under this session limit. {} Choose a checked way to produce the PRD; complete originals remain saved.",
                required,
                available,
                squad_store::accounting::SESSION_LIMIT_SCOPE
            )
        } else {
            format!(
                "The full PRD does not fit the selected models. Each summary and smaller-stage option below was checked against its actual material, members, judge and remaining session funds. {} Complete originals remain saved.",
                squad_store::accounting::SESSION_LIMIT_SCOPE
            )
        };
        failure.text = Text::new(message).map_err(|_| StoreError::Unavailable)?;
        let current_bindings = self.bindings.clone();
        let limits =
            self.store.call(move |db| {
                let mut limits = serde_json::Map::new();
                for (nick, binding) in current_bindings {
                    let row: Option<(i64, String, Option<i64>)> = db.query_row(
                    "SELECT context_length,pricing_json,max_output FROM catalog WHERE slug=?",
                    [binding.model.as_str()],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                ).optional()?;
                    if let Some((context, pricing, output)) = row {
                        limits.insert(
                            nick,
                            serde_json::json!({
                                "model": binding.model,
                                "context": context,
                                "pricing": serde_json::from_str::<serde_json::Value>(&pricing)?,
                                "maxOutput": output,
                            }),
                        );
                    }
                }
                Ok(limits)
            })?;
        let state_key = squad_store::commit::digest(&(
            &source_for_state,
            failure.code,
            &limits,
            original_price.as_ref().map(|q| q.reserved_usd),
            &original_context,
        ))?;
        let quoted_failure = serde_json::json!({"code":failure.code,"originalText":original_text,"originalQuote":original_price,"bindings":self.bindings,"limits":limits});
        failure.recovery = Some(RecoveryDecision {
            options,
            details: serde_json::json!({"preStart":true,"savedFollowup":true,"prd":true,"disabled":disabled,"prdProgression":progression,"prdFreeScan":true,"savedFollowupSource":source_for_state,"quotedFailure":quoted_failure,"prdStateKey":state_key,"prdContextFailures":original_context}),
        });
        Ok(failure)
    }
}

#[cfg(test)]
mod display_tests {
    #[test]
    fn unavailable_context_reason_names_frozen_judge_model_and_bounds() {
        let mut error = super::super::error(
            squad_protocol::ErrorCode::CONTEXT_TOO_LARGE,
            "Synthetic context refusal",
        );
        error.recovery.as_mut().unwrap().details["contextFailures"] = serde_json::json!([{
            "member":"judge", "model":"fixture/frozen-judge", "step":"bass_ackwards_prd.merge",
            "requiredUpperBound":332044, "contextTokens":256000, "overBy":76044
        }]);
        let reason = super::checked_reason(&squad_store::StoreError::Refusal(Box::new(error)));
        assert!(reason.contains("judge (fixture/frozen-judge)"), "{reason}");
        assert!(reason.contains("combine build plans"), "{reason}");
        assert!(
            reason.contains("332044") && reason.contains("256000"),
            "{reason}"
        );
    }
}
