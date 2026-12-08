//! Presentation consumes only committed tournament records, in replay order.
use super::tournament::*;
use crate::fx::FxCue;
use squad_protocol::*;
impl TournamentView {
    fn round_mut(&mut self, number: u32, replay: u8) -> &mut Round {
        let tag = (replay > 0).then(|| "replay 1".to_string());
        if !self
            .rounds
            .iter()
            .any(|r| r.number == number && r.replay == tag)
        {
            self.rounds.push(Round {
                number,
                remaining: self.survivors.len(),
                expanded: true,
                replay: tag.clone(),
                entries: self
                    .entrants
                    .iter()
                    .filter(|n| self.survivors.contains(&n.nick))
                    .map(|n| Entry {
                        nick: n.nick.clone(),
                        status: "waiting".into(),
                        text: String::new(),
                    })
                    .collect(),
                ranking: vec![],
                ..Default::default()
            });
        }
        self.rounds
            .iter_mut()
            .find(|r| r.number == number && r.replay == tag)
            .expect("inserted round")
    }
    pub fn apply_payload(&mut self, payload: &EnvelopePayload) -> Option<FxCue> {
        match payload {
            EnvelopePayload::TournamentSetup(s) => {
                self.id = Some(s.contest_id);
                self.prompt = s.prompt.clone();
                self.honorary_judge = s.judge_model.clone();
                self.judge_model = if s.jury == TournamentJury::Peers {
                    "peers".into()
                } else {
                    s.judge_model.clone()
                };
                self.entrants = s
                    .entrants
                    .iter()
                    .map(|n| Entrant {
                        nick: n.to_string(),
                        ..Default::default()
                    })
                    .collect();
                self.survivors = s.entrants.iter().map(ToString::to_string).collect();
                self.expanded = true;
            }
            EnvelopePayload::TournamentState(s) => {
                self.id = Some(s.contest_id);
                self.current_round = s.round;
                self.state = s.state.as_str().into();
                self.reason = s.terminal_reason.clone();
                self.survivors = s.survivors.iter().map(ToString::to_string).collect();
                for n in &mut self.entrants {
                    n.eliminated = s.eliminated.iter().any(|e| e.as_str() == n.nick);
                }
                for round in &mut self.rounds {
                    if s.state.is_terminal()
                        || round.number < s.round
                        || (round.number == s.round && s.replay > 0 && round.replay.is_none())
                    {
                        for entry in &mut round.entries {
                            if matches!(entry.status.as_str(), "waiting" | "streaming" | "running")
                            {
                                entry.status = "did not finish".into();
                            }
                        }
                    }
                }
                if s.state == TournamentStatus::Answering {
                    self.round_mut(s.round, s.replay);
                }
            }
            EnvelopePayload::TournamentEntry(e) => {
                let round = self.round_mut(e.round, e.replay);
                let others = round
                    .entries
                    .iter()
                    .filter(|e| e.status != "forfeit")
                    .count()
                    .saturating_sub(1);
                if let Some(slot) = round
                    .entries
                    .iter_mut()
                    .find(|s| s.nick == e.entrant.as_str())
                {
                    match &e.outcome {
                        DebateTurnOutcome::Completed {
                            content,
                            finish_reason,
                            ..
                        } => {
                            slot.text = if *finish_reason == FinishReason::Length {
                                format!(
                                    "Answer stopped at the length limit; judging uses the saved part.\n{}",
                                    content
                                        .strip_prefix("Cut off by output limit: ")
                                        .unwrap_or(content)
                                )
                            } else if let Some(answer) = content.strip_prefix("Did not answer: ") {
                                format!(
                                    "No usable answer after a reminder; judging will see this response.\n{answer}"
                                )
                            } else {
                                content.clone()
                            };
                            slot.status = if *finish_reason == FinishReason::Length {
                                "cut off"
                            } else if content.starts_with("Did not answer:") {
                                "did not answer"
                            } else {
                                "complete"
                            }
                            .into();
                        }
                        DebateTurnOutcome::Forfeit { text, .. } => {
                            slot.status = "forfeit".into();
                            slot.text = text.to_string();
                            slot.text = slot.text.replace(
                                "The tournament continues with the other entries.",
                                &format!(
                                    "The tournament continues with {others} other {}.",
                                    if others == 1 { "entry" } else { "entries" }
                                ),
                            );
                        }
                    }
                }
            }
            EnvelopePayload::TournamentRanking(r) => {
                self.jury_rule = r.peer.as_ref().map(|p| p.rule.clone());
                let round = self.round_mut(r.round, r.replay);
                round.ranking = r
                    .ranking
                    .iter()
                    .map(|row| Ranking {
                        peer_score: r
                            .peer
                            .as_ref()
                            .and_then(|p| p.scores.iter().find(|s| s.entrant == row.nick))
                            .and_then(|_| {
                                r.peer.as_ref().and_then(|p| {
                                    squad_core::export::tournament_votes::score(p, &row.nick)
                                })
                            }),
                        nick: row.nick.to_string(),
                        score: row.score.map_or(0, i64::from),
                        critique: votes::critique(r.peer.as_ref(), row),
                        eliminated: row.rank == r.ranking.len() as u32,
                    })
                    .collect();
                if let Some(peer) = &r.peer {
                    round.peer_summary = Some({
                        let participation =
                            squad_core::export::tournament_votes::participation(peer);
                        let missing =
                            squad_core::export::tournament_votes::missing_votes(peer, r.round);
                        if missing.is_empty() {
                            participation
                        } else {
                            format!("{participation} Missing votes: {missing}.")
                        }
                    });
                    round.elimination = r.ranking.last().map(|last| {
                        format!(
                            "Eliminated: @{} · {}",
                            last.nick,
                            squad_core::export::tournament_votes::elimination(peer)
                        )
                    });
                }
                return Some(FxCue::TournamentRankingReady {
                    contest_id: r.contest_id.to_string().parse().unwrap(),
                    round: r.round,
                });
            }
            EnvelopePayload::TournamentResult(r) if !r.survived => {
                for n in &mut self.entrants {
                    if n.nick == r.entrant.as_str() {
                        n.eliminated = true;
                    }
                }
                return Some(FxCue::TournamentEliminated {
                    contest_id: r.contest_id.to_string().parse().unwrap(),
                    member: r.entrant.clone(),
                });
            }
            EnvelopePayload::TournamentChampion(c) => {
                self.champion = Some(c.champion.to_string());
                self.placements = c.placements.iter().map(|p| p.nick.to_string()).collect();
                for n in &mut self.entrants {
                    if n.nick == c.champion.as_str() {
                        n.trophies = c.trophies.min(u64::from(u32::MAX)) as u32;
                    }
                }
                return Some(FxCue::TournamentChampion {
                    contest_id: c.contest_id.to_string().parse().unwrap(),
                    member: c.champion.clone(),
                });
            }
            _ => {}
        }
        None
    }
}
