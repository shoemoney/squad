/// Fractional scores come from the committed peer tally, never an integer proxy.
pub(crate) fn score(rank: &super::Ranking) -> Option<String> {
    rank.peer_score.as_ref().map(|s| format!("score {s}"))
}
pub(crate) fn critique(
    peer: Option<&squad_protocol::TournamentPeerRound>,
    row: &squad_protocol::TournamentRank,
    first: bool,
) -> String {
    let text = row.critique.clone().unwrap_or_else(|| "forfeit".into());
    if first && let Some(p) = peer {
        let failures = p
            .ballots
            .iter()
            .filter_map(|b| {
                b.failure
                    .as_ref()
                    .map(|reason| format!("{}: {reason}", b.voter))
            })
            .collect::<Vec<_>>()
            .join("; ");
        return format!(
            "peers · {} actual voters · {}\n{}{}{}",
            p.actual_voters,
            p.rule,
            failures,
            if failures.is_empty() { "" } else { "\n" },
            text
        );
    }
    text
}

/// Compact, explicit outcomes fit the two-line room bar on narrow terminals.
pub(crate) fn decision(rule: &str) -> &'static str {
    if rule.starts_with("judge fallback") {
        "judge fallback (quorum)"
    } else if rule.contains("lower previous-round score") {
        "tie: prior score"
    } else if rule.contains("later roster order") {
        "tie: roster order"
    } else if rule.contains("tie-break: judge") {
        "tie: judge"
    } else if rule.contains("lower median") {
        "tie: lower median"
    } else if rule.contains("last-place votes") {
        "tie: last-place votes"
    } else if rule == "mean" {
        "mean"
    } else {
        "median"
    }
}
