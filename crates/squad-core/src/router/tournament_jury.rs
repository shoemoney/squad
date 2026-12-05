//! Durable peer ballots use the ordinary tournament judge execution, repair,
//! reservation and fencing paths. Only the router sees identities and mappings.
use super::tournaments as gate;
use crate::prompts::PromptPack;
use rusqlite::{Connection, Transaction, params};
use squad_protocol::*;

pub(super) fn record_stopped_voters(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    state: &TournamentState,
) -> Result<()> {
    let setup = squad_store::tournaments::setup(tx, state.contest_id)?;
    if setup.jury != TournamentJury::Peers {
        return Ok(());
    }
    let saved = load(tx, state)?;
    for voter in &setup.entrants {
        if saved.ballots.iter().any(|ballot| ballot.voter == *voter) {
            continue;
        }
        let ballot = TournamentBallot {
            voter: voter.clone(),
            labels: labels(state.contest_id, state.round, voter, &state.survivors),
            response: None,
            failure: Some("voting stopped before this ballot resolved".into()),
        };
        gate::emit(
            tx,
            group,
            id,
            state.contest_id,
            EnvelopePayload::ContestReport(ContestReport {
                contest_id: state.contest_id,
                step_id: StepId::new(),
                artifact_event_ids: Vec::new(),
                skipped_work_ids: Vec::new(),
                data: serde_json::json!({"peerBallot":ballot,"round":state.round,"replay":state.replay,"voterCount":setup.entrants.len()}),
            }),
        )?;
    }
    Ok(())
}
use squad_store::{Result, commit::CommitGroup};
use std::collections::BTreeMap;

/// Normal calls include a possible judge per round; reservations cover every
/// allowed entry/voter/judge attempt, with no full-round peer replay.
pub fn call_counts(k: u32) -> (u32, u32) {
    if k < 2 {
        return (0, 0);
    }
    let k = u128::from(k);
    let answers = k * (k + 1) / 2 - 1;
    let votes = k * (k - 1);
    let judges = k - 1;
    crate::orchestrator::bounded_calls(answers + votes + judges, 2 * answers + 3 * (votes + judges))
}
fn scope(s: &TournamentState) -> String {
    format!("tournament.jury.{}.{}", s.round, s.replay)
}
fn load(db: &Connection, s: &TournamentState) -> Result<TournamentPeerRound> {
    let raw: Option<String> = db
        .query_row(
            "SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key=?",
            params![s.contest_id.to_string(), scope(s)],
            |r| r.get(0),
        )
        .optional()?;
    Ok(match raw {
        Some(r) => serde_json::from_str(&r)?,
        None => TournamentPeerRound {
            ballots: vec![],
            scores: vec![],
            rule: String::new(),
            actual_voters: 0,
            honorary_critiques: Default::default(),
        },
    })
}
fn persist(db: &Connection, s: &TournamentState, p: &TournamentPeerRound) -> Result<()> {
    db.execute("INSERT INTO contest_private_maps VALUES (?,?,?) ON CONFLICT(contest_id,scope_key) DO UPDATE SET map_json=excluded.map_json",params![s.contest_id.to_string(),scope(s),serde_json::to_string(p)?])?;
    Ok(())
}
use rusqlite::OptionalExtension;
/// Reproducible per-voter label allocation; the voter can never be a target.
pub fn labels(
    id: ContestId,
    round: u32,
    voter: &MemberNick,
    entrants: &[MemberNick],
) -> Vec<(String, MemberNick)> {
    let mut order = entrants
        .iter()
        .filter(|n| *n != voter)
        .map(|n| {
            (
                squad_store::commit::digest(&(id, round, voter, n)).expect("digest"),
                n.clone(),
            )
        })
        .collect::<Vec<_>>();
    order.sort_by(|a, b| a.0.cmp(&b.0));
    order
        .into_iter()
        .enumerate()
        .map(|(i, (_, n))| (((b'A' + i as u8) as char).to_string(), n))
        .collect()
}
/// Nicks embedded in identifiers are identifying too; word-boundary redaction
/// alone would leave names in text such as `draft_member0` intact.
pub fn redact_author(text: &str, nick: &MemberNick, tokens: &[String]) -> String {
    let text = crate::orchestrator::tournament::redact(text, tokens);
    regex::RegexBuilder::new(&regex::escape(nick.as_str()))
        .case_insensitive(true)
        .build()
        .expect("escaped nick")
        .replace_all(&text, |caps: &regex::Captures<'_>| {
            let m = caps.get(0).expect("whole match");
            let before = text[..m.start()].chars().next_back();
            let after = text[m.end()..].chars().next();
            if before.is_none_or(|c| !c.is_alphanumeric())
                && after.is_none_or(|c| !c.is_alphanumeric())
            {
                "[redacted]".to_owned()
            } else {
                m.as_str().to_owned()
            }
        })
        .into_owned()
}
fn median(v: &[u8]) -> f64 {
    let mut v = v.to_vec();
    v.sort();
    let n = v.len();
    if n == 0 {
        0.0
    } else {
        (f64::from(v[(n - 1) / 2]) + f64::from(v[n / 2])) / 2.0
    }
}
/// All valid ballots count equally; quorum is checked separately for each entry.
pub fn tally(p: &mut TournamentPeerRound, entrants: &[MemberNick], roster: &[MemberNick]) -> bool {
    p.actual_voters = p.ballots.iter().filter(|b| b.response.is_some()).count();
    let small = p.actual_voters < 5;
    p.rule = if small { "median" } else { "mean" }.into();
    let mut quorum = true;
    p.scores = entrants
        .iter()
        .map(|n| {
            let mut values = vec![];
            let mut last = 0;
            for b in &p.ballots {
                if let Some(r) = &b.response
                    && let Some(label) = b.labels.iter().find(|(_, nick)| nick == n).map(|(l, _)| l)
                    && let Some(row) = r.ranking.iter().find(|r| &r.label == label)
                {
                    values.push(row.score);
                    if r.ranking.iter().all(|other| other.score >= row.score) {
                        last += 1;
                    }
                }
            }
            let eligible = roster.iter().filter(|v| *v != n).count();
            if values.len() < eligible.div_ceil(2).max(eligible.min(2)) {
                quorum = false;
            }
            let med = median(&values);
            TournamentPeerScore {
                entrant: n.clone(),
                score: if small {
                    med
                } else {
                    values.iter().map(|v| f64::from(*v)).sum::<f64>() / values.len().max(1) as f64
                },
                median: (!values.is_empty()).then_some(med),
                ballots: values.len(),
                last_place_votes: last,
            }
        })
        .collect();
    p.scores.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then(b.median.unwrap_or(0.0).total_cmp(&a.median.unwrap_or(0.0)))
            .then(a.last_place_votes.cmp(&b.last_place_votes))
    });
    if p.scores.len() > 1 {
        let n = p.scores.len();
        let a = &p.scores[n - 2];
        let b = &p.scores[n - 1];
        if a.score == b.score {
            if a.median != b.median {
                p.rule.push_str("; tie-break: lower median");
            } else if a.last_place_votes != b.last_place_votes {
                p.rule.push_str("; tie-break: more last-place votes");
            }
        }
    }
    quorum
}
fn tied(p: &TournamentPeerRound) -> Vec<MemberNick> {
    let Some(last) = p.scores.last() else {
        return vec![];
    };
    p.scores
        .iter()
        .filter(|s| {
            s.score == last.score
                && s.median == last.median
                && s.last_place_votes == last.last_place_votes
        })
        .map(|s| s.entrant.clone())
        .collect()
}
#[allow(clippy::too_many_arguments)]
pub fn advance(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    s: &TournamentState,
    setup: &TournamentSetup,
    pack: &PromptPack,
    bindings: &BTreeMap<String, ExecutorBinding>,
    completed: Option<TournamentBallot>,
) -> Result<()> {
    let entries = squad_store::tournaments::entries(tx, s.contest_id, s.round, s.replay)?;
    if completed.is_none()
        && entries
            .iter()
            .all(|(_, entry)| matches!(entry.outcome, DebateTurnOutcome::Forfeit { .. }))
    {
        let mut failed = s.clone();
        failed.state_version = failed.state_version.saturating_add(1);
        failed.state = TournamentStatus::Failed;
        failed.terminal_reason = Some("No entrant submitted a usable entry".into());
        return gate::save(tx, group, id, &failed, Some(s.state_version));
    }
    let mut p = load(tx, s)?;
    if let Some(b) = completed {
        p.ballots.push(b);
    }
    persist(tx, s, &p)?;
    if !p.ballots.is_empty() {
        let step = crate::orchestrator::tournament::step(tx, group, id, s, ContestMove::Judge)?;
        gate::emit(
            tx,
            group,
            id,
            s.contest_id,
            EnvelopePayload::ContestReport(ContestReport {
                contest_id: s.contest_id,
                step_id: step,
                artifact_event_ids: vec![],
                skipped_work_ids: vec![],
                data: serde_json::json!({"peerBallot":p.ballots.last(),"round":s.round,"replay":s.replay,"voterCount":setup.entrants.len()}),
            }),
        )?;
    }
    let voter = setup.entrants.get(p.ballots.len());
    let map = if let Some(v) = voter {
        labels(s.contest_id, s.round, v, &s.survivors)
    } else {
        if !tally(&mut p, &s.survivors, &setup.entrants) {
            p.rule = "judge fallback: below per-entry quorum".into();
        } else if tied(&p).len() > 1 {
            p.rule.push_str("; tie-break: judge");
        } else {
            return complete(tx, group, id, s, setup, pack, &p, None);
        }
        if !bindings.contains_key("judge") {
            return complete(tx, group, id, s, setup, pack, &p, None);
        }
        persist(tx, s, &p)?;
        s.survivors
            .iter()
            .enumerate()
            .map(|(i, n)| (((b'A' + i as u8) as char).to_string(), n.clone()))
            .collect()
    };
    let raw:String=tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.identities'",[s.contest_id.to_string()],|r|r.get(0))?;
    let tokens: Vec<String> =
        serde_json::from_value(serde_json::from_str::<serde_json::Value>(&raw)?["tokens"].clone())?;
    let material = TournamentCaseMaterial {
        prompt: crate::orchestrator::tournament::redact(&setup.prompt, &tokens),
        round: s.round,
        entries: map
            .iter()
            .map(|(l, n)| TournamentBlindEntry {
                label: l.clone(),
                answer: entries
                    .iter()
                    .find(|(_, e)| &e.entrant == n)
                    .and_then(|(_, e)| match &e.outcome {
                        DebateTurnOutcome::Completed { content, .. } => {
                            Some(redact_author(content, n, &tokens))
                        }
                        _ => None,
                    }),
            })
            .collect(),
    };
    let mut rendered = pack
        .render_composition(
            "judge.tournament",
            &pack
                .tournament_judge_inputs(&material)
                .map_err(|_| gate::invalid())?,
            false,
        )
        .map_err(|_| gate::invalid())?;
    if voter.is_some() {
        let raw:String=tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.voter'",[s.contest_id.to_string()],|r|r.get(0))?;
        let value: serde_json::Value = serde_json::from_str(&raw)?;
        rendered.user = format!(
            "{}\n{}",
            rendered.user,
            value["prompt"].as_str().ok_or_else(gate::invalid)?
        );
    }
    let case = CaseId::new();
    let target = voter.map_or_else(|| "judge".into(), ToString::to_string);
    let binding = bindings
        .get(&target)
        .ok_or(squad_store::StoreError::Domain(
            ErrorCode::MODEL_UNAVAILABLE,
            "Saved tournament voter or judge has no available model binding",
        ))?
        .clone();
    let opened = CaseOpened {
        case_id: case,
        judge_invocation_id: EventId::new(),
        work_id: None,
        judge_model: binding.model.clone(),
        material: CaseMaterial::Tournament {
            material: material.clone(),
        },
        debate_id: None,
        contest_id: Some(s.contest_id),
    };
    let e = gate::emit(
        tx,
        group,
        id,
        s.contest_id,
        EnvelopePayload::CaseOpened(opened.clone()),
    )?;
    squad_store::cases::open(tx, &opened, e.commit.seq)?;
    squad_store::history::project(
        tx,
        &squad_store::history::attributed(
            &e,
            ContextId(format!("judge:{case}")),
            "tournament.blind",
            HistoryRole::User,
            None,
            serde_json::to_string(&material)?,
        )?,
    )?;
    let mut w =
        crate::orchestrator::tournament::work(s, setup, e.base.id, Target::Judge, Some(case), pack);
    let boundary: i64 = tx.query_row(
        "SELECT MAX(pos) FROM history WHERE context_id=?",
        [&w.context_id.0],
        |r| r.get(0),
    )?;
    w.history_through = HistoryPosition::new(boundary).map_err(|_| gate::invalid())?;
    let mut binding = binding;
    binding.effort = ReasoningEffort::High;
    squad_store::work::insert(tx, &w, &binding, None)?;
    super::contests::queued(tx, group, &w)?;
    tx.execute("UPDATE tournament_rounds SET judge_work_id=?,state_json=? WHERE contest_id=? AND round=? AND replay=?",params![w.work_id.to_string(),serde_json::json!({"prompt":rendered,"repair":pack.template("tournament.repair").map_err(|_|gate::invalid())?}).to_string(),s.contest_id.to_string(),s.round,s.replay])?;
    // Frozen executor inputs contain blind material only. The decode map stays
    // outside the WorkReader capability, in a router-only private map.
    tx.execute("INSERT INTO contest_private_maps VALUES (?,?,?) ON CONFLICT(contest_id,scope_key) DO UPDATE SET map_json=excluded.map_json",params![s.contest_id.to_string(),format!("{}.current",scope(s)),serde_json::json!({"labels":map,"voter":voter}).to_string()])?;
    Ok(())
}
#[allow(clippy::type_complexity)]
fn current(
    db: &Connection,
    s: &TournamentState,
) -> Result<(Work, Vec<(String, MemberNick)>, Option<MemberNick>)> {
    let (raw,w):(String,String)=db.query_row("SELECT p.map_json,r.judge_work_id FROM tournament_rounds r JOIN contest_private_maps p ON p.contest_id=r.contest_id AND p.scope_key=? WHERE r.contest_id=? AND r.round=? AND r.replay=?",params![format!("{}.current",scope(s)),s.contest_id.to_string(),s.round,s.replay],|r|Ok((r.get(0)?,r.get(1)?)))?;
    let v: serde_json::Value = serde_json::from_str(&raw)?;
    Ok((
        squad_store::work::template(db, w.parse().map_err(|_| gate::invalid())?)?
            .ok_or_else(gate::invalid)?
            .0,
        serde_json::from_value(v["labels"].clone())?,
        serde_json::from_value(v["voter"].clone())?,
    ))
}
pub fn accept(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    w: &Work,
    j: &TournamentJudgment,
    pack: &PromptPack,
) -> Result<()> {
    let s = squad_store::tournaments::validate_execution(tx, w)?;
    let (current, map, voter) = current(tx, &s)?;
    if current.work_id != w.work_id
        || w.case_id != Some(j.case_id)
        || j.round != s.round
        || j.replay != s.replay
    {
        return Err(gate::invalid());
    }
    j.response
        .validate(&map.iter().map(|(l, _)| l.clone()).collect::<Vec<_>>())
        .map_err(|_| gate::invalid())?;
    let setup = squad_store::tournaments::setup(tx, s.contest_id)?;
    if let Some(voter) = voter {
        let step = crate::orchestrator::tournament::step(tx, group, id, &s, ContestMove::Judge)?;
        let e = gate::emit(
            tx,
            group,
            id,
            s.contest_id,
            EnvelopePayload::ContestReport(ContestReport {
                contest_id: s.contest_id,
                step_id: step,
                artifact_event_ids: vec![],
                skipped_work_ids: vec![],
                data: serde_json::json!({"peerVoter":voter,"round":s.round,"ballot":"accepted"}),
            }),
        )?;
        squad_store::work::finish(tx, w.work_id, WorkStatus::Completed, e.commit.seq)?;
        squad_store::cases::seal(tx, j.case_id, e.commit.seq)?;
        let raw:String=tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.bindings'",[s.contest_id.to_string()],|r|r.get(0))?;
        advance(
            tx,
            group,
            id,
            &s,
            &setup,
            pack,
            &serde_json::from_str(&raw)?,
            Some(TournamentBallot {
                voter,
                labels: map,
                response: Some(j.response.clone()),
                failure: None,
            }),
        )
    } else {
        complete(
            tx,
            group,
            id,
            &s,
            &setup,
            pack,
            &load(tx, &s)?,
            Some((&j.response, &map)),
        )
    }
}
pub fn exhausted(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    s: &TournamentState,
    setup: &TournamentSetup,
    pack: &PromptPack,
    bindings: &BTreeMap<String, ExecutorBinding>,
) -> Result<()> {
    let (w, map, voter) = current(tx, s)?;
    tx.execute(
        "UPDATE work SET status='failed',runnable=0,lease_fence=lease_fence+1 WHERE work_id=?",
        [w.work_id.to_string()],
    )?;
    squad_store::accounting::release_unstarted_work(tx, w.work_id)?;
    if let Some(voter) = voter {
        advance(
            tx,
            group,
            id,
            s,
            setup,
            pack,
            bindings,
            Some(TournamentBallot {
                voter,
                labels: map,
                response: None,
                failure: Some({
                    let raw: Option<String> = tx.query_row(
                        "SELECT error_json FROM work WHERE work_id=?",
                        [w.work_id.to_string()],
                        |r| r.get(0),
                    )?;
                    raw.map(|raw| serde_json::from_str::<ErrorPayload>(&raw))
                        .transpose()?
                        .as_ref()
                        .map(crate::contest_failure::saved_reason)
                        .unwrap_or_else(|| "it ran out of time before returning a vote".into())
                }),
            }),
        )
    } else {
        complete(tx, group, id, s, setup, pack, &load(tx, s)?, None)
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn complete(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    s: &TournamentState,
    setup: &TournamentSetup,
    pack: &PromptPack,
    p: &TournamentPeerRound,
    judge: Option<(&TournamentJudgeResponse, &[(String, MemberNick)])>,
) -> Result<()> {
    let raw:String=tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.identities'",[s.contest_id.to_string()],|r|r.get(0))?;
    let tokens: Vec<String> =
        serde_json::from_value(serde_json::from_str::<serde_json::Value>(&raw)?["tokens"].clone())?;
    let mut p = p.clone();
    let mut order = p
        .scores
        .iter()
        .map(|v| v.entrant.clone())
        .collect::<Vec<_>>();
    let entries = squad_store::tournaments::entries(tx, s.contest_id, s.round, s.replay)?;
    let usable = |nick: &MemberNick| {
        entries.iter().any(|(_, entry)| {
            &entry.entrant == nick && matches!(entry.outcome, DebateTurnOutcome::Completed { .. })
        })
    };
    for entrant in &s.survivors {
        if !order.contains(entrant) && usable(entrant) {
            order.push(entrant.clone());
        }
    }
    let ties = tied(&p).into_iter().filter(&usable).collect::<Vec<_>>();
    if let Some((r, map)) = judge {
        let judged = r
            .ranking
            .iter()
            .filter_map(|v| {
                map.iter()
                    .find(|(l, _)| l == &v.label)
                    .map(|(_, n)| n.clone())
            })
            .collect::<Vec<_>>();
        if p.rule.starts_with("judge fallback") {
            order = judged;
            for score in &mut p.scores {
                if let Some(label) = map
                    .iter()
                    .find(|(_, n)| n == &score.entrant)
                    .map(|(l, _)| l)
                    && let Some(row) = r.ranking.iter().find(|v| &v.label == label)
                {
                    score.score = f64::from(row.score);
                }
            }
        } else if let Some(loser) = judged.iter().rev().find(|n| ties.contains(n)) {
            order.retain(|n| n != loser);
            order.push(loser.clone());
        }
    } else if p.rule.starts_with("judge fallback") || ties.len() > 1 {
        let candidates = if p.rule.starts_with("judge fallback") {
            s.survivors
                .iter()
                .filter(|nick| usable(nick))
                .cloned()
                .collect::<Vec<_>>()
        } else {
            ties
        };
        let previous:Option<String>=tx.query_row("SELECT payload FROM events WHERE kind='tournament.ranking' AND json_extract(payload,'$.contestId')=? AND json_extract(payload,'$.round')=? ORDER BY seq DESC LIMIT 1",params![s.contest_id.to_string(),s.round.saturating_sub(1)],|r|r.get(0)).optional()?;
        let previous = previous
            .map(|raw| serde_json::from_str::<TournamentRanking>(&raw))
            .transpose()?;
        let previous_scores = previous
            .as_ref()
            .and_then(|r| r.peer.as_ref())
            .map(|p| {
                p.scores
                    .iter()
                    .map(|v| (v.entrant.clone(), v.score))
                    .collect()
            })
            .unwrap_or_default();
        if let Some((loser, deciding_rule)) =
            backup_loser(&candidates, &setup.entrants, &previous_scores)
        {
            order.retain(|n| n != &loser);
            order.push(loser);
            p.rule = format!("{}; honorary judge unavailable; {deciding_rule}", p.rule);
        }
    }
    order.retain(&usable);
    for entrant in &s.survivors {
        if !order.contains(entrant) && usable(entrant) {
            order.push(entrant.clone());
        }
    }
    order.extend(
        s.survivors
            .iter()
            .filter(|entrant| !usable(entrant))
            .cloned(),
    );
    let (w, _, _) = current(tx, s)?;
    if let Some((response, map)) = judge {
        let role = if p.rule.starts_with("judge fallback") {
            "fallback"
        } else {
            "tie-break"
        };
        for row in &response.ranking {
            if let Some((_, entrant)) = map.iter().find(|(label, _)| label == &row.label) {
                p.honorary_critiques.insert(
                    entrant.clone(),
                    format!("Judge ({role}): {}/10 · {}", row.score, row.critique),
                );
            }
        }
    }
    let ranking = TournamentRanking {
        contest_id: s.contest_id,
        case_id: w.case_id.ok_or_else(gate::invalid)?,
        round: s.round,
        replay: s.replay,
        peer: Some(p.clone()),
        ranking: order
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let score = p.scores.iter().find(|v| &v.entrant == n);
                let mut critiques = feedback(s.contest_id, s.round, n, &p, &tokens);
                if let Some(note) = p.honorary_critiques.get(n) {
                    if !critiques.is_empty() {
                        critiques.push('\n');
                    }
                    critiques.push_str(note);
                }
                TournamentRank {
                    nick: n.clone(),
                    rank: i as u32 + 1,
                    score: None,
                    critique: Some(format!(
                        "{}; score {:.3}/10; {} ballots.\n{}",
                        p.rule,
                        score.map_or(0.0, |s| s.score),
                        score.map_or(0, |s| s.ballots),
                        critiques
                    )),
                    forfeited: !usable(n),
                }
            })
            .collect(),
    };
    let j = TournamentJudgment {
        generation: GenerationIdentity {
            work_id: w.work_id,
            message_id: w.message_id,
            trigger_event_id: w.trigger_event_id,
            attempt: w.attempt,
        },
        contest_id: s.contest_id,
        case_id: ranking.case_id,
        round: s.round,
        replay: s.replay,
        response: TournamentJudgeResponse { ranking: vec![] },
    };
    let step = crate::orchestrator::tournament::step(tx, group, id, s, ContestMove::Tally)?;
    if let Some((_, labels)) = judge {
        gate::emit(
            tx,
            group,
            id,
            s.contest_id,
            EnvelopePayload::ContestReport(ContestReport {
                contest_id: s.contest_id,
                step_id: step,
                artifact_event_ids: vec![],
                skipped_work_ids: vec![],
                data: serde_json::json!({"honoraryJudgeLabels":labels,"round":s.round,"replay":s.replay}),
            }),
        )?;
    }
    gate::finish(tx, group, id, &w, &j, &ranking, pack, &mut s.clone())
}

/// Last-resort selection after an unavailable tie-breaking judge.
pub fn backup_loser(
    ties: &[MemberNick],
    roster: &[MemberNick],
    previous: &BTreeMap<MemberNick, f64>,
) -> Option<(MemberNick, &'static str)> {
    let score = |n: &MemberNick| previous.get(n).copied().unwrap_or(0.0);
    let mut ties = ties.to_vec();
    ties.sort_by(|a, b| {
        score(b).total_cmp(&score(a)).then(
            roster
                .iter()
                .position(|n| n == a)
                .cmp(&roster.iter().position(|n| n == b)),
        )
    });
    let loser = ties.last()?;
    let rule = if ties.iter().filter(|n| score(n) == score(loser)).count() > 1 {
        "later roster order"
    } else {
        "lower previous-round score"
    };
    Some((loser.clone(), rule))
}

/// Anonymous labels are dense within this entrant's feedback, and their order
/// cannot be inferred from the public roster order.
pub fn feedback(
    id: ContestId,
    round: u32,
    entrant: &MemberNick,
    p: &TournamentPeerRound,
    tokens: &[String],
) -> String {
    let mut critiques = p
        .ballots
        .iter()
        .filter_map(|b| {
            let r = b.response.as_ref()?;
            let label = &b.labels.iter().find(|(_, target)| target == entrant)?.0;
            let row = r.ranking.iter().find(|r| &r.label == label)?;
            Some((
                squad_store::commit::digest(&("feedback", id, round, entrant, &b.voter))
                    .expect("digest"),
                bounded_feedback(&row.critique, &b.voter, tokens),
            ))
        })
        .collect::<Vec<_>>();
    critiques.sort_by(|a, b| a.0.cmp(&b.0));
    critiques
        .into_iter()
        .enumerate()
        .map(|(i, (_, c))| format!("Voter {}: {c}", i + 1))
        .collect::<Vec<_>>()
        .join("\n")
}

fn bounded_feedback(text: &str, voter: &MemberNick, tokens: &[String]) -> String {
    let blind = redact_author(text, voter, tokens);
    if super::bounds::json_text(&blind) <= 1024 {
        blind
    } else {
        "Critique exceeds the anonymous feedback allowance; original ballot saved in the report."
            .into()
    }
}
