//! Affordable saved-follow-up choices derived from the admission planner.
use super::*;
impl Router {
    fn quote_saved(&mut self, source: SavedFollowup) -> Option<DebateEstimate> {
        match self
            .process_request(
                Request::FollowupQuote {
                    request_id: EventId::new(),
                    source,
                },
                None,
            )
            .ok()?
            .result
        {
            RequestResult::Internal(InternalResult::FollowupQuote { estimate }) => Some(estimate),
            _ => None,
        }
    }
    pub(super) fn followup_budget_recovery(
        &mut self,
        _id: EventId,
        source: SavedFollowup,
        mut failure: ErrorPayload,
    ) -> Result<ErrorPayload> {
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
        let suggested = self
            .daily_max
            .saturating_add(
                ((quote.reserved_usd - quote.remaining_usd).max(0.) * 1e6).ceil() as i64,
            )
            .saturating_add(9_999)
            / 10_000
            * 10_000;
        failure.text = Text::new(format!(
            "This step may cost up to ${:.2}; ${:.2} is left of today's ${:.2} limit.",
            (quote.reserved_usd * 100.).ceil() / 100.,
            (quote.remaining_usd * 100.).floor() / 100.,
            self.daily_max as f64 / 1e6
        ))
        .map_err(|_| StoreError::Unavailable)?;
        failure.recovery = Some(RecoveryDecision {
            options: vec![
                RecoveryOption {
                    entry_tokens: None,
                    key: "1".into(),
                    label: if fits {
                        format!(
                            "Run with {} (at most ${:.2})",
                            fitted
                                .participants
                                .iter()
                                .map(ToString::to_string)
                                .collect::<Vec<_>>()
                                .join(", "),
                            (estimate.reserved_usd * 100.).ceil() / 100.
                        )
                    } else {
                        "Choose cheaper models; no current subset fits".into()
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
                    label: format!("Raise today's limit to ${:.2}", suggested as f64 / 1e6),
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
