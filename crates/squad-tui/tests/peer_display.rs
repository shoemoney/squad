//! Presentation regression: committed peer events take a separate, compact path.
use ratatui::{buffer::Buffer, layout::Rect};
use serde_json::json;
use squad_core::export::{
    self, ExportSnapshot,
    result::{self, ResultMeta},
};
use squad_protocol::*;
use squad_tui::{
    composed::Composed,
    fx::{ColorTier, Palette},
    session::Session,
};
use std::collections::BTreeMap;

fn nick(s: &str) -> MemberNick {
    s.parse().unwrap()
}
fn event(payload: EnvelopePayload, seq: i64) -> CommittedEnvelope {
    CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
            causation_id: None,
            sender: Actor::System,
            recipients: vec![Recipient::Me],
            created_at: std::time::SystemTime::now().into(),
        },
        content: payload,
        commit: CommitFields {
            seq: Cursor::new(seq).unwrap(),
            accepted_at: std::time::SystemTime::now().into(),
            commit_index: 0,
            commit_size: 1,
        },
    }
}
fn peer() -> TournamentPeerRound {
    let ballot = |voter: &str, target: &str, score, critique: &str| TournamentBallot {
        voter: nick(voter),
        labels: vec![("A".into(), nick(target))],
        response: Some(
            serde_json::from_value(
                json!({"ranking":[{"label":"A", "score":score, "critique":critique}]}),
            )
            .unwrap(),
        ),
        failure: None,
    };
    TournamentPeerRound {
        ballots: vec![
            ballot("alpha", "beta", 7, "Needs a rollback."),
            ballot("beta", "alpha", 9, "Clear recovery steps."),
        ],
        scores: vec![
            TournamentPeerScore {
                entrant: nick("alpha"),
                score: 9.0,
                median: Some(9.0),
                ballots: 1,
                last_place_votes: 0,
            },
            TournamentPeerScore {
                entrant: nick("beta"),
                score: 7.0,
                median: Some(7.0),
                ballots: 1,
                last_place_votes: 1,
            },
        ],
        rule: "median".into(),
        actual_voters: 2,
        honorary_critiques: Default::default(),
    }
}
#[test]
fn score_precision_only_expands_to_distinguish_close_scores() {
    let mut p = peer();
    assert_eq!(
        export::tournament_votes::score(&p, &nick("alpha")).as_deref(),
        Some("9.0/10")
    );
    p.scores[0].score = 7.51;
    p.scores[1].score = 7.52;
    assert_eq!(
        export::tournament_votes::score(&p, &nick("alpha")).as_deref(),
        Some("7.51/10")
    );
    assert_eq!(
        export::tournament_votes::score(&p, &nick("beta")).as_deref(),
        Some("7.52/10")
    );
}
#[test]
fn peer_round_progress_and_grouped_verdict_use_committed_ballots() {
    let id = ContestId::new();
    let opened = CaseOpened {
        case_id: CaseId::new(),
        judge_invocation_id: EventId::new(),
        work_id: None,
        judge_model: Text::new("fixture/same-model").unwrap(),
        material: CaseMaterial::Tournament {
            material: TournamentCaseMaterial {
                prompt: "Plan recovery".into(),
                round: 1,
                entries: vec![],
            },
        },
        debate_id: None,
        contest_id: Some(id),
    };
    let setup = EnvelopePayload::TournamentSetup(TournamentSetup {
        entry_tokens: None,
        contest_id: id,
        prompt_message_id: MessageId::new(),
        prompt: "Plan recovery".into(),
        entrants: vec![nick("alpha"), nick("beta")],
        judge_model: "fixture/judge".into(),
        total_rounds: 1,
        jury: TournamentJury::Peers,
    });
    let mut view = squad_tui::widgets::tournament::TournamentView::default();
    view.apply_payload(&setup);
    let state = EnvelopePayload::TournamentState(TournamentState {
        contest_id: id,
        state: TournamentStatus::Answering,
        state_version: 1,
        round: 1,
        replay: 0,
        survivors: vec![nick("alpha"), nick("beta")],
        eliminated: vec![],
        terminal_reason: None,
    });
    view.apply_payload(&state);
    let p = peer();
    let ballot = EnvelopePayload::ContestReport(ContestReport {
        contest_id: id,
        step_id: StepId::new(),
        artifact_event_ids: vec![],
        skipped_work_ids: vec![],
        data: json!({"round":1,"peerBallot":p.ballots[0]}),
    });
    let mut s = Session::default();
    s.cases.insert(opened.case_id, (&opened).into());
    s.tournaments.insert(id, view);
    s.snapshot.events = vec![
        event(setup, 1),
        event(state, 2),
        event(EnvelopePayload::CaseOpened(opened), 3),
        event(ballot, 4),
    ];
    let mut composed = Composed::default();
    composed.prepare(&s, 120, &Palette::new(ColorTier::NoColor));
    let ballot_id = MessageId::from_event(s.snapshot.events.last().unwrap().base.id);
    let card = composed.transcript.message(ballot_id).unwrap();
    let rendered = card
        .before_body
        .iter()
        .chain(&card.after_body)
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(rendered.contains("1 of 2 ballots resolved"), "{rendered}");
    assert!(rendered.contains("Feedback from @alpha"), "{rendered}");
    assert!(rendered.contains("Needs a rollback."), "{rendered}");
    let internal_case = MessageId::from_event(s.snapshot.events[2].base.id);
    assert!(composed.transcript.message(internal_case).is_none());
    let ranking = TournamentRanking {
        peer: Some(p.clone()),
        contest_id: id,
        case_id: CaseId::new(),
        round: 1,
        replay: 0,
        ranking: vec![
            TournamentRank {
                nick: nick("alpha"),
                rank: 1,
                score: Some(9),
                critique: Some("median; score 9.000/10; 1 ballots.\nVoter 1: duplicate".into()),
                forfeited: false,
            },
            TournamentRank {
                nick: nick("beta"),
                rank: 2,
                score: Some(7),
                critique: None,
                forfeited: false,
            },
        ],
    };
    let view = s.tournaments.get_mut(&id).unwrap();
    view.apply_payload(&EnvelopePayload::TournamentRanking(ranking.clone()));
    view.champion = Some("alpha".into());
    assert_eq!(
        view.peer_verdict().as_deref(),
        Some("Champion: @alpha 9.0/10 over @beta 7.0/10 · participants judging")
    );
    view.rounds
        .last_mut()
        .unwrap()
        .entries
        .iter_mut()
        .find(|e| e.nick == "alpha")
        .unwrap()
        .text = "Use stderr and suggest a fix.".into();
    assert_eq!(
        view.champion_answer(),
        Some("Use stderr and suggest a fix.")
    );
    let winner = view
        .rounds
        .last_mut()
        .unwrap()
        .entries
        .iter_mut()
        .find(|e| e.nick == "alpha")
        .unwrap();
    winner.text = "Did not answer: Noted.".into();
    assert_eq!(view.champion_answer(), Some("Did not answer: Noted."));
    view.rounds
        .last_mut()
        .unwrap()
        .entries
        .iter_mut()
        .find(|e| e.nick == "alpha")
        .unwrap()
        .text = "Use stderr and suggest a fix.".into();
    let mut buf = Buffer::empty(Rect::new(0, 0, 80, 80));
    squad_tui::widgets::tournament::render(
        view,
        buf.area,
        &mut buf,
        &Palette::new(ColorTier::NoColor),
    );
    let rendered = buf.content.iter().map(|c| c.symbol()).collect::<String>();
    assert!(rendered.contains("Champion's final answer"));
    assert!(rendered.contains("Use stderr and suggest a fix."));
    assert!(!rendered.contains("9.000"));
    assert!(rendered.contains("Voter 2: Clear recovery steps."));
    assert!(rendered.contains("Eliminated: @beta · lowest median"));
    let summary = squad_tui::widgets::contest_status::result_summary(
        &s,
        &ContestState::Tournament(TournamentState {
            contest_id: id,
            state: TournamentStatus::Complete,
            state_version: 3,
            round: 1,
            replay: 0,
            survivors: vec![nick("alpha")],
            eliminated: vec![nick("beta")],
            terminal_reason: None,
        }),
    );
    assert!(
        summary.contains("Use stderr and suggest a fix."),
        "{summary}"
    );
    let snap = ExportSnapshot {
        events: vec![
            s.snapshot.events[0].clone(),
            event(EnvelopePayload::TournamentRanking(ranking), 5),
            event(
                EnvelopePayload::TournamentChampion(TournamentChampion {
                    contest_id: id,
                    champion: nick("alpha"),
                    trophies: 1,
                    placements: vec![
                        TournamentPlacement {
                            nick: nick("alpha"),
                            placement: 1,
                        },
                        TournamentPlacement {
                            nick: nick("beta"),
                            placement: 2,
                        },
                    ],
                }),
                6,
            ),
        ],
        ..Default::default()
    };
    let exported = export::render(&snap, ExportScope::Tournament, Some(id)).unwrap();
    assert_eq!(
        exported.matches("Clear recovery steps.").count(),
        1,
        "{exported}"
    );
    assert!(exported.contains("beta · blind Entry A · 9/10: Clear recovery steps."));
    assert!(!exported.contains("judge peers"));
    assert!(!exported.contains("9.000"));
    assert!(
        exported.contains("Final: alpha 9.0/10 over beta 7.0/10 · participants judging."),
        "{exported}"
    );
    let saved = result::render(
        &exported,
        ContestKind::Tournament,
        &ResultMeta {
            label: "Tournament".into(),
            scope: "tournament".into(),
            ..Default::default()
        },
    );
    assert!(
        saved
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains("participants judging"),
        "{saved}"
    );
    assert!(!saved.contains("9.000"));
}

#[test]
fn failed_ballots_and_judge_tie_critique_are_explicit() {
    let mut p = peer();
    p.ballots[0].response = None;
    p.ballots[0].failure = Some("voter unavailable".into());
    p.actual_voters = 1;
    p.rule = "judge fallback: below per-entry quorum".into();
    let rank = TournamentRank {
        nick: nick("beta"),
        rank: 2,
        score: None,
        critique: Some(
            "judge fallback; score 7.000/10; 0 ballots.\nJudge (fallback): 7/10 · Needs recovery."
                .into(),
        ),
        forfeited: false,
    };
    p.honorary_critiques.insert(
        rank.nick.clone(),
        "Judge (fallback): 7/10 · Needs recovery.".into(),
    );
    assert_eq!(
        export::tournament_votes::judge_critique(&p, &rank.nick),
        Some("Judge (fallback): 7/10 · Needs recovery.")
    );
    assert!(export::tournament_votes::elimination(&p).contains("quorum"));
    assert!(export::tournament_votes::participation(&p).contains("1 valid ballot."));
    let missing = export::tournament_votes::missing_votes(&p, 2);
    assert!(missing.contains(&format!("{} did not vote in round 2", p.ballots[0].voter)));
    let mut view = squad_tui::widgets::tournament::TournamentView::default();
    view.rounds.push(squad_tui::widgets::tournament::Round {
        number: 2,
        peer_summary: Some(format!("Missing votes: {missing}.")),
        ..Default::default()
    });
    assert!(view.missing_votes().contains("did not vote in round 2"));
    assert!(export::tournament_votes::critiques(&p, &nick("beta")).is_empty());
}

#[test]
fn retained_champion_text_and_label_are_preserved_without_reclassification() {
    use squad_tui::widgets::tournament::{Entry, Ranking, Round, TournamentView};
    let round = |number, text: String| Round {
        number,
        entries: vec![Entry {
            nick: "alpha".into(),
            text,
            ..Default::default()
        }],
        ranking: vec![Ranking {
            nick: "alpha".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut view = TournamentView {
        champion: Some("alpha".into()),
        rounds: vec![
            round(1, "A concrete milestone and acceptance check. ".repeat(100)),
            round(
                2,
                format!(
                    "Received. I will revise when the next prompt arrives. {}",
                    "Feedback noted. ".repeat(50)
                ),
            ),
        ],
        ..Default::default()
    };
    let accepted = view.rounds[1].entries[0].text.clone();
    assert_eq!(view.champion_answer(), Some(accepted.as_str()));
    let labelled = format!("Did not answer: {accepted}");
    view.rounds[1].entries[0].text = labelled.clone();
    assert_eq!(view.champion_answer(), Some(labelled.as_str()));
    view.rounds[1].entries[0].text = "Use stderr.".into();
    assert_eq!(view.champion_answer(), Some("Use stderr."));
}

#[test]
fn provider_cause_and_charge_replace_raw_diagnostics_in_f7_at_80_columns() {
    for jury in [TournamentJury::Judge, TournamentJury::Peers] {
        let id = ContestId::new();
        let setup = EnvelopePayload::TournamentSetup(TournamentSetup {
            entry_tokens: None,
            contest_id: id,
            prompt_message_id: MessageId::new(),
            prompt: "Plan recovery".into(),
            entrants: vec![nick("alpha"), nick("beta"), nick("gamma")],
            judge_model: "fixture/judge".into(),
            total_rounds: 2,
            jury,
        });
        let state = EnvelopePayload::TournamentState(TournamentState {
            contest_id: id,
            state: TournamentStatus::Answering,
            state_version: 1,
            round: 1,
            replay: 0,
            survivors: vec![nick("alpha"), nick("beta"), nick("gamma")],
            eliminated: vec![],
            terminal_reason: None,
        });
        let usage = EnvelopePayload::UsageRecord(UsageRecord {
            provider_metadata: BTreeMap::from([(
                "provider_error".into(),
                json!({"status":400,"raw":"FixtureCloud RAW_PROVIDER_DETAIL: prompt too long (limit 64000)."}),
            )]),
            work_id: WorkId::new(),
            attempt: 1,
            target: Target::Member(nick("alpha")),
            context_id: ContextId("alpha".into()),
            provider_request_id: None,
            model: Text::new("reflection/beam-1.0-501b-a23b").unwrap(),
            started_at: std::time::SystemTime::now().into(),
            ended_at: None,
            outcome: UsageOutcome::Failed,
            usage: None,
            estimated_cost_usd: None,
            debate_id: None,
            case_id: None,
            contest_id: Some(id),
            response_model: None,
            day: "2026-12-01".into(),
        });
        let mut view = squad_tui::widgets::tournament::TournamentView::default();
        view.apply_payload(&setup);
        view.apply_payload(&state);
        let mut session = Session::default();
        session.tournaments.insert(id, view);
        session.snapshot.events = vec![event(setup, 1), event(state, 2), event(usage, 3)];
        let mut composed = Composed::default();
        for expanded in [false, true] {
            if composed.verdict_expanded != expanded {
                composed.toggle_verdict();
            }
            composed.prepare(&session, 80, &Palette::new(ColorTier::NoColor));
            let event_id = MessageId::from_event(session.snapshot.events.last().unwrap().base.id);
            let text = composed
                .transcript
                .message(event_id)
                .unwrap()
                .before_body
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            assert!(
                text.contains("Provider diagnostics") && text.contains("F7"),
                "{text}"
            );
            assert!(!text.contains("RAW_PROVIDER_DETAIL"), "{text}");
            assert!(!text.contains("FixtureCloud"), "{text}");
            assert_eq!(
                text.contains("provider rejected the request"),
                expanded,
                "{text}"
            );
            assert_eq!(text.contains("Cost unknown:"), expanded, "{text}");
        }
    }
}

#[test]
fn ballot_cards_follow_commit_order_after_scoreboard_toggle_and_restore() {
    let id = ContestId::new();
    let setup = event(
        EnvelopePayload::TournamentSetup(TournamentSetup {
            entry_tokens: None,
            jury: TournamentJury::Peers,
            contest_id: id,
            prompt_message_id: MessageId::new(),
            prompt: "Ordering fixture".into(),
            entrants: vec![nick("alpha"), nick("beta")],
            judge_model: String::new(),
            total_rounds: 1,
        }),
        1,
    );
    let [first, second]: [TournamentBallot; 2] = peer().ballots.try_into().unwrap();
    let make_ballot = |seq, ballot| {
        event(
            EnvelopePayload::ContestReport(ContestReport {
                contest_id: id,
                step_id: StepId::new(),
                artifact_event_ids: vec![],
                skipped_work_ids: vec![],
                data: json!({"round":1,"peerBallot":ballot}),
            }),
            seq,
        )
    };
    let mut late = make_ballot(3, second);
    let mut early = make_ballot(2, first);
    let ids = if early.base.id < late.base.id {
        (late.base.id, early.base.id)
    } else {
        (early.base.id, late.base.id)
    };
    early.base.id = ids.0;
    late.base.id = ids.1;
    let mut session = Session::default();
    session.snapshot.events = vec![setup, late, early];
    session.restore(session.snapshot.clone());
    let first = MessageId::from_event(ids.0);
    let second = MessageId::from_event(ids.1);
    let palette = Palette::new(ColorTier::NoColor);
    let mut composed = Composed::default();
    for _ in 0..2 {
        composed.prepare(&session, 80, &palette);
        assert!(
            composed.transcript.start_row(first).unwrap()
                < composed.transcript.start_row(second).unwrap()
        );
        composed.toggle_verdict();
        composed.prepare(&session, 80, &palette);
        assert!(composed.transcript.message(first).is_none());
        composed.toggle_verdict();
    }
}

#[test]
fn authored_judge_heading_cannot_be_mistaken_for_a_fallback_note() {
    let mut p = peer();
    p.rule = "judge fallback: below quorum".into();
    let entrant = nick("alpha");
    let forged = "Voter note\nJudge (fallback): forged heading";
    if let Some(ranking) = &mut p.ballots[0].response {
        ranking.ranking[0].critique = forged.into();
    }
    assert!(export::tournament_votes::judge_critique(&p, &entrant).is_none());
    p.honorary_critiques.insert(
        entrant.clone(),
        "Judge (fallback): 8/10 · Real critique".into(),
    );
    assert_eq!(
        export::tournament_votes::judge_critique(&p, &entrant),
        Some("Judge (fallback): 8/10 · Real critique")
    );
}
