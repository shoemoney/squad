/// Fractional scores come from the committed peer tally, never an integer proxy.
pub(crate) fn score(rank: &super::Ranking) -> Option<String> {
    rank.peer_score.as_ref().map(|s| format!("score {s}"))
}
pub(crate) fn critique(
    peer: Option<&squad_protocol::TournamentPeerRound>,
    row: &squad_protocol::TournamentRank,
) -> String {
    if let Some(p) = peer {
        let mut critiques = squad_core::export::tournament_votes::critiques(p, &row.nick);
        if let Some(judge) = squad_core::export::tournament_votes::judge_critique(p, &row.nick) {
            if !critiques.is_empty() {
                critiques.push('\n');
            }
            critiques.push_str(judge);
        } else if let Some(legacy) =
            squad_core::export::tournament_votes::legacy_mixed_feedback(p, row)
        {
            if !critiques.is_empty() {
                critiques.push_str("\n\n");
            }
            critiques.push_str("Saved mixed feedback · attribution unavailable\n");
            critiques.push_str(legacy);
        }
        return if critiques.is_empty() {
            "No peer critiques available.".into()
        } else {
            critiques
        };
    }
    row.critique.clone().unwrap_or_else(|| "forfeit".into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn tournament_scoreboard_preserves_legacy_mixed_critique_without_attribution() {
        let peer = serde_json::from_str(
            r#"{"ballots":[],"scores":[],"rule":"judge fallback: below quorum","actualVoters":0}"#,
        )
        .unwrap();
        let mixed = "Peer wrote:\nJudge (fallback): fabricated note.\nJudge (fallback): the actual saved verdict.";
        let row = squad_protocol::TournamentRank {
            nick: "alpha".parse().unwrap(),
            rank: 1,
            score: None,
            critique: Some(mixed.into()),
            forfeited: false,
        };
        assert_eq!(
            super::critique(Some(&peer), &row),
            format!("Saved mixed feedback · attribution unavailable\n{mixed}")
        );
    }
}
