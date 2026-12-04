//! Reply-like tournament entry output preserves the durable execution identity.
use super::*;
/// Generation budget grows with the admitted visible allowance: 5–10 minutes.
pub fn generation_timeout_ms(visible_tokens: u32) -> u64 {
    (600_000 * u64::from(visible_tokens.min(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS)))
        .div_ceil(u64::from(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS))
        .max(constants::TOTAL_TIMEOUT_MS)
}

pub fn entry(
    grant: &ExecutionGrant,
    entrant: MemberNick,
    output: StreamOutput,
) -> Result<EnvelopePayload, ReaderError> {
    Ok(EnvelopePayload::TournamentEntry(TournamentEntry {
        generation: identity(grant),
        contest_id: grant.work.contest_id.ok_or(ReaderError::NotRunnable)?,
        round: grant.work.round.ok_or(ReaderError::NotRunnable)?,
        replay: grant.work.replay.ok_or(ReaderError::NotRunnable)?,
        entrant,
        outcome: DebateTurnOutcome::Completed {
            content: {
                let text = output.content;
                if output.finish_reason == FinishReason::Length {
                    format!("Cut off by output limit: {text}")
                } else {
                    text
                }
            },
            model: grant.binding.model.clone(),
            finish_reason: output.finish_reason,
            usage: output.usage,
        },
    }))
}

pub async fn previous_entry(
    context: &AgentContext,
    grant: &ExecutionGrant,
) -> Result<Option<String>, ReaderError> {
    let history =
        crate::context::read_history(context, grant)
            .await
            .map_err(|error| match error {
                crate::context::ContextError::Reader(error) => error,
                crate::context::ContextError::InvalidWork
                | crate::context::ContextError::TooLarge { .. } => ReaderError::NotRunnable,
            })?;
    Ok(history.iter().rev().find(|entry| matches!(&entry.meta,
        HistoryMetadata::Attributed { author: Actor::Member(nick), projection_key, .. }
            if grant.owner == ExecutorKey::Member(nick.clone()) && projection_key.as_str() == "tournament.entry"))
        .map(|entry| entry.content.clone()))
}

/// Admit one bounded structural repair of a completed contest output. Callers
/// must supply an encoded-size/schema failure, never infer it from reply wording.
/// Tournament entries and Nancy attacks share the same reservation and router gate.
pub async fn remind_completed_answer(
    context: &AgentContext,
    grant: &ExecutionGrant,
    input_tokens: Option<u64>,
) -> Result<ExecutionGrant, ReaderError> {
    if grant.work.attempt != 1
        || grant.work.round.is_none()
        || !matches!(
            grant.work.kind,
            WorkKind::Reply | WorkKind::NegativeNancyAttack
        )
    {
        return Err(ReaderError::Forbidden);
    }
    crate::worker::start_attempt_sized(context, grant, 2, input_tokens).await
}

#[cfg(test)]
mod deadline_tests {
    use super::*;
    #[test]
    fn entry_budget_scales_with_visible_allowance_and_keeps_the_floor() {
        for (tokens, millis) in [
            (1, 300_000),
            (2048, 300_000),
            (4096, 300_000),
            (6144, 450_000),
            (8192, 600_000),
        ] {
            assert_eq!(generation_timeout_ms(tokens), millis);
        }
    }
}
