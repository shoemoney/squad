use super::{heading, paragraph};
use squad_protocol::*;
use std::{collections::BTreeSet, fmt::Write};
pub(super) const ANSWER_MARKER: &str = "**Answer**";
pub(super) fn answer(out: &mut String, text: &str) {
    // Quote every line so model headings cannot become transcript section headers.
    let quoted = text
        .split('\n')
        .map(|line| format!("> {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    paragraph(out, &format!("{ANSWER_MARKER}\n{quoted}"));
}
pub(super) fn render(out: &mut String, payload: &EnvelopePayload) -> bool {
    match payload {
        EnvelopePayload::UsageRecord(u) if u.provider_metadata.contains_key("provider_error") => {
            if let Some(raw) = u.provider_metadata["provider_error"]["raw"].as_str() {
                heading(
                    out,
                    &format!(
                        "Provider diagnostic · {} · work {} · attempt {}",
                        u.model, u.work_id, u.attempt
                    ),
                );
                answer(out, raw);
            }
        }
        EnvelopePayload::TournamentSetup(s) => {
            super::banner(out, crate::banner::Banner::Tournament);
            heading(out, &format!("Tournament {}", s.contest_id));
            paragraph(out, &s.prompt);
            paragraph(
                out,
                &format!(
                    "Entrants: {} · {} · {} rounds",
                    s.entrants
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", "),
                    if s.jury == TournamentJury::Peers {
                        tournament_peer_jury(&s.judge_model, None)
                    } else {
                        format!("judge {}", s.judge_model)
                    },
                    s.total_rounds
                ),
            );
        }
        EnvelopePayload::TournamentPreflight(p) => {
            if p.base.settings["jury"] == "peers" {
                paragraph(
                    out,
                    &format!(
                        "Participants judging · {} voting calls · honorary judge only if needed",
                        p.base.settings["votingCalls"]
                    ),
                );
            }
            paragraph(
                out,
                &format!(
                    "Planned calls: {} · estimated ${:.4} · reserved ${:.4} {}",
                    p.base.estimate.model_calls,
                    p.base.estimate.estimated_usd,
                    p.base.estimate.reserved_usd,
                    if p.base.settings["jury"] == "peers" {
                        "including retries and optional tie/quorum judge calls"
                    } else {
                        "including retries and one replay per round"
                    }
                ),
            );
        }
        EnvelopePayload::TournamentState(s) => {
            if s.state == TournamentStatus::Answering {
                super::banner(
                    out,
                    crate::banner::Banner::TournamentRound {
                        round: s.round as usize,
                        remaining: s.survivors.len(),
                    },
                );
            }

            heading(
                out,
                &format!(
                    "Tournament {} · round {} · replay {}",
                    squad_protocol::human::label(&s.state),
                    s.round,
                    s.replay
                ),
            );
            if let Some(reason) = &s.terminal_reason {
                paragraph(out, reason);
            }
        }
        EnvelopePayload::TournamentEntry(e) => {
            heading(
                out,
                &format!(
                    "Round {} · replay {} · {} · attempt {}",
                    e.round, e.replay, e.entrant, e.generation.attempt
                ),
            );
            match &e.outcome {
                DebateTurnOutcome::Completed {
                    content,
                    finish_reason,
                    ..
                } => {
                    if *finish_reason == FinishReason::Length
                        && !content.starts_with("Cut off by output limit:")
                    {
                        answer(out, &format!("Cut off by output limit: {content}"));
                    } else {
                        answer(out, content);
                    }
                }
                DebateTurnOutcome::Forfeit { text, .. } => {
                    paragraph(out, &format!("Forfeit: {text}"))
                }
            }
        }
        EnvelopePayload::TournamentRanking(r) => {
            heading(
                out,
                &format!("Accepted ranking · round {} · replay {}", r.round, r.replay),
            );
            if let Some(peer) = &r.peer {
                super::tournament_votes::render(out, peer);
                let missing = super::tournament_votes::missing_votes(peer, r.round);
                if !missing.is_empty() {
                    paragraph(out, &format!("Missing votes: {missing}."));
                }
            }
            if let Some(peer) = &r.peer {
                for row in &r.ranking {
                    // A paragraph label keeps all entries inside the accepted-round section
                    // consumed by /save, while still separating the entry and critiques.
                    paragraph(
                        out,
                        &format!(
                            "**Round {} · {} · score {}**",
                            r.round,
                            row.nick,
                            super::tournament_votes::score(peer, &row.nick)
                                .unwrap_or_else(|| "forfeit".into())
                        ),
                    );
                    let critiques = super::tournament_votes::attributed_critiques(peer, &row.nick);
                    paragraph(
                        out,
                        if critiques.is_empty() {
                            "No peer critiques available."
                        } else {
                            &critiques
                        },
                    );
                    if let Some(judge) = super::tournament_votes::judge_critique(row) {
                        paragraph(out, &judge.replacen("Judge (", "Honorary judge (", 1));
                    }
                }
                if let Some(last) = r.ranking.last() {
                    paragraph(
                        out,
                        &format!(
                            "Eliminated: {} · {}",
                            last.nick,
                            super::tournament_votes::elimination(peer)
                        ),
                    );
                }
                return true;
            }
            for row in &r.ranking {
                paragraph(
                    out,
                    &format!(
                        "{}. {} · {} · {}{}",
                        row.rank,
                        row.nick,
                        r.peer
                            .as_ref()
                            .and_then(|p| p.scores.iter().find(|s| s.entrant == row.nick))
                            .map_or_else(
                                || row
                                    .score
                                    .map_or_else(|| "forfeit".into(), |s| format!("{s}/10")),
                                |s| format!("{:.3}/10 · {} ballots", s.score, s.ballots)
                            ),
                        row.critique.as_deref().unwrap_or("No critique (forfeit)"),
                        if row.rank == r.ranking.len() as u32 {
                            " · ELIMINATED"
                        } else {
                            ""
                        }
                    ),
                );
            }
        }
        EnvelopePayload::TournamentResult(r) => {
            if !r.survived {
                paragraph(
                    out,
                    &format!(
                        "Eliminated: {} · placement {}",
                        r.entrant, r.remaining_before
                    ),
                );
            }
        }
        EnvelopePayload::TournamentChampion(c) => {
            super::banner(out, crate::banner::Banner::Champion);
            heading(
                out,
                &format!("Champion: {} · trophies {}", c.champion, c.trophies),
            );
            for p in &c.placements {
                paragraph(out, &format!("{}. {}", p.placement, p.nick));
            }
        }
        EnvelopePayload::ContestReport(r) if r.data.get("peerBallot").is_some() => {
            if let Ok(ballot) =
                serde_json::from_value::<TournamentBallot>(r.data["peerBallot"].clone())
            {
                paragraph(
                    out,
                    &format!(
                        "Peer ballot · round {} · {} · {}",
                        r.data["round"],
                        ballot.voter,
                        ballot.failure.as_deref().unwrap_or("accepted")
                    ),
                );
                super::tournament_votes::ballot(out, &ballot);
            }
        }
        _ => return false,
    }
    true
}

/// Preserve critiques verbatim, interpreting comparison letters with the actual
/// accepted execution's map instead of guessing from winner/ranking order.
pub(super) fn comparison_legend(out: &mut String, labels: Option<&Vec<(String, MemberNick)>>) {
    let legend = labels.filter(|labels| !labels.is_empty()).map(|labels| {
        labels
            .iter()
            .map(|(label, nick)| format!("{label} = {nick}"))
            .collect::<Vec<_>>()
            .join("; ")
    });
    paragraph(out, &legend.map_or_else(
        || "Comparison labels: the stored round/replay map is unavailable; letter references in the supplied critiques cannot be resolved.".into(),
        |legend| format!("Comparison labels for this round and replay: {legend}."),
    ));
}

pub(super) fn has_comparison_reference(critique: &str) -> bool {
    regex::Regex::new(r"\b[A-Z]\b")
        .expect("constant blind comparison pattern")
        .is_match(critique)
}

/// Exact, ordered Tournament evidence, protected from prose formatting.
pub(super) fn verbatim_exchange(events: &[CommittedEnvelope], id: ContestId) -> String {
    let mut events = events
        .iter()
        .filter(|event| super::contest_id(&event.content) == Some(id))
        .collect::<Vec<_>>();
    events.sort_by_key(|event| event.commit.seq);
    let mut out = String::new();
    let mut reported = BTreeSet::new();
    let write_ballot = |out: &mut String, round: u32, ballot: &TournamentBallot| {
        let _ = writeln!(
            out,
            "Peer ballot · round {round} · {} · {}",
            ballot.voter,
            ballot.failure.as_deref().unwrap_or("accepted")
        );
        if let Some(response) = &ballot.response {
            for note in &response.ranking {
                if let Some((_, entrant)) =
                    ballot.labels.iter().find(|(label, _)| label == &note.label)
                {
                    let _ = writeln!(out, "@{entrant} · {}/10\n{}", note.score, note.critique);
                }
            }
        }
        out.push('\n');
    };
    for event in events {
        match &event.content {
            EnvelopePayload::TournamentEntry(entry) => {
                let _ = writeln!(
                    out,
                    "Round {} · replay {} · {} · attempt {}",
                    entry.round, entry.replay, entry.entrant, entry.generation.attempt
                );
                match &entry.outcome {
                    DebateTurnOutcome::Completed { content, .. } => {
                        let _ = writeln!(out, "{content}\n");
                    }
                    DebateTurnOutcome::Forfeit { text, .. } => {
                        let _ = writeln!(out, "Forfeit: {text}\n");
                    }
                }
            }
            EnvelopePayload::ContestReport(report) => {
                if let (Some(round), Some(ballot)) = (
                    report.data["round"]
                        .as_u64()
                        .and_then(|round| u32::try_from(round).ok()),
                    report.data.get("peerBallot").and_then(|value| {
                        serde_json::from_value::<TournamentBallot>(value.clone()).ok()
                    }),
                ) {
                    reported.insert((round, ballot.voter.clone()));
                    write_ballot(&mut out, round, &ballot);
                }
            }
            EnvelopePayload::TournamentRanking(ranking) => {
                if let Some(peer) = &ranking.peer {
                    for ballot in &peer.ballots {
                        if !reported.contains(&(ranking.round, ballot.voter.clone())) {
                            write_ballot(&mut out, ranking.round, ballot);
                        }
                    }
                }
                for row in &ranking.ranking {
                    let note = if ranking.peer.is_some() {
                        super::tournament_votes::judge_critique(row)
                    } else {
                        row.critique.as_deref()
                    };
                    if let Some(note) = note {
                        let _ = writeln!(
                            out,
                            "Round {} · @{} feedback\n{note}\n",
                            ranking.round, row.nick
                        );
                    }
                }
            }
            _ => {}
        }
    }
    out
}
