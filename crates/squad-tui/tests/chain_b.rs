use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    session::Session,
};
use std::time::Duration;
fn app() -> App {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    a.guided.screen = None;
    a.fx.set_level(squad_tui::fx::FxLevel::Off);
    a
}
fn at(seconds: u64) -> DateTime {
    "2026-12-02T07:22:00Z".parse::<DateTime>().unwrap() + Duration::from_secs(seconds)
}
fn commit(s: &mut Session, payload: EnvelopePayload, seconds: u64) -> EventId {
    let id = EventId::new();
    s.reduce(
        FeedItem::Committed(CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id,
                room_id: MainRoom::Main,
                correlation_id: id,
                causation_id: None,
                sender: Actor::System,
                recipients: vec![Recipient::Me],
                created_at: at(seconds),
            },
            commit: CommitFields {
                seq: Cursor::new(s.snapshot.events.len() as i64 + 1).unwrap(),
                accepted_at: at(seconds),
                commit_index: 0,
                commit_size: 1,
            },
            content: payload,
        }),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
    id
}
fn state(id: ContestId, phase: TournamentStatus, version: u64, replay: u8) -> EnvelopePayload {
    EnvelopePayload::TournamentState(TournamentState {
        contest_id: id,
        state: phase,
        state_version: version,
        round: 2,
        replay,
        survivors: vec!["ernie".parse().unwrap(), "super".parse().unwrap()],
        eliminated: vec![],
        terminal_reason: None,
    })
}
fn work(
    id: WorkId,
    contest: Option<ContestId>,
    target: Target,
    status: WorkStatus,
) -> WorkStateEvent {
    WorkStateEvent {
        work_id: id,
        trigger_event_id: EventId::new(),
        target,
        context_id: ContextId("main".into()),
        attempt: 1,
        status,
        error: None,
        debate_id: None,
        case_id: None,
        contest_id: contest,
    }
}
fn capture(a: &mut App, name: &str) -> String {
    let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
    t.draw(|f| squad_tui::ui::render(a, f, Duration::ZERO))
        .unwrap();
    capture_buffer(t.backend().buffer(), name)
}
fn capture_buffer(b: &ratatui::buffer::Buffer, name: &str) -> String {
    let text = (0..24)
        .map(|y| (0..80).map(|x| b[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    if let Ok(dir) = std::env::var("SQUAD_CHAIN_B_CAPTURES") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(format!("{dir}/{name}.txt"), &text).unwrap();
    }
    text
}
fn press(a: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    a.handle(Event::Key(KeyEvent::new(code, modifiers)), Duration::ZERO);
}
#[test]
fn run08_round_two_answer_replay_retires_old_judge_clock() {
    let mut a = app();
    let id = ContestId::new();
    let judge = WorkId::new();
    let ernie = WorkId::new();
    commit(
        &mut a.session,
        state(id, TournamentStatus::Judging, 6, 0),
        0,
    );
    commit(
        &mut a.session,
        EnvelopePayload::WorkState(work(judge, Some(id), Target::Judge, WorkStatus::Running)),
        0,
    );
    commit(
        &mut a.session,
        EnvelopePayload::SystemNotice(SystemNotice {
            code: "PROVIDER_LIMITS".parse().unwrap(),
            text: "each model has up to 2 min".parse().unwrap(),
            work_id: Some(judge),
            debate_id: None,
            case_id: None,
            contest_id: Some(id),
        }),
        0,
    );
    commit(
        &mut a.session,
        state(id, TournamentStatus::Answering, 7, 1),
        97,
    );
    commit(
        &mut a.session,
        EnvelopePayload::WorkState(work(
            ernie,
            Some(id),
            Target::Member("ernie".parse().unwrap()),
            WorkStatus::Running,
        )),
        97,
    );
    commit(
        &mut a.session,
        EnvelopePayload::SystemNotice(SystemNotice {
            code: "PROVIDER_LIMITS".parse().unwrap(),
            text: "each model has up to 10 min".parse().unwrap(),
            work_id: Some(ernie),
            debate_id: None,
            case_id: None,
            contest_id: Some(id),
        }),
        97,
    );
    let hint = a.session.provider_wait_hint(at(98)).unwrap();
    assert!(
        hint.starts_with("Revising · 0 of 2 in · 0:01 / 10 min"),
        "{hint}"
    );
    assert!(!a.session.work_in_flight(judge));
    assert!(!a.session.provider_limit_details().contains("2 min"));
    assert!(!hint.contains("judge:"));
    // Render uses wall time, so rebase both clocks without changing their order.
    let shift: Duration = std::time::SystemTime::now()
        .duration_since(at(98).into())
        .unwrap();
    let mut snapshot = a.session.snapshot.clone();
    for e in &mut snapshot.events {
        e.base.created_at += shift;
    }
    a.session = Session::default();
    a.session.restore(snapshot);
    let screen = capture(&mut a, "answer-replay");
    assert!(screen.contains("Revising") && screen.contains("of 2 in"));
    assert!(!screen.contains("judge: this attempt"));
    assert!(!screen.contains("ernie: this attempt"));
    commit(
        &mut a.session,
        state(id, TournamentStatus::Failed, 8, 1),
        99,
    );
    assert!(a.session.provider_wait_hint(at(100)).is_none());
    capture(&mut a, "settled-tournament");
}
#[test]
fn committed_ranking_settles_the_exact_judge_card() {
    let mut a = app();
    let id = ContestId::new();
    let case = CaseId::new();
    commit(
        &mut a.session,
        EnvelopePayload::CaseOpened(CaseOpened {
            case_id: case,
            judge_invocation_id: EventId::new(),
            work_id: None,
            judge_model: "fixture/judge".parse().unwrap(),
            material: CaseMaterial::Tournament {
                material: TournamentCaseMaterial {
                    prompt: "Choose a queue design".into(),
                    round: 1,
                    entries: vec![],
                },
            },
            debate_id: None,
            contest_id: Some(id),
        }),
        0,
    );
    commit(
        &mut a.session,
        EnvelopePayload::TournamentRanking(TournamentRanking {
            peer: None,
            contest_id: id,
            case_id: case,
            round: 1,
            replay: 0,
            ranking: vec![
                TournamentRank {
                    nick: "ernie".parse().unwrap(),
                    rank: 1,
                    score: Some(9),
                    critique: None,
                    forfeited: false,
                },
                TournamentRank {
                    nick: "super".parse().unwrap(),
                    rank: 2,
                    score: Some(6),
                    critique: None,
                    forfeited: false,
                },
            ],
        }),
        1,
    );
    let screen = capture(&mut a, "judged-round");
    assert!(
        screen.contains("Round 1 results")
            && screen.contains("#1 @ernie · 9/10")
            && screen.contains("✂ Cut @super"),
        "{screen}"
    );
    assert!(!screen.contains("awaiting ruling"));
}
#[test]
fn presence_only_footer_names_the_member_and_stops_after_settlement() {
    let mut a = app();
    let id = WorkId::new();
    a.session.snapshot.participants.push(Presence {
        nick: "ernie".parse().unwrap(),
        status: PresenceStatus::Streaming,
        work_id: Some(id),
        queue_depth: 0,
        error_code: None,
        observed_at: at(0),
    });
    assert!(
        a.session
            .provider_wait_hint(at(8))
            .unwrap()
            .starts_with("ernie:")
    );
    commit(
        &mut a.session,
        EnvelopePayload::WorkState(work(
            id,
            None,
            Target::Member("ernie".parse().unwrap()),
            WorkStatus::Completed,
        )),
        9,
    );
    assert!(a.session.provider_wait_hint(at(10)).is_none());
    a.session.snapshot.context.roster = vec!["ernie".parse().unwrap()];
    let screen = capture(&mut a, "settled-presence");
    assert!(
        !screen.contains("streaming") && !screen.contains("replying"),
        "{screen}"
    );
}
#[test]
fn work_cards_never_regress_to_running_within_a_settled_attempt() {
    use squad_tui::widgets::contest_status::WorkCard;
    for terminal in [
        WorkStatus::Completed,
        WorkStatus::Failed,
        WorkStatus::Cancelled,
    ] {
        let mut w = work(WorkId::new(), None, Target::Judge, terminal);
        let card = WorkCard::from_event(&w);
        w.status = WorkStatus::Running;
        assert!(!card.accepts(&WorkCard::from_event(&w)));
        w.attempt += 1;
        assert!(card.accepts(&WorkCard::from_event(&w)));
    }
}
// Execute the advertised path rather than merely recognizing its key names.
fn follow_retry_hint(a: &mut App) {
    assert!(a.session.transcript.cards.values().any(|c| {
        c.text
            .contains("From Input: F6, then ↑/↓ to this reply, then t")
    }));
    assert!(a.focus_input);
    press(a, KeyCode::F(6), KeyModifiers::NONE);
    assert!(!a.focus_input);
    for _ in 0..a.session.snapshot.context.records.len() + 1 {
        if a.msg_focus
            .and_then(|id| a.session.snapshot.context.record(id))
            .and_then(|r| r.message_id)
            .and_then(|id| a.session.transcript.cards.get(&id))
            .is_some_and(|c| c.work_id.is_some_and(|w| a.session.can_retry(w)))
        {
            break;
        }
        press(a, KeyCode::Up, KeyModifiers::NONE);
    }
    press(a, KeyCode::Char('t'), KeyModifiers::NONE);
    assert!(
        matches!(a.pending, Some(Request::Retry { .. })),
        "{:?}",
        a.notice
    );
}
#[test]
fn visible_retry_hint_works_for_every_provider_failure_live_and_resumed() {
    for code in [
        ErrorCode::PROVIDER_ERROR,
        ErrorCode::RATE_LIMITED,
        ErrorCode::PROVIDER_TIMEOUT,
        ErrorCode::PROVIDER_NETWORK_ERROR,
    ] {
        for resumed in [false, true] {
            let mut a = app();
            let id = WorkId::new();
            let mut w = work(
                id,
                None,
                Target::Member("ernie".parse().unwrap()),
                WorkStatus::Failed,
            );
            w.error=Some(serde_json::from_value(serde_json::json!({"code":code,"text":"Fixture provider failed","retryable":true,"workId":id,"providerStatus":429})).unwrap());
            commit(&mut a.session, EnvelopePayload::WorkState(w), 0);
            if resumed {
                let snapshot = a.session.snapshot.clone();
                a.session.restore(snapshot);
            }
            capture(
                &mut a,
                if resumed {
                    "retry-resumed"
                } else {
                    "retry-live"
                },
            );
            follow_retry_hint(&mut a);
        }
    }
}

#[path = "support/visible_hints.rs"]
mod visible_hints;
#[test]
fn room_footer_hints_work_in_idle_running_and_failed_states() {
    for phase in 0..3 {
        let make = || {
            let mut a = app();
            if phase > 0 {
                let mut w = work(
                    WorkId::new(),
                    None,
                    Target::Member("ernie".parse().unwrap()),
                    if phase == 1 {
                        WorkStatus::Running
                    } else {
                        WorkStatus::Failed
                    },
                );
                if phase == 2 {
                    w.error=Some(serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR","text":"Fixture failure","retryable":true,"workId":w.work_id})).unwrap());
                }
                commit(&mut a.session, EnvelopePayload::WorkState(w), 0);
            }
            a
        };
        visible_hints::assert_visible_keys_work(
            make,
            &[
                ("Ctrl+F".into(), KeyCode::Char('f'), KeyModifiers::CONTROL),
                ("F6".into(), KeyCode::F(6), KeyModifiers::NONE),
                ("F1".into(), KeyCode::F(1), KeyModifiers::NONE),
                ("Ctrl+C".into(), KeyCode::Char('c'), KeyModifiers::CONTROL),
                ("Ctrl+P".into(), KeyCode::Char('p'), KeyModifiers::CONTROL),
            ],
        );
    }
}
#[test]
fn limits_notice_alone_never_keeps_a_live_timer() {
    let mut a = app();
    commit(
        &mut a.session,
        EnvelopePayload::SystemNotice(SystemNotice {
            code: "PROVIDER_LIMITS".parse().unwrap(),
            text: "each model has up to 2 min".parse().unwrap(),
            work_id: Some(WorkId::new()),
            debate_id: None,
            case_id: None,
            contest_id: None,
        }),
        0,
    );
    assert!(a.session.provider_wait_hint(at(98)).is_none());
}

#[test]
fn settled_debate_and_grill_cards_retire_waiting_and_streaming_rows() {
    use squad_tui::widgets::debate::{DebateView, TurnView};
    let mut a = app();
    let id = ContestId::new();
    let s = DebateState {
        debate_id: id,
        state: DebateStatus::Stopped,
        debaters: ["ernie".parse().unwrap(), "super".parse().unwrap()],
        round: 1,
        total_rounds: 1,
        judge_model: "fixture/judge".into(),
        judge_requested: false,
        state_version: 2,
        terminal_reason: None,
        case_id: None,
        case_ids: vec![],
    };
    commit(&mut a.session, EnvelopePayload::DebateState(s.clone()), 0);
    let mut view = DebateView::from(&s);
    view.banner_mode = squad_core::banner::BannerMode::Off;
    view.rounds[0].turns.push(TurnView {
        nick: "ernie".parse().unwrap(),
        text: "Partial queue design".into(),
        status: "streaming".into(),
        attempt: 1,
        is_final: false,
    });
    let mut buffer = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
    squad_tui::widgets::debate::render(
        &view,
        buffer.area,
        &mut buffer,
        &squad_tui::fx::Palette::new(squad_tui::fx::ColorTier::NoColor),
    );
    let screen = capture_buffer(&buffer, "settled-debate");
    assert!(
        screen.contains("did not speak") && screen.contains("incomplete"),
        "{screen}"
    );
    assert!(!screen.contains("waiting") && !screen.contains("streaming"));
    let mut a = app();
    let id = ContestId::new();
    commit(
        &mut a.session,
        EnvelopePayload::GrillState(GrillState {
            contest_id: id,
            state: GrillStatus::Failed,
            state_version: 2,
            round: 1,
            total_rounds: 1,
            leader: "ernie".parse().unwrap(),
            griller_order: vec!["super".parse().unwrap()],
            turn: 0,
            plan_version: 1,
            questions_asked: 1,
            passed: 0,
            terminal_reason: None,
        }),
        0,
    );
    use squad_tui::widgets::grill::{Exchange, Turn, TurnContent};
    a.session.grills.get_mut(&id).unwrap().turns.push(Turn {
        round: 1,
        griller: "super".into(),
        angle: "reliability".into(),
        status: "awaiting answer".into(),
        content: TurnContent::Questions(vec![Exchange {
            question: "What if the queue fails?".into(),
            ..Default::default()
        }]),
    });
    let view = &a.session.grills[&id];
    let mut buffer = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
    squad_tui::widgets::grill::render(
        view,
        buffer.area,
        &mut buffer,
        &squad_tui::fx::Palette::new(squad_tui::fx::ColorTier::NoColor),
    );
    let screen = capture_buffer(&buffer, "settled-grill");
    assert!(screen.contains("ended without an answer"), "{screen}");
    assert!(!screen.contains("awaiting answer"));
}
#[test]
fn replay_and_terminal_tournament_entries_stop_waiting() {
    let mut a = app();
    let id = ContestId::new();
    commit(
        &mut a.session,
        EnvelopePayload::TournamentSetup(TournamentSetup {
            entry_tokens: None,
            jury: TournamentJury::Judge,
            contest_id: id,
            prompt_message_id: MessageId::new(),
            prompt: "Choose a reliable queue".into(),
            entrants: vec!["ernie".parse().unwrap(), "super".parse().unwrap()],
            judge_model: "fixture/judge".into(),
            total_rounds: 1,
        }),
        0,
    );
    commit(
        &mut a.session,
        state(id, TournamentStatus::Answering, 1, 0),
        0,
    );
    commit(
        &mut a.session,
        state(id, TournamentStatus::Answering, 2, 1),
        1,
    );
    let rounds = &a.session.tournaments[&id].rounds;
    assert!(
        rounds[0]
            .entries
            .iter()
            .all(|e| e.status == "did not finish")
    );
    assert!(rounds[1].entries.iter().all(|e| e.status == "waiting"));
    commit(
        &mut a.session,
        state(id, TournamentStatus::Stopped, 3, 1),
        2,
    );
    assert!(
        a.session.tournaments[&id]
            .rounds
            .iter()
            .flat_map(|r| &r.entries)
            .all(|e| e.status == "did not finish")
    );
    let screen = capture(&mut a, "settled-entries");
    assert!(!screen.contains("waiting"));
}

#[test]
fn terminal_peer_vote_details_never_wait_for_missing_ballots() {
    let mut a = app();
    let id = ContestId::new();
    commit(
        &mut a.session,
        EnvelopePayload::TournamentSetup(TournamentSetup {
            entry_tokens: None,
            jury: TournamentJury::Peers,
            contest_id: id,
            prompt_message_id: MessageId::new(),
            prompt: "Choose a reliable queue".into(),
            entrants: vec!["ernie".parse().unwrap(), "super".parse().unwrap()],
            judge_model: "peers".into(),
            total_rounds: 1,
        }),
        0,
    );
    commit(
        &mut a.session,
        state(id, TournamentStatus::Answering, 1, 0),
        0,
    );
    commit(
        &mut a.session,
        EnvelopePayload::CaseOpened(CaseOpened {
            case_id: CaseId::new(),
            judge_invocation_id: EventId::new(),
            work_id: None,
            judge_model: "fixture/judge".parse().unwrap(),
            material: CaseMaterial::Tournament {
                material: TournamentCaseMaterial {
                    prompt: "Choose a queue".into(),
                    round: 2,
                    entries: vec![],
                },
            },
            debate_id: None,
            contest_id: Some(id),
        }),
        1,
    );
    commit(
        &mut a.session,
        state(id, TournamentStatus::Stopped, 2, 0),
        2,
    );
    a.composed.toggle_verdict();
    let screen = capture(&mut a, "settled-votes");
    assert!(
        !screen.contains("awaiting ballot") && !screen.contains("awaiting tie"),
        "{screen}"
    );
    assert!(
        screen.contains("voting ended")
            || screen.contains("ballot unavailable")
            || screen.contains("Tournament · stopped"),
        "{screen}"
    );
}

#[test]
fn nancy_cutoff_and_replacement_reason_are_visible_at_both_sizes() {
    for (width, height) in [(80, 24), (120, 36)] {
        let mut a = app();
        let id = ContestId::new();
        commit(
            &mut a.session,
            EnvelopePayload::NegativeNancyState(NegativeNancyState {
                contest_id: id,
                state_version: 1,
                state: NegativeNancyStatus::Revising,
                step_id: None,
                round: 1,
                artifact_event_ids: vec![],
                terminal_reason: None,
                finished: None,
            }),
            0,
        );
        let prior = WorkId::new();
        let replacement = WorkId::new();
        let mut original = work(
            prior,
            Some(id),
            Target::Member("ultra".parse().unwrap()),
            WorkStatus::Running,
        );
        let notice = |code: &str, text: &str, work_id| {
            EnvelopePayload::SystemNotice(SystemNotice {
                code: Text::diagnostic(code),
                text: Text::diagnostic(text),
                work_id: Some(work_id),
                contest_id: Some(id),
                debate_id: None,
                case_id: None,
            })
        };
        let limits = "Execution cutoff: 180 s\neach model has up to 10 min\nEach attempt: up to 600 s total.";
        commit(
            &mut a.session,
            EnvelopePayload::WorkState(original.clone()),
            1,
        );
        commit(&mut a.session, notice("PROVIDER_LIMITS", limits, prior), 1);
        commit(
            &mut a.session,
            notice(
                "PROVIDER_LIMITS",
                &format!("ultra: no response\n{limits}"),
                prior,
            ),
            100,
        );
        assert!(
            a.session
                .provider_wait_hint(at(101))
                .unwrap()
                .contains("1:40 / 180 s")
        );
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let frame = |a: &mut App, terminal: &mut Terminal<TestBackend>| {
            terminal
                .draw(|f| squad_tui::ui::render(a, f, Duration::ZERO))
                .unwrap();
            terminal
                .backend()
                .buffer()
                .content
                .chunks(usize::from(width))
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n")
        };
        let visible = frame(&mut a, &mut terminal);
        assert!(
            visible.contains("/ 180 s") && !visible.contains("/ 10 min"),
            "{visible}"
        );
        press(&mut a, KeyCode::F(1), KeyModifiers::NONE);
        let visible = frame(&mut a, &mut terminal);
        assert!(
            visible
                .replace('│', " ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .contains("execution cutoff of 180 s"),
            "{visible}"
        );
        press(&mut a, KeyCode::Esc, KeyModifiers::NONE);

        let mut next = WorkStateEvent {
            work_id: replacement,
            status: WorkStatus::Queued,
            ..original.clone()
        };
        original.status = WorkStatus::Failed;
        commit(&mut a.session, EnvelopePayload::WorkState(original), 181);
        commit(
            &mut a.session,
            EnvelopePayload::WorkState(next.clone()),
            181,
        );
        commit(
            &mut a.session,
            notice(
                "MODEL_FAILOVER",
                "ultra ran out of time. super is revising instead.",
                prior,
            ),
            181,
        );
        next.status = WorkStatus::Running;
        commit(&mut a.session, EnvelopePayload::WorkState(next), 182);
        commit(
            &mut a.session,
            notice("PROVIDER_LIMITS", limits, replacement),
            182,
        );
        let hint = a.session.provider_wait_hint(at(183)).unwrap();
        assert!(
            hint.contains("ultra · super: this attempt 0:01 / 180 s"),
            "{hint}"
        );
        let visible = frame(&mut a, &mut terminal);
        assert!(
            visible.contains("ultra ran out of time. super is revising instead."),
            "{visible}"
        );
        assert!(
            visible.contains("New attempt") && visible.contains("/stop cancels"),
            "{visible}"
        );
    }
}
