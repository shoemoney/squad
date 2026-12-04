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

/// Only short, purely procedural responses qualify; short task answers pass.
pub fn is_acknowledgement(text: &str) -> bool {
    if text.len() > 500 || text.split_whitespace().count() > 65 {
        return false;
    }
    let text = text.to_lowercase().replace('’', "'");
    let clauses = text
        .split(['!', ';', '\n'])
        .flat_map(|s| s.split(". "))
        .map(|s| s.trim().trim_end_matches('.'))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    !clauses.is_empty()
        && clauses.iter().all(|s| {
            matches!(
                *s,
                "noted"
                    | "received"
                    | "understood"
                    | "acknowledged"
                    | "ready"
                    | "ok"
                    | "okay"
                    | "i will"
                    | "i'm ready"
                    | "i am ready"
                    | "received the tournament result"
            ) || ["i'm ready for round ", "i am ready for round "]
                .iter()
                .any(|prefix| {
                    s.strip_prefix(prefix).is_some_and(|round| {
                        !round.is_empty() && round.chars().all(|c| c.is_ascii_digit())
                    })
                })
                || (s.starts_with("i survived round ")
                    && s.contains("next round")
                    && s.contains("critique"))
                || ((s.starts_with("i will ") || s.starts_with("i'll "))
                    && (s.contains("next round") || s.contains("next task"))
                    && (s.contains("critique") || s.contains("feedback") || s.contains("ready")))
        })
}

/// A substantial shrink is evidence only when the text also defers the task.
pub fn is_non_answer(text: &str, previous: Option<&str>) -> bool {
    if is_acknowledgement(text) {
        return true;
    }
    let words = text.split_whitespace().count();
    let Some(previous) = previous else {
        return false;
    };
    if words == 0 || words.saturating_mul(3) >= previous.split_whitespace().count() {
        return false;
    }
    let text = text.to_lowercase().replace('’', "'");
    let future = [
        "next prompt",
        "next task",
        "next entry task",
        "when the prompt",
        "when you provide",
        "once you provide",
        "when it arrives",
        "await the",
        "awaiting the",
        "next round",
        "ready for round",
    ]
    .iter()
    .filter_map(|phrase| text.find(phrase))
    .min();
    let acknowledgement = [
        "noted",
        "received",
        "acknowledged",
        "understood",
        "ready for round",
        "ready to",
        "i will",
        "i'll",
        "i am prepared",
        "i'm prepared",
    ]
    .iter()
    .any(|phrase| text.contains(phrase));
    // Concrete plan structure is an attempt, even if it promises later refinement.
    let concrete = ["milestone 1", "phase 1:", "week 1:", "- [ ]", "```"]
        .iter()
        .any(|phrase| text.contains(phrase));
    let numbered_answer = text.match_indices("1. ").find_map(|(at, _)| {
        text[..at]
            .rsplit('\n')
            .next()
            .is_some_and(|prefix| prefix.trim().is_empty())
            .then_some(at)
    });
    let answer_before_deferral = numbered_answer
        .zip(future)
        .is_some_and(|(answer, future)| answer < future);
    future.is_some() && acknowledgement && !concrete && !answer_before_deferral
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relative_shrink_requires_future_work_language() {
        let previous = "A complete deliverable with milestones and verification. ".repeat(100);
        for words in [9, 35, 93, 189, 23] {
            let mut text = "Noted; ready for round two; next prompt requested now"
                .split_whitespace()
                .take(words)
                .collect::<Vec<_>>();
            while text.len() < words {
                text.push("acknowledged");
            }
            let text = text.join(" ");
            assert_eq!(text.split_whitespace().count(), words);
            assert!(is_non_answer(&text, Some(&previous)), "{words}: {text}");
        }
        for text in [
            "Use stderr.",
            "Deploy in stages, verify each stage, and roll back on errors.",
            "Milestone 1: ship diagnostics. I will refine this when the next prompt arrives.",
        ] {
            assert!(!is_non_answer(text, Some(&previous)), "{text}");
        }
        let numbered_promise = format!(
            "Received. When the next prompt arrives I will:\n1. incorporate the critique.\n2. produce the plan. {}",
            "Feedback acknowledged. ".repeat(80)
        );
        assert!(is_non_answer(&numbered_promise, Some(&previous)));
        let round_notice = format!(
            "Received the result for round 1. I will revise the plan when the next prompt arrives. {}",
            "Feedback acknowledged. ".repeat(80)
        );
        assert!(is_non_answer(&round_notice, Some(&previous)));
        assert!(!is_non_answer(
            "1. Print errors to stderr. 2. Exit nonzero. I will refine this when the next prompt arrives.",
            Some(&previous)
        ));
        let long = format!(
            "I will answer when the next prompt arrives. {}",
            "acknowledged ".repeat(100)
        );
        let same_size = long.clone();
        assert!(!is_non_answer(&long, Some(&same_size)));
        assert!(!is_non_answer(&long, None));
    }
    #[test]
    fn detects_only_bare_acknowledgements() {
        for text in [
            "Noted.",
            "Received the tournament result; I'm ready for round 2.",
            "Noted. I survived round 1 (rank 1 of remaining entrants, score 8.5/10) and will apply the critique to the next round’s entry task.",
            "I will apply the feedback in the next round.",
        ] {
            assert!(is_acknowledgement(text), "{text}");
        }
        for text in [
            "Use stderr.",
            "42",
            "I will print errors to stderr.",
            "Noted. Include the failed command and a fix.",
            "Ready meals save time.",
            "Received packets must be validated.",
        ] {
            assert!(!is_acknowledgement(text), "{text}");
        }
    }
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

/// Admit the one reminder after a completed contest answer. Tournament entries and
/// Nancy attacks share the same attempt identity, reservation and router gate.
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
