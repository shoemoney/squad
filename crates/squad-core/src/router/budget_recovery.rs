//! Affordable saved-follow-up choices derived from the admission planner.
use super::*;
use rusqlite::OptionalExtension;
use squad_protocol::human_money::{self, Rounding};
impl Router {
    pub(super) fn checked_saved_quote(&mut self, source: SavedFollowup) -> Result<DebateEstimate> {
        match self
            .process_request(
                Request::FollowupQuote {
                    request_id: EventId::new(),
                    source,
                },
                None,
                None,
                None,
            )?
            .result
        {
            RequestResult::Internal(InternalResult::FollowupQuote { estimate, .. }) => Ok(estimate),
            RequestResult::Rejected { error, .. } => Err(StoreError::Refusal(Box::new(error))),
            _ => Err(StoreError::Unavailable),
        }
    }
    fn quote_saved(&mut self, source: SavedFollowup) -> Option<DebateEstimate> {
        self.checked_saved_quote(source).ok()
    }
    pub(super) fn followup_budget_recovery(
        &mut self,
        _id: EventId,
        source: SavedFollowup,
        mut failure: ErrorPayload,
    ) -> Result<ErrorPayload> {
        if source.mode == FollowupMode::Prd {
            return self.prd_recovery(source, failure);
        }
        let Some(quote) = self.quote_saved(source.clone()) else {
            return Ok(failure);
        };
        let mut fitted = source;
        let mut estimate = quote.clone();
        let minimum = if fitted.mode == FollowupMode::NegativeNancy {
            1
        } else {
            3
        };
        while estimate.reserved_usd > estimate.remaining_usd && fitted.participants.len() > minimum
        {
            let mut best: Option<(SavedFollowup, DebateEstimate)> = None;
            for excluded in &fitted.participants {
                let mut candidate = fitted.clone();
                candidate.participants.retain(|n| n != excluded);
                if candidate.leader.as_ref() == Some(excluded) {
                    candidate.leader = candidate.participants.first().cloned();
                }
                if let Some(price) = self.quote_saved(candidate.clone())
                    && best
                        .as_ref()
                        .is_none_or(|(_, p)| price.reserved_usd < p.reserved_usd)
                {
                    best = Some((candidate, price));
                }
            }
            let Some((candidate, price)) = best else {
                break;
            };
            fitted = candidate;
            estimate = price;
        }
        let fits = estimate.reserved_usd <= estimate.remaining_usd;
        let [alternative_display, _] = human_money::compare_usd(
            (estimate.reserved_usd, Rounding::Up),
            (estimate.remaining_usd, Rounding::Down),
        );
        let suggested = self
            .daily_max
            .saturating_add(
                squad_store::accounting::reservation_micros(
                    (quote.reserved_usd - quote.remaining_usd).max(0.),
                )
                .unwrap_or(i64::MAX),
            )
            .saturating_add(9_999)
            / 10_000
            * 10_000;
        let [required_display, remaining_display] = human_money::compare_usd(
            (quote.reserved_usd, Rounding::Up),
            (quote.remaining_usd, Rounding::Down),
        );
        let (initial_cost, alternative_cost) = if fitted.mode == FollowupMode::TournamentRematch {
            ("initially reserves up to", "initial reserve")
        } else {
            ("may cost up to", "at most")
        };
        failure.text = Text::new(format!(
            "This step {initial_cost} {}; {} is left of the {} session limit. {}",
            required_display,
            remaining_display,
            human_money::micros(self.daily_max, Rounding::Up),
            squad_store::accounting::SESSION_LIMIT_SCOPE
        ))
        .map_err(|_| StoreError::Unavailable)?;
        failure.recovery = Some(RecoveryDecision {
            options: vec![
                RecoveryOption {
                    entry_tokens: None,
                    key: "1".into(),
                    label: if fits {
                        format!(
                            "Run with {} ({alternative_cost} {}) (recommended)",
                            fitted
                                .participants
                                .iter()
                                .map(ToString::to_string)
                                .collect::<Vec<_>>()
                                .join(", "),
                            alternative_display
                        )
                    } else {
                        "Choose cheaper models; no current subset fits (recommended)".into()
                    },
                    selected: true,
                    action: if fits {
                        RecoveryAction::Submit
                    } else {
                        RecoveryAction::Models
                    },
                    draft: if fits {
                        Some(serde_json::to_string(&fitted)?)
                    } else {
                        None
                    },
                },
                RecoveryOption {
                    entry_tokens: None,
                    key: "2".into(),
                    label: format!(
                        "Raise session limit to {}",
                        human_money::micros(suggested, Rounding::Up)
                    ),
                    selected: false,
                    action: RecoveryAction::RaiseLimit,
                    draft: Some(suggested.to_string()),
                },
                RecoveryOption {
                    entry_tokens: None,
                    key: "Esc".into(),
                    label: "Go back to the saved result".into(),
                    selected: false,
                    action: RecoveryAction::Cancel,
                    draft: None,
                },
            ],
            details: serde_json::json!({"preStart":true,"budget":true,"likelyUsd":quote.estimated_usd,"reservedUsd":quote.reserved_usd,"remainingUsd":quote.remaining_usd}),
        });
        Ok(failure)
    }
}

impl Router {
    /// Speculative admission checks all rules together: syntax/member minimum,
    /// model context/output support, and the current remaining daily budget.
    pub(super) fn followup_input_recovery(
        &mut self,
        source: SavedFollowup,
        mut failure: ErrorPayload,
    ) -> Result<ErrorPayload> {
        if source.mode == FollowupMode::Prd
            && matches!(
                failure.code,
                ErrorCode::CONTEXT_TOO_LARGE
                    | ErrorCode::MODEL_UNAVAILABLE
                    | ErrorCode::MODEL_CATALOG_UNAVAILABLE
                    | ErrorCode::MODEL_PARAMETER_UNSUPPORTED
                    | ErrorCode::COST_UNKNOWN
            )
        {
            return self.prd_recovery(source, failure);
        }
        let contextual = failure.code == ErrorCode::CONTEXT_TOO_LARGE;
        let context_failures = failure
            .recovery
            .as_ref()
            .map(|r| r.details["contextFailures"].clone())
            .unwrap_or_default();
        let mut options = Vec::new();
        let mut disabled = serde_json::Map::new();
        if contextual {
            let smallest = source
                .participants
                .iter()
                .filter_map(|nick| {
                    let model = self.bindings.get(nick.as_str())?.model.to_string();
                    let size = self
                        .store
                        .call(move |db| {
                            Ok(db.query_row(
                                "SELECT context_length FROM catalog WHERE slug=?",
                                [model],
                                |r| r.get::<_, i64>(0),
                            )?)
                        })
                        .ok()?;
                    Some((size, nick.clone()))
                })
                .min_by_key(|(size, _)| *size)
                .map(|(_, nick)| nick);
            let mut candidates = Vec::new();
            if let Some(smallest) = smallest {
                let mut without = source.clone();
                without.participants.retain(|n| n != &smallest);
                if without.leader.as_ref() == Some(&smallest) {
                    without.leader = without.participants.first().cloned();
                }
                candidates.push((format!("Run without {smallest}"), without));
            }
            if !source.summary {
                let mut summary = source.clone();
                summary.summary = true;
                candidates.insert(
                    0,
                    (
                        "Use an extractive summary (partial coverage; context-sized stages)".into(),
                        summary,
                    ),
                );
            }
            // Replace undersized seats with larger-context members already in this
            // room and the same free/paid class. Every resulting roster is quoted.
            {
                let bindings = self.bindings.clone();
                let roster = self.roster.clone();
                let mut seats =
                    self.store.call(move |db| {
                        let mut seats = Vec::new();
                        for nick in roster {
                            if let Some(binding) = bindings.get(nick.as_str()) {
                                let row: Option<(i64, String)> = db.query_row(
                                "SELECT context_length,pricing_json FROM catalog WHERE slug=?",
                                [binding.model.as_str()],
                                |r| Ok((r.get(0)?, r.get(1)?)),
                            ).optional()?;
                                if let Some((size, pricing)) = row
                                    && let Ok(pricing) =
                                        serde_json::from_str::<serde_json::Value>(&pricing)
                                {
                                    seats.push((nick, size, pricing_is_free(&pricing)));
                                }
                            }
                        }
                        Ok(seats)
                    })?;
                seats.sort_by_key(|(_, size, _)| std::cmp::Reverse(*size));
                let mut larger = source.clone();
                larger.summary = true;
                let mut occupied: std::collections::BTreeSet<_> =
                    larger.participants.iter().cloned().collect();
                for nick in &mut larger.participants {
                    let Some((_, size, free)) = seats.iter().find(|(n, ..)| n == nick) else {
                        continue;
                    };
                    if let Some((replacement, ..)) = seats.iter().find(|(n, context, class)| {
                        !occupied.contains(n) && context > size && class == free
                    }) {
                        occupied.remove(nick);
                        occupied.insert(replacement.clone());
                        *nick = replacement.clone();
                    }
                }
                if larger.participants != source.participants {
                    larger.leader = larger.participants.first().cloned();
                    candidates.push((
                        "Use a summary with larger-context room members".into(),
                        larger,
                    ));
                }
            }
            for (label, candidate) in candidates {
                let reason = match self.checked_saved_quote(candidate.clone()) {
                    Ok(q) if q.reserved_usd <= q.remaining_usd => None,
                    Ok(_) => Some("Exceeds the remaining session limit".to_owned()),
                    Err(_)
                        if candidate.participants.len()
                            < if candidate.mode == FollowupMode::NegativeNancy {
                                1
                            } else {
                                3
                            } =>
                    {
                        Some("This step needs at least three members".to_owned())
                    }
                    Err(error) => Some(
                        match error.domain_code() {
                            Some(ErrorCode::CONTEXT_TOO_LARGE) => {
                                "This version still exceeds a selected member or judge's context"
                            }
                            Some(ErrorCode::MODEL_UNAVAILABLE) => {
                                "A selected member or judge is unavailable"
                            }
                            Some(ErrorCode::MODEL_PARAMETER_UNSUPPORTED) => {
                                "A selected model cannot supply this step's required output"
                            }
                            _ => "This version cannot start with the current model settings",
                        }
                        .to_owned(),
                    ),
                };
                let index = options.len();
                if let Some(reason) = &reason {
                    disabled.insert(index.to_string(), reason.clone().into());
                }
                options.push(RecoveryOption {
                    entry_tokens: None,
                    key: (index + 1).to_string(),
                    label: if let Some(reason) = &reason {
                        format!("{label} — unavailable: {reason}")
                    } else {
                        label
                    },
                    selected: reason.is_none()
                        && options.iter().all(|o: &RecoveryOption| !o.selected),
                    action: RecoveryAction::Submit,
                    draft: Some(serde_json::to_string(&candidate)?),
                });
            }
            failure.text = Text::new("The saved material does not fit every model for this step. Choose a checked alternative below; the full material remains stored.").map_err(|_| StoreError::Unavailable)?;
        }
        let needs_models = matches!(
            failure.code,
            ErrorCode::CONTEXT_TOO_LARGE
                | ErrorCode::MODEL_UNAVAILABLE
                | ErrorCode::MODEL_PARAMETER_UNSUPPORTED
                | ErrorCode::MODEL_CATALOG_UNAVAILABLE
                | ErrorCode::COST_UNKNOWN
        );
        let forward_selected = needs_models && !options.iter().any(|o| o.selected);
        options.push(RecoveryOption {
            entry_tokens: None,
            key: "m".into(),
            label: "Choose different models".into(),
            selected: forward_selected,
            action: RecoveryAction::Models,
            draft: None,
        });
        options.push(RecoveryOption {
            entry_tokens: None,
            key: "e".into(),
            label: "Edit a fresh brief; keep the saved result".into(),
            selected: !options.iter().any(|o| o.selected),
            action: RecoveryAction::Edit,
            draft: Some(source.mode.editor_prefix().into()),
        });
        options.push(RecoveryOption {
            entry_tokens: None,
            key: "q".into(),
            label: "Back to the saved result".into(),
            selected: false,
            action: RecoveryAction::Cancel,
            draft: None,
        });
        failure.recovery = Some(RecoveryDecision {
            options,
            details: serde_json::json!({"preStart":true,"savedFollowup":true,"disabled":disabled,"contextFailures":context_failures}),
        });
        Ok(failure)
    }
}
