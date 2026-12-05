//! Fold public ballot events into one progress block per round, never judge cards.
use super::TournamentView;
use crate::session::Session;
use squad_protocol::*;

pub(crate) fn is_peer(session: &Session, id: ContestId) -> bool {
    session
        .tournaments
        .get(&id)
        .is_some_and(|v| v.judge_model == "peers")
}
pub(crate) fn prepare(view: &mut TournamentView, session: &Session, expanded: bool) {
    view.provider_details_expanded = expanded;
    let mut diagnostics = std::collections::BTreeMap::new();
    for event in &session.snapshot.events {
        if let EnvelopePayload::UsageRecord(u) = &event.content
            && u.contest_id == view.id
            && let Some(diagnostic) = u.provider_metadata.get("provider_error")
        {
            let mut public = serde_json::json!({"provider_error":diagnostic});
            squad_protocol::public_failure::sanitize_value(&mut public);
            let detail = public["provider_error"]["message"].as_str().unwrap_or("");
            diagnostics.insert(
                (u.work_id, u.attempt),
                format!(
                    "{} · work {} · attempt {}\n{detail}",
                    u.model, u.work_id, u.attempt
                ),
            );
        }
    }
    view.provider_details = diagnostics.into_values().collect();
    if view.judge_model != "peers" {
        return;
    }
    for round in &mut view.rounds {
        round.expanded = expanded;
        let mut ballots = std::collections::BTreeMap::new();
        let mut cases = Vec::new();
        for event in &session.snapshot.events {
            match &event.content {
                EnvelopePayload::ContestReport(r)
                    if Some(r.contest_id) == view.id
                        && r.data["round"].as_u64() == Some(u64::from(round.number)) =>
                {
                    if let Ok(ballot) =
                        serde_json::from_value::<TournamentBallot>(r.data["peerBallot"].clone())
                    {
                        ballots.insert(ballot.voter.clone(), ballot);
                    }
                }
                EnvelopePayload::CaseOpened(c) if c.contest_id == view.id => {
                    if let CaseMaterial::Tournament { material } = &c.material
                        && material.round == round.number
                    {
                        cases.push(c);
                    }
                }
                _ => {}
            }
        }
        let expected = view.entrants.len();
        let received = ballots.len();
        let valid = ballots.values().filter(|b| b.response.is_some()).count();
        if !cases.is_empty() || received > 0 {
            let settled = matches!(view.state.as_str(), "COMPLETE" | "STOPPED" | "FAILED")
                || round.number < view.current_round;
            let status = if !round.ranking.is_empty() {
                "complete"
            } else if settled {
                "voting ended without a ranking"
            } else if received < expected {
                "awaiting ballot"
            } else {
                "awaiting tie/quorum decision"
            };
            let status = if received < expected && round.ranking.is_empty() && !settled {
                format!("{status} from Voter {}", received + 1)
            } else {
                status.into()
            };
            round.peer_progress = Some(format!(
                "Peer vote · {received}/{expected} ballots received · {status} · F7 details"
            ));
            if valid != received {
                round
                    .peer_progress
                    .as_mut()
                    .unwrap()
                    .push_str(&format!(" · {} unavailable", received - valid));
            }
            // Keep voter numbering in original roster order, including eliminated voters.
            round.vote_details = view
                .entrants
                .iter()
                .enumerate()
                .map(|(i, entrant)| {
                    let nick: MemberNick = entrant.nick.parse().expect("committed nick");
                    let state = ballots.get(&nick).map_or(
                        if settled || !round.ranking.is_empty() {
                            "ballot unavailable"
                        } else {
                            "awaiting ballot"
                        },
                        |b| {
                            if b.response.is_some() {
                                "ballot accepted"
                            } else {
                                "ballot unavailable"
                            }
                        },
                    );
                    format!("Voter {} · {state}", i + 1)
                })
                .collect();
            if cases.len() > expected {
                round
                    .vote_details
                    .push("Judge fallback · tie or insufficient ballots".into());
            }
        }
    }
}
