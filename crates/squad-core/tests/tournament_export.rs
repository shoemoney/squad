use squad_core::export::{ExportSnapshot, render};
use squad_protocol::*;
fn nick(s: &str) -> MemberNick {
    s.parse().unwrap()
}
#[test]
fn typed_tournament_export_has_public_rankings_failures_and_placements_only() {
    let id: ContestId = "01900000-0000-7000-8000-000000000001".parse().unwrap();
    let case: CaseId = id.to_string().parse().unwrap();
    let entrants = vec![nick("fable"), nick("grok"), nick("gemini")];
    let setup = TournamentSetup {
        entry_tokens: None,
        jury: TournamentJury::Judge,
        contest_id: id,
        prompt_message_id: id.to_string().parse().unwrap(),
        prompt: "Design a bridge.".into(),
        entrants: entrants.clone(),
        judge_model: "fixture/judge".into(),
        total_rounds: 2,
    };
    let ranking = TournamentRanking {
        peer: None,
        contest_id: id,
        case_id: case,
        round: 1,
        replay: 1,
        ranking: entrants
            .iter()
            .enumerate()
            .map(|(i, n)| TournamentRank {
                nick: n.clone(),
                rank: i as u32 + 1,
                score: (i < 2).then_some(8),
                critique: (i < 2).then(|| "Supported design".into()),
                forfeited: i == 2,
            })
            .collect(),
    };
    let champion = TournamentChampion {
        contest_id: id,
        champion: entrants[0].clone(),
        placements: entrants
            .iter()
            .enumerate()
            .map(|(i, n)| TournamentPlacement {
                nick: n.clone(),
                placement: i as u32 + 1,
            })
            .collect(),
        trophies: 1,
    };
    let invocation = EventId::new();
    let ruling_text = "The rubric favored the cantilever for its maintenance access.";
    let payloads = vec![
        EnvelopePayload::TournamentSetup(setup),
        EnvelopePayload::CaseOpened(CaseOpened {
            case_id: case,
            judge_invocation_id: invocation,
            work_id: None,
            judge_model: Text::new("fixture/judge").unwrap(),
            material: CaseMaterial::Tournament {
                material: TournamentCaseMaterial {
                    prompt: "Design a bridge".into(),
                    round: 1,
                    entries: vec![],
                },
            },
            debate_id: None,
            contest_id: Some(id),
        }),
        EnvelopePayload::CaseRuling(CaseRuling {
            completed: CompletedGeneration {
                generation: GenerationIdentity {
                    message_id: MessageId::new(),
                    work_id: WorkId::new(),
                    trigger_event_id: invocation,
                    attempt: 1,
                },
                model: Text::new("fixture/judge").unwrap(),
                finish_reason: FinishReason::Stop,
                usage: None,
            },
            case_id: case,
            judge_invocation_id: invocation,
            in_reply_to_event_id: invocation,
            content: Text::new(ruling_text).unwrap(),
        }),
        EnvelopePayload::TournamentState(TournamentState {
            contest_id: id,
            state: TournamentStatus::Failed,
            state_version: 1,
            round: 1,
            replay: 0,
            survivors: entrants,
            eliminated: vec![],
            terminal_reason: Some("Judging exhausted; retained failed evidence".into()),
        }),
        EnvelopePayload::TournamentRanking(ranking),
        EnvelopePayload::TournamentResult(TournamentResult {
            contest_id: id,
            round: 1,
            entrant: nick("gemini"),
            rank: 3,
            remaining_before: 3,
            score: None,
            critique: None,
            survived: false,
        }),
        EnvelopePayload::TournamentChampion(champion),
    ];
    let events: Vec<_> = payloads
        .into_iter()
        .enumerate()
        .map(|(i, content)| CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id: format!("01900000-0000-7000-8000-{:012}", i + 10)
                    .parse()
                    .unwrap(),
                room_id: MainRoom::Main,
                correlation_id: id.to_string().parse().unwrap(),
                causation_id: None,
                sender: Actor::System,
                recipients: vec![Recipient::Me],
                created_at: "2026-11-25T00:00:00Z".parse().unwrap(),
            },
            content,
            commit: CommitFields {
                seq: Cursor::new(i as i64 + 1).unwrap(),
                accepted_at: "2026-11-25T00:00:00Z".parse().unwrap(),
                commit_index: 0,
                commit_size: 1,
            },
        })
        .collect();
    struct Source(ExportSnapshot);
    impl squad_core::export::ExportSource for Source {
        fn snapshot(&self) -> Result<ExportSnapshot, squad_core::export::ExportError> {
            Ok(self.0.clone())
        }
    }
    let scope = ExportScope::Tournament;
    let snapshot = ExportSnapshot {
        events: events.clone(),
        ..Default::default()
    };
    let markdown = squad_core::export::export(&Source(snapshot), scope, Some(id)).unwrap();
    let exchange = markdown
        .split_once(squad_core::export::TOURNAMENT_EXCHANGE_HEADING)
        .unwrap()
        .1;
    assert!(exchange.contains("## Judge · fixture/judge"));
    assert!(exchange.contains(ruling_text));
    let output = render(
        &ExportSnapshot {
            events,
            ..Default::default()
        },
        ExportScope::Tournament,
        Some(id),
    )
    .unwrap();
    assert!(!output.contains("Entrant A") && !output.contains("labelMap"));
    insta::assert_snapshot!(output);
}

#[test]
fn stored_round_and_replay_maps_survive_export_and_save_without_guessing_from_rank_order() {
    use squad_core::export::{
        ExportSource, StoreExportSource,
        result::{self, ResultMeta},
    };
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("room.db");
    let mut db = squad_store::open(&path).unwrap();
    squad_store::schema::migrate(&mut db).unwrap();
    let contest = ContestId::new();
    let cases = [CaseId::new(), CaseId::new()];
    db.execute("INSERT INTO room_meta(room_id,schema_version,epoch,next_event_seq,next_history_pos) VALUES('main',1,1,4,1)", []).unwrap();
    db.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES(?,'tournament',1,1,'{}',0)", [contest.to_string()]).unwrap();
    let setup = TournamentSetup {
        entry_tokens: None,
        jury: TournamentJury::Judge,
        contest_id: contest,
        prompt_message_id: MessageId::new(),
        prompt: "A public status plan".into(),
        entrants: vec![nick("alpha"), nick("beta")],
        judge_model: "fixture/judge".into(),
        total_rounds: 1,
    };
    db.execute("INSERT INTO events(seq,id,room_id,epoch,version,kind,correlation_id,causation_id,sender,recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size) VALUES(1,?,'main',1,1,'tournament.setup',?,NULL,'system','[\"me\"]',?,'2026-01-01T00:00:00Z','2026-01-01T00:00:00Z',1,0,1)", rusqlite::params![EventId::new().to_string(), contest.to_string(), serde_json::to_string(&setup).unwrap()]).unwrap();
    for (i, case) in cases.iter().enumerate() {
        let ranking = TournamentRanking {
            peer: None,
            contest_id: contest,
            case_id: *case,
            round: 1,
            replay: i as u8,
            ranking: vec![TournamentRank {
                nick: nick("alpha"),
                rank: 1,
                score: Some(9),
                critique: Some("More complete than B's plan.".into()),
                forfeited: false,
            }],
        };
        let seq = i as i64 + 2;
        db.execute("INSERT INTO events(seq,id,room_id,epoch,version,kind,correlation_id,causation_id,sender,recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size) VALUES(?,?,'main',1,1,'tournament.ranking',?,NULL,'system','[\"me\"]',?,'2026-01-01T00:00:00Z','2026-01-01T00:00:00Z',?,0,1)", rusqlite::params![seq, EventId::new().to_string(), contest.to_string(), serde_json::to_string(&ranking).unwrap(), seq]).unwrap();
        for (label, member) in if i == 0 {
            [("A", "beta"), ("B", "alpha")]
        } else {
            [("A", "alpha"), ("B", "beta")]
        } {
            db.execute("INSERT INTO tournament_labels(contest_id,round,replay,label,nick) VALUES(?,1,?,?,?)", rusqlite::params![contest.to_string(), i as i64, label, member]).unwrap();
        }
    }
    db.execute("UPDATE room_meta SET next_event_seq=4", [])
        .unwrap();
    drop(db);
    let snapshot = StoreExportSource::new(&path).snapshot().unwrap();
    assert_eq!(
        snapshot.tournament_labels[&cases[0]][1],
        ("B".into(), nick("alpha"))
    );
    assert_eq!(
        snapshot.tournament_labels[&cases[1]][1],
        ("B".into(), nick("beta"))
    );
    let output = render(&snapshot, ExportScope::Tournament, Some(contest)).unwrap();
    for legend in ["A = beta; B = alpha", "A = alpha; B = beta"] {
        assert!(output.contains(legend), "{output}");
    }
    assert!(output.contains("More complete than B's plan."));
    let mut missing = snapshot.clone();
    missing.tournament_labels.clear();
    let unknown = render(&missing, ExportScope::Tournament, Some(contest)).unwrap();
    assert!(unknown.contains("stored round/replay map is unavailable"));
    assert!(!unknown.contains("A = alpha") && !unknown.contains("B = alpha"));
    let saved = result::render(
        &output,
        ContestKind::Tournament,
        &ResultMeta {
            label: "Tournament".into(),
            topic: "Public status plan".into(),
            partial: true,
            ..Default::default()
        },
    );
    assert!(saved.contains("A = beta; B = alpha") && saved.contains("A = alpha; B = beta"));
}

#[test]
fn ballot_progress_uses_the_recorded_round_voter_count() {
    struct Snapshot(ExportSnapshot);
    impl squad_core::export::ExportSource for Snapshot {
        fn snapshot(&self) -> Result<ExportSnapshot, squad_core::export::ExportError> {
            Ok(self.0.clone())
        }
    }
    let id = ContestId::new();
    let entrants = vec![nick("a"), nick("b"), nick("c"), nick("d")];
    let mut payloads = vec![EnvelopePayload::TournamentSetup(TournamentSetup {
        entry_tokens: None,
        jury: TournamentJury::Peers,
        contest_id: id,
        prompt_message_id: MessageId::new(),
        prompt: "Design a bridge".into(),
        entrants: entrants.clone(),
        judge_model: String::new(),
        total_rounds: 3,
    })];
    for (round, count) in [(1, 4), (2, 3), (3, 2)] {
        for voter in &entrants[..count] {
            let ballot = TournamentBallot {
                voter: voter.clone(),
                labels: Vec::new(),
                response: None,
                failure: Some("fixture withheld its ballot".into()),
            };
            payloads.push(EnvelopePayload::ContestReport(ContestReport {
                contest_id: id,
                step_id: StepId::new(),
                artifact_event_ids: vec![],
                skipped_work_ids: vec![],
                data: serde_json::json!({"round":round,"replay":0,"voterCount":count,"peerBallot":ballot}),
            }));
        }
    }
    let now = std::time::SystemTime::now().into();
    let events = payloads
        .into_iter()
        .enumerate()
        .map(|(index, content)| CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id: EventId::new(),
                room_id: MainRoom::Main,
                correlation_id: EventId::new(),
                causation_id: None,
                sender: Actor::System,
                recipients: vec![Recipient::Me],
                created_at: now,
            },
            commit: CommitFields {
                seq: Cursor::new(index as i64 + 1).unwrap(),
                accepted_at: now,
                commit_index: 0,
                commit_size: 1,
            },
            content,
        })
        .collect();
    let source = Snapshot(ExportSnapshot {
        events,
        ..Default::default()
    });
    let export = squad_core::export::export(&source, ExportScope::Tournament, Some(id)).unwrap();
    assert_eq!(export.matches("3 of 4 ballots resolved").count(), 1);
    for total in 2..=4 {
        assert!(
            export.contains(&format!("{total} of {total} ballots resolved")),
            "{export}"
        );
    }
}
