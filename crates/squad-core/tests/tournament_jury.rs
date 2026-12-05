use squad_core::router::tournament_jury::{labels, tally};
use squad_protocol::*;
fn n(s: &str) -> MemberNick {
    s.parse().unwrap()
}
fn roster(k: usize) -> Vec<MemberNick> {
    (0..k).map(|i| n(&format!("member{i}"))).collect()
}
fn poll(k: usize, votes: usize) -> TournamentPeerRound {
    let roster = roster(k);
    let id = ContestId::new();
    TournamentPeerRound {
        ballots: roster
            .iter()
            .take(votes)
            .map(|v| {
                let labels = labels(id, 1, v, &roster);
                TournamentBallot {
                    voter: v.clone(),
                    response: Some(TournamentJudgeResponse {
                        ranking: labels
                            .iter()
                            .map(|(l, _)| TournamentJudgeEntry {
                                label: l.clone(),
                                score: 8,
                                critique: "Strong; add evidence".into(),
                            })
                            .collect(),
                    }),
                    labels,
                    failure: None,
                }
            })
            .collect(),
        scores: vec![],
        rule: String::new(),
        actual_voters: 0,
        honorary_critiques: Default::default(),
    }
}
#[test]
fn own_entry_is_absent_and_illegal_and_shuffle_is_reproducible() {
    let id = ContestId::new();
    let r = roster(6);
    let a = labels(id, 2, &r[0], &r);
    assert_eq!(a, labels(id, 2, &r[0], &r));
    assert_eq!(a.len(), 5);
    assert!(!a.iter().any(|(_, v)| v == &r[0]));
    let mut response = TournamentJudgeResponse {
        ranking: a
            .iter()
            .map(|(l, _)| TournamentJudgeEntry {
                label: l.clone(),
                score: 8,
                critique: "ok".into(),
            })
            .collect(),
    };
    response.ranking.push(TournamentJudgeEntry {
        label: "OWN".into(),
        score: 10,
        critique: "self".into(),
    });
    assert!(
        response
            .validate(&a.iter().map(|(l, _)| l.clone()).collect::<Vec<_>>())
            .is_err()
    );
    assert_ne!(a, labels(id, 2, &r[1], &r));
}
#[test]
fn mean_median_and_per_entry_quorum() {
    let mut p = poll(6, 6);
    assert!(tally(&mut p, &roster(6), &roster(6)));
    assert_eq!(p.rule, "mean");
    let mut p = poll(4, 4);
    assert!(tally(&mut p, &roster(4), &roster(4)));
    assert_eq!(p.rule, "median");
    let mut p = poll(4, 2);
    assert!(!tally(&mut p, &roster(4), &roster(4)));
    assert_eq!(p.actual_voters, 2);
}
#[test]
fn legacy_setup_reads_as_judge_and_ranking_still_omits_peer_fields() {
    let setup = serde_json::json!({"contestId":ContestId::new(),"promptMessageId":MessageId::new(),"prompt":"brief","entrants":roster(3),"judgeModel":"fixture/judge","totalRounds":2});
    let decoded: TournamentSetup = serde_json::from_value(setup.clone()).unwrap();
    assert_eq!(decoded.jury, TournamentJury::Judge);
    let mut expected = setup;
    expected["jury"] = serde_json::json!("judge");
    assert_eq!(serde_json::to_value(&decoded).unwrap(), expected);
    let peers = TournamentSetup {
        jury: TournamentJury::Peers,
        ..decoded
    };
    expected["jury"] = serde_json::json!("peers");
    assert_eq!(serde_json::to_value(peers).unwrap(), expected);
    let ranking = serde_json::json!({"contestId":ContestId::new(),"caseId":CaseId::new(),"round":1,"replay":0,"ranking":[]});
    let decoded: TournamentRanking = serde_json::from_value(ranking.clone()).unwrap();
    assert_eq!(serde_json::to_value(decoded).unwrap(), ranking);
}

fn paired(a: &[u8], b: &[u8]) -> TournamentPeerRound {
    let r = roster(a.len() + 2);
    TournamentPeerRound {
        ballots: a
            .iter()
            .zip(b)
            .enumerate()
            .map(|(i, (a, b))| TournamentBallot {
                voter: r[i + 2].clone(),
                labels: vec![("A".into(), r[0].clone()), ("B".into(), r[1].clone())],
                response: Some(TournamentJudgeResponse {
                    ranking: vec![
                        TournamentJudgeEntry {
                            label: "A".into(),
                            score: *a,
                            critique: "strength and fix".into(),
                        },
                        TournamentJudgeEntry {
                            label: "B".into(),
                            score: *b,
                            critique: "strength and fix".into(),
                        },
                    ],
                }),
                failure: None,
            })
            .collect(),
        scores: vec![],
        rule: String::new(),
        actual_voters: 0,
        honorary_critiques: Default::default(),
    }
}
#[test]
fn ties_prefer_median_before_last_place_count() {
    let mut p = paired(&[1, 1, 9, 9, 9, 9], &[6, 6, 6, 6, 7, 7]);
    assert!(tally(&mut p, &roster(2), &roster(8)));
    assert!(p.rule.ends_with("lower median"));
    assert_eq!(p.scores.last().unwrap().entrant, n("member1"));
    let mut p = paired(&[1, 7, 1, 7, 2, 8], &[3, 1, 3, 7, 6, 6]);
    assert!(tally(&mut p, &roster(2), &roster(8)));
    assert!(p.rule.ends_with("more last-place votes"));
    assert_eq!(p.scores.last().unwrap().entrant, n("member0"));
}
#[test]
fn mean_and_median_use_actual_values_without_trimming() {
    let mut p = paired(&[1, 1, 9, 9, 9, 9], &[6, 6, 6, 6, 7, 7]);
    assert!(tally(&mut p, &roster(2), &roster(8)));
    assert!((p.scores[0].score - 38.0 / 6.0).abs() < 1e-10);
    let mut p = paired(&[1, 2, 9, 10], &[6, 6, 6, 6]);
    assert!(tally(&mut p, &roster(2), &roster(6)));
    assert_eq!(
        p.scores
            .iter()
            .find(|s| s.entrant == n("member0"))
            .unwrap()
            .score,
        5.5
    );
}
#[test]
fn unavailable_judge_prefers_previous_score_then_roster() {
    use squad_core::router::tournament_jury::backup_loser;
    let r = roster(3);
    let prev = std::collections::BTreeMap::from([
        (r[0].clone(), 3.),
        (r[1].clone(), 7.),
        (r[2].clone(), 7.),
    ]);
    assert_eq!(
        backup_loser(&r, &r, &prev),
        Some((r[0].clone(), "lower previous-round score"))
    );
    assert_eq!(
        backup_loser(&r, &r, &Default::default()),
        Some((r[2].clone(), "later roster order"))
    );
}
#[test]
fn blind_text_removes_author_nicks_even_inside_identifiers() {
    use squad_core::router::tournament_jury::redact_author;
    let text = redact_author(
        "I am MEMBER0. draft_member0: feasible plan.",
        &n("member0"),
        &[],
    );
    assert!(!text.to_lowercase().contains("member0"));
    assert!(text.contains("feasible plan"));
}

#[test]
fn no_ballots_has_no_median() {
    let mut p = poll(4, 0);
    assert!(!tally(&mut p, &roster(4), &roster(4)));
    assert!(
        p.scores
            .iter()
            .all(|s| s.ballots == 0 && s.median.is_none())
    );
}

#[test]
fn feedback_is_dense_anonymous_and_contains_only_this_entrants_critiques() {
    use squad_core::router::tournament_jury::feedback;
    let mut p = poll(4, 4);
    p.ballots[0].response = None;
    for b in &mut p.ballots {
        if let Some(r) = &mut b.response {
            for row in &mut r.ranking {
                let target = &b.labels.iter().find(|(l, _)| l == &row.label).unwrap().1;
                row.critique = if target == &n("member1") {
                    format!("Strong; add tests. From {}", b.voter)
                } else {
                    "competitor-secret".into()
                };
            }
        }
    }
    for b in &mut p.ballots {
        if let Some(r) = &mut b.response {
            for row in &mut r.ranking {
                row.critique.push_str(" as Gemini fixture/model");
            }
        }
    }
    let id = ContestId::new();
    let text = feedback(
        id,
        2,
        &n("member1"),
        &p,
        &["Gemini".into(), "fixture/model".into()],
    );
    assert_eq!(
        text,
        feedback(
            id,
            2,
            &n("member1"),
            &p,
            &["Gemini".into(), "fixture/model".into()]
        )
    );
    assert!(text.contains("Voter 1:") && text.contains("Voter 2:"));
    assert!(!text.contains("Voter 3:") && !text.contains("Voter 4:"));
    assert!(!text.contains("competitor-secret"));
    assert!(!text.contains("Gemini") && !text.contains("fixture/model"));
    assert!(!text.contains("member"));
    assert_eq!(text.matches("Strong; add tests").count(), 2);
}

#[test]
fn short_nicks_do_not_erase_letters_inside_ordinary_words() {
    use squad_core::router::tournament_jury::redact_author;
    assert_eq!(
        redact_author("A plan for a data lab; draft_a.", &n("a"), &[]),
        "[redacted] plan for [redacted] data lab; draft_[redacted]."
    );
}

#[test]
fn peer_call_budget_covers_only_allowed_attempts_and_grows_with_rounds() {
    use squad_core::router::tournament_jury::call_counts;
    assert_eq!(call_counts(3), (13, 34));
    assert_eq!(call_counts(4), (24, 63));
    assert_eq!(call_counts(6), (55, 145));
}

#[test]
fn small_rosters_use_every_other_entrant_without_self_votes() {
    for k in 2..=4 {
        let members = roster(k);
        let mut full = poll(k, k);
        assert!(tally(&mut full, &members, &members));
        assert!(full.scores.iter().all(|score| score.ballots == k - 1));
        assert!(full.ballots.iter().all(|ballot| {
            ballot
                .labels
                .iter()
                .all(|(_, entrant)| entrant != &ballot.voter)
        }));
        let mut missing = poll(k, 1);
        assert!(!tally(&mut missing, &members, &members));
    }
}

#[test]
fn honorary_critique_keeps_opening_when_the_body_mentions_a_judge() {
    let mut peer = poll(2, 0);
    let entrant: MemberNick = "a".parse().unwrap();
    peer.rule = "judge fallback: insufficient votes".into();
    peer.honorary_critiques.insert(
        entrant.clone(),
        "Judge (fallback): 8/10 · Opening critique\nJudge (aside): additional critique".into(),
    );
    assert_eq!(
        squad_core::export::tournament_votes::judge_critique(&peer, &entrant),
        Some("Judge (fallback): 8/10 · Opening critique\nJudge (aside): additional critique")
    );
}
