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
        }
        return if critiques.is_empty() {
            "No peer critiques available.".into()
        } else {
            critiques
        };
    }
    row.critique.clone().unwrap_or_else(|| "forfeit".into())
}
