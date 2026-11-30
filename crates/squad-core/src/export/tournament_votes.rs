use squad_protocol::TournamentPeerRound;
use std::fmt::Write;
pub(super) fn render(out: &mut String, p: &TournamentPeerRound) {
    super::paragraph(
        out,
        &format!(
            "Jury: peers · {} actual voters · {}",
            p.actual_voters, p.rule
        ),
    );
    out.push_str(
        "| Entry | Score | Ballots | Median | Last-place votes |\n|---|---:|---:|---:|---:|\n",
    );
    for s in &p.scores {
        let _ = writeln!(
            out,
            "| {} | {:.3} | {} | {} | {} |",
            s.entrant,
            s.score,
            s.ballots,
            s.median.map_or_else(|| "—".into(), |v| format!("{v:.3}")),
            s.last_place_votes
        );
    }
    out.push_str("\n| Voter | Entry | Blind label | Score | Critique |\n|---|---|---|---:|---|\n");
    for b in &p.ballots {
        rows(out, b);
    }
    out.push('\n');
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
