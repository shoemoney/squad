use super::{heading, paragraph};
use squad_protocol::human_money::{self, Rounding};
use squad_protocol::*;
use std::{collections::BTreeMap, fmt::Write};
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
            heading(out, "Tournament");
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
                    "Planned calls: {} · estimate {} · ceiling {} {}",
                    p.base.estimate.model_calls,
                    human_money::usd(p.base.estimate.estimated_usd, Rounding::Nearest),
                    human_money::usd(p.base.estimate.reserved_usd, Rounding::Up),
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
                paragraph(out, &squad_protocol::human::label(reason));
                super::terminal_reason_archive(out, reason);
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
                    if let Some(judge) = super::tournament_votes::judge_critique(peer, &row.nick) {
                        paragraph(out, &judge.replacen("Judge (", "Honorary judge (", 1));
                    } else if let Some(legacy) =
                        super::tournament_votes::legacy_mixed_feedback(peer, row)
                    {
                        paragraph(out, "Saved mixed feedback · attribution unavailable");
                        super::readable::verbatim(out, legacy);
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

/// The saved, human-readable evidence for one event. The session log uses
/// these same records, so the ballot order and author attribution agree.
pub(crate) fn evidence(event: &CommittedEnvelope) -> String {
    let mut out = String::new();
    match &event.content {
        EnvelopePayload::UserMessage(message) => {
            let _ = writeln!(out, "## {}\n", event.base.sender);
            super::readable::verbatim(&mut out, &message.body);
        }
        EnvelopePayload::MessageFinal(message) => {
            let _ = writeln!(out, "## {}\n", event.base.sender);
            super::readable::verbatim(&mut out, &message.content);
        }
        EnvelopePayload::DebateTurn(turn) => {
            let _ = writeln!(out, "## Debate round {} · @{}\n", turn.round, turn.speaker);
            match &turn.outcome {
                DebateTurnOutcome::Completed { content, .. } => {
                    super::readable::verbatim(&mut out, content)
                }
                DebateTurnOutcome::Forfeit { text, .. } => {
                    super::readable::verbatim(&mut out, text.as_str())
                }
            }
        }
        EnvelopePayload::CaseRuling(ruling) => {
            let _ = writeln!(out, "## Judge · {}\n", ruling.completed.model);
            super::readable::verbatim(&mut out, ruling.content.as_str());
        }
        EnvelopePayload::CaseOpened(case)
            if let CaseMaterial::Tournament { material } = &case.material =>
        {
            let _ = writeln!(
                out,
                "## Round {} · Judge {} started reviewing submissions\n",
                material.round, case.judge_model
            );
        }
        EnvelopePayload::TournamentSetup(setup) => {
            let scoring = if setup.jury == TournamentJury::Peers {
                tournament_peer_jury(&setup.judge_model, None)
            } else {
                format!("Judge: {}", setup.judge_model)
            };
            let _ = writeln!(
                out,
                "## Tournament · {} rounds · {scoring}\n",
                setup.total_rounds
            );
        }
        EnvelopePayload::TournamentState(state) => {
            let _ = writeln!(
                out,
                "## Tournament · Round {} · {} left · {}\n",
                state.round,
                state.survivors.len(),
                human::label(&state.state)
            );
        }
        EnvelopePayload::TournamentEntry(entry) => {
            let _ = writeln!(
                out,
                "## Round {} · replay {} · {} · attempt {}\n",
                entry.round, entry.replay, entry.entrant, entry.generation.attempt
            );
            match &entry.outcome {
                DebateTurnOutcome::Completed {
                    content,
                    finish_reason,
                    usage,
                    ..
                } => {
                    super::readable::verbatim(&mut out, content);
                    let _ = writeln!(
                        out,
                        "{}\n",
                        entry_diagnostics(entry.generation.attempt, Some(finish_reason))
                    );
                    if let Some(usage) = usage {
                        let _ = writeln!(out, "{}\n", entry_usage(usage));
                    }
                }
                DebateTurnOutcome::Forfeit { reason_code, text } => {
                    let _ = writeln!(out, "Forfeit · interrupted submission · {reason_code:?}\n");
                    super::readable::verbatim(&mut out, text.as_str());
                    let _ = writeln!(
                        out,
                        "{}\n",
                        entry_diagnostics(entry.generation.attempt, None)
                    );
                }
            }
        }
        EnvelopePayload::ContestReport(report) => {
            if let Some(labels) = honorary_judge_labels(report) {
                let _ = writeln!(out, "## {labels}\n");
            }
            if let (Some(round), Some(ballot)) = (
                report.data["round"].as_u64(),
                report.data.get("peerBallot").and_then(|value| {
                    serde_json::from_value::<TournamentBallot>(value.clone()).ok()
                }),
            ) {
                ballot_evidence(
                    &mut out,
                    round,
                    report.data["replay"].as_u64().unwrap_or(0),
                    &ballot,
                );
            }
        }
        EnvelopePayload::TournamentRanking(ranking) => {
            let _ = writeln!(
                out,
                "## Round {} · replay {} results\n",
                ranking.round, ranking.replay
            );
            if let Some(peer) = &ranking.peer {
                let _ = writeln!(out, "{}\n", super::tournament_votes::participation(peer));
            }
            for row in &ranking.ranking {
                let score = ranking
                    .peer
                    .as_ref()
                    .and_then(|peer| super::tournament_votes::score(peer, &row.nick))
                    .or_else(|| row.score.map(|score| format!("{score}/10")))
                    .unwrap_or_else(|| "score unavailable".into());
                let _ = writeln!(out, "#{} @{} · {score}\n", row.rank, row.nick);
                if let Some(score) = ranking
                    .peer
                    .as_ref()
                    .and_then(|peer| peer.scores.iter().find(|score| score.entrant == row.nick))
                {
                    let median = score
                        .median
                        .map_or_else(|| "unavailable".into(), |median| median.to_string());
                    let _ = writeln!(
                        out,
                        "{} ballots · median {median} · {} last-place votes\n",
                        score.ballots, score.last_place_votes
                    );
                }
                let note = if let Some(peer) = &ranking.peer {
                    super::tournament_votes::judge_critique(peer, &row.nick)
                } else {
                    row.critique.as_deref()
                };
                if let Some(note) = note {
                    super::readable::verbatim(&mut out, note);
                } else if let Some(legacy) = ranking
                    .peer
                    .as_ref()
                    .and_then(|peer| super::tournament_votes::legacy_mixed_feedback(peer, row))
                {
                    let _ = writeln!(out, "Saved mixed feedback · attribution unavailable\n");
                    super::readable::verbatim(&mut out, legacy);
                }
            }
            if let Some(cut) = ranking.ranking.last() {
                let reason = ranking.peer.as_ref().map_or_else(
                    || "last in the judge’s ranking".into(),
                    super::tournament_votes::elimination,
                );
                let _ = writeln!(out, "Cut @{} · {reason}\n", cut.nick);
            }
        }
        EnvelopePayload::TournamentResult(result) => {
            if !result.survived {
                let _ = writeln!(
                    out,
                    "Eliminated @{} · placement {}\n",
                    result.entrant, result.remaining_before
                );
            }
            if let Some(critique) = &result.critique {
                let _ = writeln!(out, "## {}\n", revision_feedback_label(result));
                super::readable::verbatim(&mut out, critique);
            }
        }
        EnvelopePayload::TournamentChampion(champion) => {
            let _ = writeln!(
                out,
                "## Champion @{} · {} trophies\n",
                champion.champion, champion.trophies
            );
            for placement in &champion.placements {
                let _ = writeln!(out, "{}. @{}", placement.placement, placement.nick);
            }
            out.push('\n');
        }
        _ => {}
    }
    out
}

fn ballot_evidence(out: &mut String, round: u64, replay: u64, ballot: &TournamentBallot) {
    let status = if ballot.response.is_some() {
        "accepted"
    } else {
        "unavailable"
    };
    let replay = if replay > 0 {
        format!(" · replay {replay}")
    } else {
        String::new()
    };
    let _ = writeln!(
        out,
        "## Peer ballot · round {round}{replay} · {} · {status}\n",
        ballot.voter
    );
    if let Some(response) = &ballot.response {
        for note in &response.ranking {
            if let Some((_, entrant)) = ballot.labels.iter().find(|(label, _)| label == &note.label)
            {
                let _ = writeln!(
                    out,
                    "@{} → @{entrant} · blind entry {} · {}/10\n",
                    ballot.voter, note.label, note.score
                );
                super::readable::verbatim(out, &note.critique);
            }
        }
    } else {
        if let Some(failure) = &ballot.failure {
            super::readable::verbatim(out, failure);
        }
        for (label, entrant) in &ballot.labels {
            let _ = writeln!(out, "Blind entry {label} · @{entrant}");
        }
    }
}

pub(crate) fn embedded_ballot_evidence(
    ranking: &TournamentRanking,
    mut has_report: impl FnMut(&MemberNick) -> bool,
) -> String {
    let mut out = String::new();
    if let Some(peer) = &ranking.peer {
        for ballot in &peer.ballots {
            if !has_report(&ballot.voter) {
                ballot_evidence(
                    &mut out,
                    u64::from(ranking.round),
                    u64::from(ranking.replay),
                    ballot,
                );
            }
        }
    }
    out
}

pub fn entry_diagnostics(attempt: u32, reason: Option<&FinishReason>) -> String {
    let reason = match reason {
        Some(FinishReason::Stop) => "stop",
        Some(FinishReason::Length) => "length limit",
        Some(FinishReason::ContentFilter) => "content filter",
        None => "unavailable",
    };
    format!("Attempt {attempt} · finish reason: {reason}")
}

pub fn honorary_judge_labels(report: &ContestReport) -> Option<String> {
    let labels: Vec<(String, MemberNick)> =
        serde_json::from_value(report.data.get("honoraryJudgeLabels")?.clone()).ok()?;
    let mut text = format!(
        "Round {} · honorary judge blind labels",
        report.data["round"].as_u64()?
    );
    if let Some(replay) = report.data["replay"].as_u64().filter(|replay| *replay > 0) {
        let _ = write!(text, " · replay {replay}");
    }
    for (label, entrant) in labels {
        let _ = write!(text, "\nBlind entry {label} · @{entrant}");
    }
    Some(text)
}

pub fn entry_usage(usage: &Usage) -> String {
    format!(
        "Usage: {} input tokens · {} output tokens",
        usage.input_tokens, usage.output_tokens
    )
}

pub fn revision_feedback_label(result: &TournamentResult) -> String {
    format!(
        "Round {} · saved feedback for @{}",
        result.round, result.entrant
    )
}

pub(crate) fn interrupted_attempt(event: &CommittedEnvelope) -> Option<(WorkId, u32, String)> {
    match &event.content {
        EnvelopePayload::WorkState(work)
            if work.contest_id.is_some()
                && matches!(work.status, WorkStatus::Failed | WorkStatus::Cancelled) =>
        {
            Some((work.work_id, work.attempt, work.target.to_string()))
        }
        EnvelopePayload::TournamentEntry(entry)
            if matches!(entry.outcome, DebateTurnOutcome::Forfeit { .. }) =>
        {
            Some((
                entry.generation.work_id,
                entry.generation.attempt,
                entry.entrant.to_string(),
            ))
        }
        _ => None,
    }
}

pub(crate) fn interrupted_evidence(author: &str, attempt: u32, text: &str) -> String {
    let mut out = format!("## Interrupted submission · {author} · attempt {attempt}\n\n");
    super::readable::verbatim(&mut out, text);
    out
}

pub(crate) fn checkpoint_evidence(author: &str, attempt: u32, text: &str) -> String {
    let mut out = format!("## Submission in progress · {author} · attempt {attempt}\n\n");
    super::readable::verbatim_clean(&mut out, text);
    out
}

pub(crate) fn verbatim_exchange(
    events: &[CommittedEnvelope],
    id: ContestId,
    scrub_checkpoint: &impl Fn(&str) -> String,
) -> String {
    let cases = events
        .iter()
        .filter_map(|event| match &event.content {
            EnvelopePayload::CaseOpened(case) if case.contest_id == Some(id) => Some(case.case_id),
            _ => None,
        })
        .collect::<std::collections::BTreeSet<_>>();
    let mut events = events
        .iter()
        .filter(|event| super::contest_id(&event.content) == Some(id) ||
            matches!(&event.content, EnvelopePayload::CaseRuling(ruling) if cases.contains(&ruling.case_id)))
        .collect::<Vec<_>>();
    events.sort_by_key(|event| event.commit.seq);
    let mut out = String::new();
    let mut submissions = BTreeMap::new();
    let mut counts = BTreeMap::<(u32, u8), usize>::new();
    let mut voters = BTreeMap::<(u32, u8), usize>::new();
    let mut expected = BTreeMap::new();
    let round_voters = events
        .iter()
        .filter_map(|event| {
            let EnvelopePayload::TournamentRanking(ranking) = &event.content else {
                return None;
            };
            let peer = ranking.peer.as_ref()?;
            Some(((ranking.round, ranking.replay), peer.ballots.len()))
        })
        .collect::<BTreeMap<_, _>>();
    let mut roster_size = 0;
    let mut ranks = BTreeMap::new();
    let mut checkpoints = BTreeMap::<(WorkId, u32), (Cursor, String, String)>::new();
    let mut settled = std::collections::BTreeSet::new();
    let mut latest = BTreeMap::new();
    for event in &events {
        if let Some((work, attempt, _)) = interrupted_attempt(event) {
            settled.insert((work, attempt));
        }
        match &event.content {
            EnvelopePayload::TournamentEntry(entry) => {
                settled.insert((entry.generation.work_id, entry.generation.attempt));
            }
            EnvelopePayload::ContestReport(report)
                if let Some(chunk) = report.entry_checkpoint() =>
            {
                latest.insert(
                    (chunk.generation.work_id, chunk.generation.attempt),
                    event.commit.seq,
                );
            }
            _ => {}
        }
    }
    let mut ballot_reports = std::collections::BTreeSet::new();
    for event in events {
        let mut new_ballot = false;
        if let EnvelopePayload::ContestReport(report) = &event.content
            && let Some(chunk) = report.entry_checkpoint()
        {
            let state = checkpoints
                .entry((chunk.generation.work_id, chunk.generation.attempt))
                .or_insert_with(|| {
                    (
                        event.commit.seq,
                        event.base.sender.to_string(),
                        String::new(),
                    )
                });
            state.0 = event.commit.seq;
            state.2.push_str(&chunk.text);
            let key = (chunk.generation.work_id, chunk.generation.attempt);
            if !settled.contains(&key) && latest.get(&key) == Some(&event.commit.seq) {
                out.push_str(&checkpoint_evidence(
                    &state.1,
                    key.1,
                    &scrub_checkpoint(&super::canonical_markdown(&state.2)),
                ));
                checkpoints.remove(&key);
            }
            continue;
        }
        if let Some((work, attempt, author)) = interrupted_attempt(event)
            && let Some((_, _, body)) = checkpoints.remove(&(work, attempt))
        {
            out.push_str(&interrupted_evidence(
                &author,
                attempt,
                &scrub_checkpoint(&super::canonical_markdown(&body)),
            ));
        }
        if let EnvelopePayload::TournamentEntry(entry) = &event.content {
            checkpoints.remove(&(entry.generation.work_id, entry.generation.attempt));
        }
        match &event.content {
            EnvelopePayload::ContestReport(report) => {
                if let (Some(round), Some(voter)) = (
                    report.data["round"].as_u64(),
                    report.data["peerBallot"]["voter"].as_str(),
                ) {
                    new_ballot = ballot_reports.insert((
                        round,
                        report.data["replay"].as_u64().unwrap_or_default(),
                        voter,
                    ));
                }
            }
            EnvelopePayload::TournamentRanking(ranking) => {
                out.push_str(&embedded_ballot_evidence(ranking, |voter| {
                    ballot_reports.contains(&(
                        u64::from(ranking.round),
                        u64::from(ranking.replay),
                        voter.as_str(),
                    ))
                }));
            }
            _ => {}
        }
        out.push_str(&evidence(event));
        match &event.content {
            EnvelopePayload::TournamentSetup(setup) => roster_size = setup.entrants.len(),
            EnvelopePayload::TournamentState(state)
                if state.state == TournamentStatus::Answering =>
            {
                expected.insert((state.round, state.replay), state.survivors.len());
            }
            EnvelopePayload::TournamentEntry(entry) => {
                if let DebateTurnOutcome::Completed { content, .. } = &entry.outcome
                    && let Some((round, old)) =
                        submissions.insert(&entry.entrant, (entry.round, content))
                    && round.checked_add(1) == Some(entry.round)
                {
                    let _ = writeln!(
                        out,
                        "@{} · {}\n",
                        entry.entrant,
                        if old == content {
                            "unchanged"
                        } else {
                            "revised"
                        }
                    );
                }
                let key = (entry.round, entry.replay);
                let received = counts.entry(key).or_default();
                *received += 1;
                if let Some(total) = expected.get(&key) {
                    let phase = if entry.round == 1 {
                        "writing entries"
                    } else {
                        "revising"
                    };
                    let _ = writeln!(out, "Now: {phase} · {received} of {total} in\n");
                }
            }
            EnvelopePayload::ContestReport(report) if new_ballot => {
                if let Some(round) = report.data["round"]
                    .as_u64()
                    .and_then(|round| u32::try_from(round).ok())
                {
                    let replay = report.data["replay"]
                        .as_u64()
                        .and_then(|replay| u8::try_from(replay).ok())
                        .unwrap_or(0);
                    let received = voters.entry((round, replay)).or_default();
                    *received += 1;
                    let total = report
                        .peer_voter_count()
                        .or_else(|| round_voters.get(&(round, replay)).copied())
                        .unwrap_or(roster_size);
                    let _ = writeln!(out, "{received} of {total} ballots resolved\n");
                }
            }
            EnvelopePayload::TournamentRanking(ranking) => {
                for row in &ranking.ranking {
                    ranks.insert((ranking.round, &row.nick), row.rank);
                    if ranking.round > 1 {
                        let movement = ranks
                            .get(&(ranking.round - 1, &row.nick))
                            .map_or_else(|| "new".into(), |old| rank_movement(*old, row.rank));
                        let _ = writeln!(out, "@{} · {movement}", row.nick);
                    }
                }
                out.push('\n');
            }
            EnvelopePayload::TournamentChampion(champion) => {
                let path = ranks
                    .iter()
                    .filter(|((_, member), _)| **member == champion.champion)
                    .map(|((round, _), rank)| format!("R{round} #{rank}"))
                    .collect::<Vec<_>>();
                if !path.is_empty() {
                    let _ = writeln!(out, "Champion path · {}\n", path.join(" → "));
                }
            }
            _ => {}
        }
    }
    // Keep the exchange under its archive heading. Status-only records are
    // paragraphs, while records with evidence get their own subheadings.
    use pulldown_cmark::{Event, HeadingLevel, Parser, Tag};
    let headings: Vec<_> = Parser::new(&out)
        .into_offset_iter()
        .filter_map(|(event, range)| {
            (matches!(
                event,
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H2,
                    ..
                })
            ) && out[range.clone()].starts_with("## "))
            .then_some(range)
        })
        .collect();
    let mut end = out.len();
    for range in headings.into_iter().rev() {
        let prefix = if out[range.end..end].trim().is_empty() {
            ""
        } else {
            "#### "
        };
        out.replace_range(range.start..range.start + 3, prefix);
        end = range.start;
    }
    out
}

/// Rank movement labels shared by the terminal and the evidence export.
pub fn rank_movement(previous: u32, current: u32) -> String {
    match previous.cmp(&current) {
        std::cmp::Ordering::Greater => format!("↑{}", previous - current),
        std::cmp::Ordering::Less => format!("↓{}", current - previous),
        std::cmp::Ordering::Equal => "same".into(),
    }
}
