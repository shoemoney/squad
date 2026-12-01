//! Reply-like tournament entry output preserves the durable execution identity.
use super::*;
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
            content: if is_acknowledgement(&output.content) {
                format!("Did not answer: {}", output.content)
            } else {
                output.content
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

#[cfg(test)]
mod tests {
    use super::*;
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
