use squad_protocol::{MemberNick, TournamentPeerRound};
use std::fmt::Write;
/// Score precision expands only when one decimal would conceal a difference.
pub fn score(p: &TournamentPeerRound, nick: &MemberNick) -> Option<String> {
    let s = p.scores.iter().find(|s| &s.entrant == nick)?;
    let precision = [1, 2, 3, 6]
        .into_iter()
        .find(|digits| {
            !p.scores.iter().any(|other| {
                other.score != s.score
                    && format!("{:.*}", *digits, other.score) == format!("{:.*}", *digits, s.score)
            })
        })
        .unwrap_or(6);
    Some(format!("{:.*}/10", precision, s.score))
}
/// Explain round participation without suggesting every voter scored itself.
pub fn participation(p: &TournamentPeerRound) -> String {
    let counts: std::collections::BTreeSet<_> = p.scores.iter().map(|s| s.ballots).collect();
    let coverage = if counts.len() == 1 {
        format!(
            "Each entry received {} score{}; voters never score themselves.",
            counts.first().copied().unwrap_or(0),
            if counts.first() == Some(&1) { "" } else { "s" }
        )
    } else {
        "Voters score other entries, never their own; unavailable ballots are excluded.".into()
    };
    format!(
        "Participants judging: {} valid ballot{}. {coverage} Scores use {}.",
        p.actual_voters,
        if p.actual_voters == 1 { "" } else { "s" },
        p.rule.split(';').next().unwrap_or(&p.rule)
    )
}
/// Public participation gaps belong in the result, including earlier rounds.
pub fn missing_votes(p: &TournamentPeerRound, round: u32) -> String {
    p.ballots
        .iter()
        .filter(|b| b.response.is_none())
        .map(|b| {
            let cause = b.failure.as_deref().unwrap_or("");
            let reason = if cause.starts_with("its ")
                || cause.starts_with("it ")
                || cause.starts_with("the connection")
            {
                cause
            } else if cause.contains("TIMEOUT") {
                "ran out of time"
            } else if cause.contains("INVALID") {
                "returned a vote that could not be used"
            } else if cause.contains("429") || cause.contains("RATE_LIMITED") {
                "was rate limited"
            } else {
                "could not return a usable vote"
            };
            format!(
                "{} did not vote in round {round}: {reason}; the other valid votes count",
                b.voter
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}
pub fn elimination(p: &TournamentPeerRound) -> String {
    if p.rule == "mean" || p.rule == "median" {
        format!("lowest {}", p.rule)
    } else {
        p.rule
            .replace("judge fallback", "honorary judge fallback")
            .replace("tie-break: judge", "tie-break: honorary judge")
    }
}
/// Use the committed ballot critiques, omitting the duplicated aggregate prefix.
pub fn critiques(p: &TournamentPeerRound, nick: &MemberNick) -> String {
    p.ballots
        .iter()
        .enumerate()
        .filter_map(|(i, b)| {
            let label = &b.labels.iter().find(|(_, n)| n == nick)?.0;
            let row = b
                .response
                .as_ref()?
                .ranking
                .iter()
                .find(|r| &r.label == label)?;
            Some(format!("Voter {}: {}", i + 1, row.critique))
        })
        .collect::<Vec<_>>()
        .join("\n")
}
/// The accepted ranking also carries an optional judge's fallback/tie critique.
pub fn judge_critique<'a>(peer: &'a TournamentPeerRound, entrant: &MemberNick) -> Option<&'a str> {
    peer.honorary_critiques.get(entrant).map(String::as_str)
}
/// Older rounds stored the peer and judge text in one field. Preserve it
/// without guessing which writer produced any particular line.
pub fn legacy_mixed_feedback<'a>(
    peer: &TournamentPeerRound,
    row: &'a squad_protocol::TournamentRank,
) -> Option<&'a str> {
    (peer.honorary_critiques.is_empty()
        && !peer.rule.contains("unavailable")
        && (peer.rule.starts_with("judge fallback") || peer.rule.contains("tie-break: judge")))
    .then_some(row.critique.as_deref())
    .flatten()
}

pub(super) fn attributed_critiques(p: &TournamentPeerRound, nick: &MemberNick) -> String {
    p.ballots
        .iter()
        .filter_map(|b| {
            let label = &b.labels.iter().find(|(_, n)| n == nick)?.0;
            let row = b
                .response
                .as_ref()?
                .ranking
                .iter()
                .find(|r| &r.label == label)?;
            Some(format!(
                "- {} · blind Entry {} · {}/10: {}",
                b.voter, label, row.score, row.critique
            ))
        })
        .collect::<Vec<_>>()
        .join("\n")
}
pub(super) fn render(out: &mut String, p: &TournamentPeerRound) {
    super::paragraph(out, &participation(p));
    for b in &p.ballots {
        if let Some(reason) = &b.failure {
            super::paragraph(out, &format!("Ballot unavailable · {}: {reason}", b.voter));
        }
    }
}
pub(super) fn ballot(out: &mut String, b: &squad_protocol::TournamentBallot) {
    out.push_str("\n| Voter | Entry | Blind label | Score | Critique |\n|---|---|---|---:|---|\n");
    rows(out, b);
    out.push('\n');
}
fn rows(out: &mut String, b: &squad_protocol::TournamentBallot) {
    if let Some(r) = &b.response {
        for row in &r.ranking {
            if let Some((_, n)) = b.labels.iter().find(|(l, _)| l == &row.label) {
                let _ = writeln!(
                    out,
                    "| {} | {} | Entry {} | {} | {} |",
                    b.voter,
                    n,
                    row.label,
                    row.score,
                    row.critique.replace('|', "\\|").replace(['\n', '\r'], " ")
                );
            }
        }
    } else {
        let _ = writeln!(
            out,
            "| {} | — | — | — | {} |",
            b.voter,
            b.failure.as_deref().unwrap_or("no ballot")
        );
    }
}
