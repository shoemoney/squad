//! Tournament transcript cards come from committed events, in event order.
use super::super::transcript::TranscriptMessage;
use ratatui::{style::Stylize, text::Line};
use squad_core::export::tournament_votes as display;
use squad_protocol::*;
use std::collections::BTreeMap;

type RoundKey = (ContestId, u32, u8);

fn submission(entry: &TournamentEntry) -> (&str, bool) {
    match &entry.outcome {
        DebateTurnOutcome::Completed { content, .. } => (content, true),
        DebateTurnOutcome::Forfeit { text, .. } => (text.as_str(), false),
    }
}

fn score(round: &TournamentRanking, row: &TournamentRank) -> String {
    if row.forfeited {
        return "forfeit".into();
    }
    round
        .peer
        .as_ref()
        .and_then(|peer| display::score(peer, &row.nick))
        .or_else(|| row.score.map(|score| format!("{score}/10")))
        .unwrap_or_else(|| "score unavailable".into())
}

fn rank(
    round: &TournamentRanking,
    row: &TournamentRank,
    previous: Option<&TournamentRanking>,
) -> String {
    let movement = previous.map_or_else(String::new, |prior| {
        prior
            .ranking
            .iter()
            .find(|old| old.nick == row.nick)
            .map_or_else(
                || " · new".into(),
                |old| {
                    format!(
                        " · {}",
                        squad_core::export::rank_movement(old.rank, row.rank)
                    )
                },
            )
    });
    format!(
        "#{} @{nick} · {}{movement}",
        row.rank,
        score(round, row),
        nick = row.nick
    )
}

fn card(event: &CommittedEnvelope, heading: String, body: &str) -> TranscriptMessage {
    let mut message = TranscriptMessage::new(MessageId::from_event(event.base.id), "", "");
    message.before_body.push(Line::raw(heading).bold());
    message.push_literal(body);
    message
}

fn ballot_lines(message: &mut TranscriptMessage, ballot: &TournamentBallot) {
    if let Some(response) = &ballot.response {
        for row in &response.ranking {
            if let Some((_, entrant)) = ballot.labels.iter().find(|(label, _)| label == &row.label)
            {
                message.before_body.push(Line::raw(format!(
                    "  @{entrant} · blind entry {} · {}/10",
                    row.label, row.score
                )));
                message.push_literal(&row.critique);
            }
        }
    } else {
        message.before_body.push(Line::raw(format!(
            "  Ballot unavailable · {}",
            ballot.failure.as_deref().unwrap_or("no ballot")
        )));
        for (label, entrant) in &ballot.labels {
            message
                .before_body
                .push(Line::raw(format!("  Blind entry {label} · @{entrant}")));
        }
    }
}

pub(crate) fn cards(
    events: &[CommittedEnvelope],
    compact: bool,
    full_log: Option<&std::path::Path>,
    entry_changes: &BTreeMap<MessageId, bool>,
    archived_through: Option<Cursor>,
) -> Vec<TranscriptMessage> {
    let mut events = events.iter().collect::<Vec<_>>();
    events.sort_by_key(|event| event.commit.seq);
    let mut setups = BTreeMap::new();
    let mut rankings = BTreeMap::new();
    let mut streams = BTreeMap::new();
    let mut accepted = std::collections::BTreeSet::new();
    let mut inactive_attempts = std::collections::BTreeSet::new();
    let mut states = BTreeMap::new();
    let mut cases = std::collections::BTreeSet::new();
    for event in &events {
        match &event.content {
            EnvelopePayload::CaseOpened(case)
                if matches!(case.material, CaseMaterial::Tournament { .. }) =>
            {
                cases.insert(case.case_id);
            }
            EnvelopePayload::TournamentSetup(setup) => {
                setups.insert(setup.contest_id, setup);
            }
            EnvelopePayload::TournamentRanking(round) => {
                rankings.insert((round.contest_id, round.round, round.replay), round);
            }
            EnvelopePayload::ContestReport(report)
                if !compact && let Some(chunk) = report.entry_checkpoint() =>
            {
                let key = (chunk.generation.work_id, chunk.generation.attempt);
                let (_, body) = streams.entry(key).or_insert((event.base.id, String::new()));
                body.push_str(&chunk.text);
            }
            EnvelopePayload::TournamentEntry(entry) if submission(entry).1 => {
                accepted.insert((entry.generation.work_id, entry.generation.attempt));
            }
            EnvelopePayload::WorkState(work)
                if matches!(
                    work.status,
                    WorkStatus::Failed | WorkStatus::Cancelled | WorkStatus::Completed
                ) =>
            {
                inactive_attempts.insert((work.work_id, work.attempt));
            }
            EnvelopePayload::TournamentState(state) => {
                states.insert(state.contest_id, state);
            }
            _ => {}
        }
    }
    let previous = |key: RoundKey| {
        rankings
            .range((key.0, key.1.saturating_sub(1), 0)..(key.0, key.1, 0))
            .next_back()
            .map(|(_, round)| *round)
    };
    let mut prior_entries = BTreeMap::new();
    let mut received = BTreeMap::<RoundKey, (usize, usize)>::new();
    let mut ballots = BTreeMap::<RoundKey, usize>::new();
    let mut round_voters = rankings
        .iter()
        .filter_map(|(key, ranking)| Some((*key, ranking.peer.as_ref()?.ballots.len())))
        .collect::<BTreeMap<_, _>>();
    for event in &events {
        if let EnvelopePayload::ContestReport(report) = &event.content
            && let Some(total) = report.peer_voter_count()
            && let Some(round) = report.data["round"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
        {
            let replay = report.data["replay"]
                .as_u64()
                .and_then(|n| u8::try_from(n).ok())
                .unwrap_or(0);
            round_voters.insert((report.contest_id, round, replay), total);
        }
    }
    let mut cards = Vec::new();
    let mut reported = std::collections::BTreeSet::new();
    let mut replays = BTreeMap::new();
    for event in events {
        if archived_through.is_some_and(|cursor| event.commit.seq < cursor) {
            continue;
        }
        let message = match &event.content {
            EnvelopePayload::ContestReport(report)
                if !compact && let Some(chunk) = report.entry_checkpoint() =>
            {
                let key = (chunk.generation.work_id, chunk.generation.attempt);
                let Some((first, body)) = streams.get(&key) else {
                    continue;
                };
                if *first != event.base.id || accepted.contains(&key) {
                    continue;
                }
                let active = !inactive_attempts.contains(&key)
                    && chunk
                        .contest_id
                        .and_then(|id| states.get(&id))
                        .is_some_and(|state| {
                            state.state == TournamentStatus::Answering
                                && Some(state.round) == chunk.round
                        })
                    && streams
                        .range((key.0, key.1.saturating_add(1))..)
                        .next()
                        .is_none_or(|(later, _)| later.0 != key.0);
                let label = if active {
                    "submitting"
                } else {
                    "interrupted submission"
                };
                let mut message = card(
                    event,
                    format!("{} · {label} · attempt {}", event.base.sender, key.1),
                    body,
                );
                message.complete = !active;
                if active && !body.is_empty() {
                    message.checkpoint = Some(key);
                }
                message
            }
            EnvelopePayload::TournamentState(state) => {
                let Some(setup) = setups.get(&state.contest_id) else {
                    continue;
                };
                let key = (state.contest_id, state.round, state.replay);
                replays.insert((state.contest_id, state.round), state.replay);
                let remaining = state.survivors.len();
                match state.state {
                    TournamentStatus::Answering => {
                        if received.contains_key(&key) {
                            continue;
                        }
                        received.insert(key, (0, remaining));
                        let scoring = if setup.jury == TournamentJury::Peers {
                            tournament_peer_jury(&setup.judge_model, None)
                        } else {
                            format!("Judge: {}", setup.judge_model)
                        };
                        card(
                            event,
                            format!(
                                "Tournament · Round {} of {} · {remaining} left · {scoring}{}",
                                state.round,
                                setup.total_rounds,
                                if state.replay > 0 {
                                    format!(" · replay {}", state.replay)
                                } else {
                                    String::new()
                                }
                            ),
                            "",
                        )
                    }
                    TournamentStatus::Judging => card(
                        event,
                        if setup.jury == TournamentJury::Peers {
                            format!(
                                "Now: voting · 0 of {} ballots in",
                                round_voters
                                    .get(&key)
                                    .copied()
                                    .unwrap_or(setup.entrants.len())
                            )
                        } else {
                            "Now: judge scoring · 0 of 1 in".into()
                        },
                        "",
                    ),
                    TournamentStatus::Stopped | TournamentStatus::Failed => card(
                        event,
                        format!("Tournament · {}", human::label(&state.state)),
                        state.terminal_reason.as_deref().unwrap_or_default(),
                    ),
                    _ => continue,
                }
            }
            EnvelopePayload::TournamentEntry(entry) => {
                let key = (entry.contest_id, entry.round, entry.replay);
                let count = received.entry(key).or_default();
                count.0 += 1;
                let (body, complete) = submission(entry);
                let entry_key = (entry.contest_id, entry.entrant.clone());
                let change = match prior_entries.get(&entry_key).copied() {
                    Some((round, prior)) if round + 1 == entry.round && complete => {
                        if prior == body {
                            " · unchanged"
                        } else {
                            " · revised"
                        }
                    }
                    _ => "",
                };
                let change =
                    entry_changes
                        .get(&entry.generation.message_id)
                        .map_or(change, |revised| {
                            if *revised {
                                " · revised"
                            } else {
                                " · unchanged"
                            }
                        });
                if complete {
                    prior_entries.insert(entry_key, (entry.round, body));
                }
                let heading = rankings
                    .get(&key)
                    .and_then(|round| {
                        round
                            .ranking
                            .iter()
                            .find(|row| row.nick == entry.entrant)
                            .map(|row| rank(round, row, previous(key)))
                    })
                    .unwrap_or_else(|| format!("@{}", entry.entrant));
                if compact {
                    continue;
                }
                let mut message = card(
                    event,
                    format!(
                        "{heading}{change}{}",
                        if complete { "" } else { " · forfeit" }
                    ),
                    body,
                );
                let reason = match &entry.outcome {
                    DebateTurnOutcome::Completed { finish_reason, .. } => Some(finish_reason),
                    DebateTurnOutcome::Forfeit { .. } => None,
                };
                message.after_body.push(
                    Line::raw(squad_core::export::entry_diagnostics(
                        entry.generation.attempt,
                        reason,
                    ))
                    .dim(),
                );
                if entry.replay > 0 {
                    message
                        .after_body
                        .push(Line::raw(format!("Replay {}", entry.replay)).dim());
                }
                if let DebateTurnOutcome::Completed {
                    usage: Some(usage), ..
                } = &entry.outcome
                {
                    message
                        .after_body
                        .push(Line::raw(squad_core::export::entry_usage(usage)).dim());
                }
                message.after_body.push(Line::raw(format!(
                    "Now: {} · {} of {} in",
                    if entry.round == 1 {
                        "writing entries"
                    } else {
                        "revising"
                    },
                    count.0,
                    count.1
                )));
                message
            }
            EnvelopePayload::ContestReport(report)
                if setups.contains_key(&report.contest_id)
                    && let Some(labels) = squad_core::export::honorary_judge_labels(report) =>
            {
                let (heading, lines) = labels.split_once('\n').unwrap_or((&labels, ""));
                let mut message = card(event, heading.into(), "");
                message
                    .after_body
                    .extend(lines.lines().map(|line| Line::raw(line.to_owned())));
                message
            }
            EnvelopePayload::ContestReport(report) if setups.contains_key(&report.contest_id) => {
                let (Some(round), Some(ballot)) = (
                    report.data["round"]
                        .as_u64()
                        .and_then(|n| u32::try_from(n).ok()),
                    report
                        .data
                        .get("peerBallot")
                        .and_then(|v| serde_json::from_value::<TournamentBallot>(v.clone()).ok()),
                ) else {
                    continue;
                };
                let replay = report.data["replay"]
                    .as_u64()
                    .and_then(|n| u8::try_from(n).ok())
                    .unwrap_or(0);
                let key = (report.contest_id, round, replay);
                if !reported.insert((key, ballot.voter.clone())) {
                    continue;
                }
                let received = ballots.entry(key).or_default();
                *received += 1;
                if compact {
                    continue;
                }
                let mut message = card(
                    event,
                    format!(
                        "Feedback from @{} · Round {round}{}",
                        ballot.voter,
                        if replay > 0 {
                            format!(" · replay {replay}")
                        } else {
                            String::new()
                        }
                    ),
                    "",
                );
                ballot_lines(&mut message, &ballot);
                let expected = round_voters
                    .get(&key)
                    .copied()
                    .unwrap_or(setups[&report.contest_id].entrants.len());
                message.after_body.push(Line::raw(if *received == expected {
                    format!("Now: tallying the round · {received} of {expected} ballots resolved")
                } else {
                    format!("Now: voting · {received} of {expected} ballots resolved")
                }));
                message
            }
            EnvelopePayload::UsageRecord(usage)
                if usage.contest_id.is_some_and(|id| setups.contains_key(&id))
                    && let Some(provider) = usage.provider_metadata.get("provider_error") =>
            {
                let mut message = card(
                    event,
                    format!("Provider diagnostics · {} · F7 details", usage.model),
                    "",
                );
                if !compact {
                    let status = provider["status"]
                        .as_u64()
                        .and_then(|n| u16::try_from(n).ok());
                    message
                        .before_body
                        .push(Line::raw(squad_protocol::public_failure::cause(
                            ErrorCode::PROVIDER_ERROR,
                            status,
                            "",
                        )));
                    if usage.outcome == UsageOutcome::Unknown
                        || usage
                            .usage
                            .as_ref()
                            .and_then(|receipt| receipt.cost_usd)
                            .is_none()
                    {
                        message
                            .before_body
                            .push(Line::raw(squad_protocol::public_failure::UNKNOWN_CHARGE));
                    }
                }
                message
            }
            EnvelopePayload::CaseRuling(ruling) if !compact && cases.contains(&ruling.case_id) => {
                card(
                    event,
                    format!("Judge · {}", ruling.completed.model),
                    ruling.content.as_str(),
                )
            }
            EnvelopePayload::CaseOpened(case)
                if let Some(contest) = case.contest_id
                    && let CaseMaterial::Tournament { material } = &case.material
                    && let Some(setup) = setups.get(&contest)
                    && setup.jury == TournamentJury::Peers
                    && {
                        let replay = replays
                            .get(&(contest, material.round))
                            .copied()
                            .unwrap_or_default();
                        let key = (contest, material.round, replay);
                        ballots.get(&key).copied()
                            == Some(
                                round_voters
                                    .get(&key)
                                    .copied()
                                    .unwrap_or(setup.entrants.len()),
                            )
                    } =>
            {
                card(
                    event,
                    format!(
                        "Now: honorary judge {} · tie or insufficient ballots",
                        case.judge_model
                    ),
                    "",
                )
            }
            EnvelopePayload::TournamentRanking(round) => {
                let key = (round.contest_id, round.round, round.replay);
                let scoring = round.peer.as_ref().map_or_else(
                    || "Judge's ranking".into(),
                    |peer| {
                        tournament_peer_jury(
                            setups
                                .get(&round.contest_id)
                                .map_or("", |s| s.judge_model.as_str()),
                            Some(&peer.rule),
                        )
                    },
                );
                let mut message = card(
                    event,
                    format!("Round {} results · {scoring}", round.round),
                    "",
                );
                if !compact && let Some(peer) = &round.peer {
                    for ballot in &peer.ballots {
                        if !reported.contains(&(key, ballot.voter.clone())) {
                            message
                                .before_body
                                .push(Line::raw(format!("Feedback from @{}", ballot.voter)).bold());
                            ballot_lines(&mut message, ballot);
                        }
                    }
                }
                for row in &round.ranking {
                    message
                        .before_body
                        .push(Line::raw(rank(round, row, previous(key))));
                    if !compact
                        && let Some(score) = round.peer.as_ref().and_then(|peer| {
                            peer.scores.iter().find(|score| score.entrant == row.nick)
                        })
                    {
                        message.before_body.push(Line::raw(format!(
                            "  {} ballots · median {} · {} last-place votes",
                            score.ballots,
                            score
                                .median
                                .map_or_else(|| "unavailable".into(), |median| median.to_string()),
                            score.last_place_votes
                        )));
                    }
                    if !compact {
                        let note = if let Some(peer) = &round.peer {
                            display::judge_critique(peer, &row.nick)
                        } else {
                            row.critique.as_deref()
                        };
                        if let Some(note) = note {
                            let note = if round.peer.is_some() {
                                note.replacen("Judge (", "Honorary judge (", 1)
                            } else {
                                note.into()
                            };
                            message.push_literal(&note);
                        } else if let Some(legacy) = round
                            .peer
                            .as_ref()
                            .and_then(|peer| display::legacy_mixed_feedback(peer, row))
                        {
                            message
                                .before_body
                                .push(Line::raw("Saved mixed feedback · attribution unavailable"));
                            message.push_literal(legacy);
                        }
                    }
                }
                if let Some(cut) = round.ranking.last() {
                    let reason = round.peer.as_ref().map_or_else(
                        || {
                            if cut.forfeited {
                                "forfeit".into()
                            } else {
                                "last in the judge’s ranking".into()
                            }
                        },
                        display::elimination,
                    );
                    message
                        .before_body
                        .push(Line::raw(format!("✂ Cut @{} · {reason}", cut.nick)).bold());
                }
                message
            }
            EnvelopePayload::TournamentResult(result)
                if !compact && let Some(critique) = &result.critique =>
            {
                card(
                    event,
                    squad_core::export::revision_feedback_label(result),
                    critique,
                )
            }
            EnvelopePayload::TournamentChampion(champion) => {
                let final_round = rankings
                    .iter()
                    .rev()
                    .find(|(key, _)| key.0 == champion.contest_id);
                let Some((_, final_round)) = final_round else {
                    continue;
                };
                let Some(winner) = final_round
                    .ranking
                    .iter()
                    .find(|row| row.nick == champion.champion)
                else {
                    continue;
                };
                let path = (1..=final_round.round)
                    .filter_map(|number| {
                        let (_, round) = rankings
                            .range(
                                (champion.contest_id, number, 0)
                                    ..=(champion.contest_id, number, u8::MAX),
                            )
                            .next_back()?;
                        let placement = round
                            .ranking
                            .iter()
                            .find(|row| row.nick == champion.champion)?;
                        Some(format!("R{number} #{}", placement.rank))
                    })
                    .collect::<Vec<_>>()
                    .join(" → ");
                let answer = prior_entries
                    .get(&(champion.contest_id, champion.champion.clone()))
                    .filter(|(round, _)| *round == final_round.round)
                    .map_or("", |(_, text)| *text);
                let mut message = card(
                    event,
                    format!(
                        "Champion @{} · {} · {path}",
                        champion.champion,
                        score(final_round, winner)
                    ),
                    if compact { "" } else { answer },
                );
                if let Some(path) = full_log {
                    message
                        .after_body
                        .push(Line::raw(format!("Full log: {}", path.display())));
                }
                message
                    .after_body
                    .push(Line::raw(format!("Trophies: {}", champion.trophies)));
                message
                    .after_body
                    .extend(champion.placements.iter().map(|placement| {
                        Line::raw(format!("{}. @{}", placement.placement, placement.nick))
                    }));
                message
            }
            _ => continue,
        };
        cards.push(message);
    }
    cards
}
