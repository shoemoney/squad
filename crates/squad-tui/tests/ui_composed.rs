use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    session::{FakeRoom, RoomPort},
    ui,
};
use std::time::Duration;

fn screen(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| ui::render(app, frame, Duration::ZERO))
        .unwrap();
    let buffer = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
#[tokio::test(start_paused = true)]
async fn composed_screens() {
    let room = FakeRoom::new();
    room.start_demo().await.unwrap();
    let snapshot = room.state().await;
    for (width, height) in [(80, 24), (140, 42)] {
        for stage in ["answers", "debate", "verdict", "pick"] {
            let caps = TerminalCaps::resolve(
                |key| match key {
                    "SQUAD_FX" => Some("off".into()),
                    "COLORTERM" => Some("truecolor".into()),
                    _ => None,
                },
                true,
                (width, height).into(),
            )
            .unwrap();
            let mut app = App::new(caps);
            let mut state = snapshot.clone();
            let end=match stage {
                "answers"=>state.events.iter().position(|e|matches!(e.content,EnvelopePayload::DebateState(_))).unwrap(),
                "debate"=>state.events.iter().position(|e|matches!(&e.content,EnvelopePayload::DebateState(s) if s.state==DebateStatus::Judging)).unwrap(),
                "verdict"=>state.events.iter().position(|e|matches!(e.content,EnvelopePayload::ContestCollecting(_))).unwrap(),
                _=>state.events.len(),
            };
            state.events.truncate(end);
            state.scoreboard = state
                .events
                .iter()
                .rev()
                .find_map(|e| {
                    if let EnvelopePayload::ScoresChanged(s) = &e.content {
                        Some(s.scores.clone())
                    } else {
                        None
                    }
                })
                .unwrap_or_default();
            state.trophies.clear();
            if let Some(b) = state.events.iter().rev().find_map(|e| {
                if let EnvelopePayload::BudgetState(b) = &e.content {
                    Some(b)
                } else {
                    None
                }
            }) {
                state.daily_spend = squad_tui::session::DailySpendView {
                    day: b.day.clone(),
                    spent_usd: b.spent_usd,
                    reserved_usd: b.reserved_usd,
                    limit_usd: b.limit_usd,
                    unknown_calls: b.unknown_calls,
                };
            }

            if stage != "pick" {
                state.context.active_contest = None;
                state.context.pending_pick = None;
            }
            app.session.restore(state);
            let output = screen(&mut app, width, height);
            if stage == "pick" {
                assert!(
                    app.composed.outcome_bar[0].starts_with("grill · waiting for you"),
                    "new pick must show its own pending lifecycle: {output}"
                );
            }
            assert!(!output.contains("RoundRunning"));
            assert!(!output.contains(" · Stop"));
            assert!(!output.contains("Case:"));
            assert!(!output.contains("estimated"));
            assert!(!output.contains("Press Esc again"));
            assert!(output.contains("Input · To"));
            assert!(output.contains("@all your question…"));
            assert!(output.contains("remaining"));
            assert!(!output.lines().any(|l| l.ends_with("Ctrl+C")));
            for word in output.split_whitespace() {
                assert!(word.parse::<EventId>().is_err(), "raw UUID {word}");
            }
            if stage == "verdict" {
                assert!(output.contains("Winner: @claude"), "{output}");
                assert!(output.contains("claude 8.00 : 7.00 openai"));
                assert!(output.contains("Round tally 24 : 21"));
            }
            insta::assert_snapshot!(format!("composed_{stage}_{width}x{height}"), output);
            app.escape(Duration::ZERO);
            assert_eq!(
                screen(&mut app, width, height).contains("Enter: keep running"),
                matches!(stage, "debate" | "pick")
            );
            app.expire(Duration::from_secs(3));
            assert!(!screen(&mut app, width, height).contains("Press Esc again"));
            assert!(app.fx.queue_mut().is_empty());
            if stage == "verdict" {
                use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
                app.handle(
                    Event::Key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)),
                    Duration::ZERO,
                );
                assert!(app.composed.verdict_expanded);
                let expanded = screen(&mut app, width, height);
                assert!(!app.session.transcript.follow);
                assert!(expanded.contains("VERDICT"), "{expanded}");
                assert!(expanded.contains("Winner: @claude"), "{expanded}");
                assert!(expanded.contains("Weighted score"), "{expanded}");
                assert!(expanded.contains("End: back to live"));
                assert!(expanded.contains("Ctrl+C quit"));
                let anchor = app.composed.anchor;
                let resized = screen(&mut app, if width == 80 { 140 } else { 80 }, height);
                assert_eq!(app.composed.anchor, anchor);
                assert!(resized.contains("Winner: @claude"), "{resized}");
                insta::assert_snapshot!(format!("expanded_verdict_{width}x{height}"), expanded);
                app.handle(
                    Event::Key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)),
                    Duration::ZERO,
                );
                assert!(screen(&mut app, width, height).contains("Winner: @claude"));
                app.handle(
                    Event::Key(KeyEvent::new(KeyCode::End, KeyModifiers::NONE)),
                    Duration::ZERO,
                );
                assert!(app.session.transcript.follow);
                assert!(app.composed.anchor.is_none());
                assert!(!screen(&mut app, width, height).contains("End: back to live"));
                app.handle(
                    Event::Key(KeyEvent::new(KeyCode::F(12), KeyModifiers::NONE)),
                    Duration::ZERO,
                );
                let id = app.session.debates.keys().next().unwrap().to_string();
                assert!(screen(&mut app, width, height).contains(&id));
                app.handle(
                    Event::Key(KeyEvent::new(KeyCode::F(12), KeyModifiers::NONE)),
                    Duration::ZERO,
                );
            }
        }
    }
}

#[tokio::test(start_paused = true)]
async fn duplicate_finals_replay_and_inline_turns() {
    let room = FakeRoom::new();
    let started = tokio::time::Instant::now();
    room.start_demo().await.unwrap();
    let duration = started.elapsed();
    assert!(
        (Duration::from_secs(60)..=Duration::from_secs(90)).contains(&duration),
        "showcase duration {duration:?}"
    );
    let mut state = room.state().await;
    let duplicate = state
        .events
        .iter()
        .find(|e| matches!(e.content, EnvelopePayload::MessageFinal(_)))
        .unwrap()
        .clone();
    let mut alternate = duplicate.clone();
    alternate.base.id = EventId::new();
    state.events.push(alternate);
    let caps = TerminalCaps::resolve(
        |key| {
            if key == "SQUAD_FX" {
                Some("off".into())
            } else {
                None
            }
        },
        true,
        (140, 42).into(),
    )
    .unwrap();
    let mut app = App::new(caps);
    app.session.restore(state);
    screen(&mut app, 140, 42);
    assert_eq!(app.session.transcript.cards.len(), 17);
    // Seven ordinary answers, the user question, one debate, one verdict, and grill answer.
    assert_eq!(app.composed.transcript.len(), 12);
    assert!(app.fx.queue_mut().is_empty());
    let before = app.session.transcript.cards.len();
    let mut q = squad_tui::fx::FxQueue::new();
    assert!(!app.session.reduce(
        FeedItem::Committed(duplicate),
        squad_tui::fx::FeedOrigin::Live,
        Duration::ZERO,
        &mut q
    ));
    assert_eq!(app.session.transcript.cards.len(), before);
    assert!(q.is_empty());
}

#[tokio::test]
async fn startup_identities_and_focused_details_are_available_before_replies() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    let room = FakeRoom::new();
    let state = room.state().await;
    assert_eq!(state.models.len(), 7);
    let caps = TerminalCaps::resolve(
        |key| (key == "SQUAD_FX").then(|| "off".into()),
        true,
        (80, 24).into(),
    )
    .unwrap();
    let mut app = App::new(caps);
    app.session.restore(state);
    let output = screen(&mut app, 80, 24);
    for nick in [
        "claude",
        "fable",
        "openai",
        "gemini",
        "grok",
        "muse",
        "perplexity",
    ] {
        assert!(output.contains(nick), "{output}");
    }
    assert!(!output.contains("more · scroll"));
    assert!(!output.contains("model n/a"));
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::F(8), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(screen(&mut app, 80, 24).contains("anthropic/claude-opus-5.5"));
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert_eq!(app.composed.participants.focused, 1);
    assert!(screen(&mut app, 80, 24).contains("anthropic/claude-fable-5.2"));
}

#[test]
fn captured_c_superseded_refusal_replaces_a_previously_cached_failed_history_card() {
    use squad_tui::fx::{ColorTier, FeedOrigin, FxQueue, Palette};
    let fixtures: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "fixtures/demo-c/prd-refusal-and-admission.json"
    ))
    .unwrap();
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (120, 36).into()).unwrap());
    let palette = Palette::new(ColorTier::NoColor);
    let original: ContestId = fixtures[0]["payload"]["contestId"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let message: MessageId = original.to_string().parse().unwrap();
    let mut before = None;
    for item in fixtures {
        let payload = match item["kind"].as_str().unwrap() {
            "bass_ackwards_prd.state" => EnvelopePayload::BassAckwardsPrdState(
                serde_json::from_value(item["payload"].clone()).unwrap(),
            ),
            "bass_ackwards_prd.setup" => EnvelopePayload::BassAckwardsPrdSetup(
                serde_json::from_value(item["payload"].clone()).unwrap(),
            ),
            "contest.preflight" => EnvelopePayload::ContestPreflight(
                serde_json::from_value(item["payload"].clone()).unwrap(),
            ),
            "contest.preflight.result" => EnvelopePayload::ContestPreflightResult(
                serde_json::from_value(item["payload"].clone()).unwrap(),
            ),
            _ => panic!("unreviewed captured event"),
        };
        let now = std::time::SystemTime::now().into();
        let event = CommittedEnvelope {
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
            content: payload,
            commit: CommitFields {
                seq: Cursor::new(item["seq"].as_i64().unwrap()).unwrap(),
                accepted_at: now,
                commit_index: 0,
                commit_size: 1,
            },
        };
        app.session.reduce(
            FeedItem::Committed(event),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
        if item["seq"] == 791 {
            app.composed.prepare(&app.session, 120, &palette);
            let card = app.composed.transcript.message(message).unwrap();
            let text = format!(
                "{}\n{}\n{}",
                card.status,
                card.source,
                card.widget_rows
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            assert!(text.contains("Failed"), "{text}");
            before = Some(app.composed.terminal_exports);
        }
    }
    app.composed.prepare(&app.session, 120, &palette);
    let card = app.composed.transcript.message(message).unwrap();
    let text = format!(
        "{}\n{}\n{}",
        card.status,
        card.source,
        card.widget_rows
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(
        text.contains("Superseded"),
        "old cached failure must be retired: {text}"
    );
    assert!(!text.lines().any(|line| line.trim() == "Failed"), "{text}");
    assert!(
        !text.to_ascii_lowercase().contains("retry"),
        "a superseded refusal must not offer another retry: {text}"
    );
    assert!(app.composed.terminal_exports > before.unwrap());
}

#[test]
fn unsaved_quit_recommends_keep_editing() {
    for (width, height) in [(80, 24), (160, 50)] {
        let mut app =
            App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
        app.input
            .apply(squad_tui::widgets::input::EditorAction::Insert(
                "An unsaved draft\nwith another line".into(),
            ))
            .unwrap();
        app.handle(
            crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char('c'),
                crossterm::event::KeyModifiers::CONTROL,
            )),
            Duration::ZERO,
        );
        assert!(app.quit_confirmation);
        let output = screen(&mut app, width, height);
        assert!(output.contains("Keep editing (recommended)"), "{output}");
        assert!(output.contains("Discard and quit"));
        assert!(output.contains("Esc"));
        if width == 80 {
            insta::assert_snapshot!("unsaved_quit_80x24", output);
        }
    }
}

#[test]
fn human_pause_default_fits_with_exit_at_eighty_columns() {
    for (width, height) in [(80, 24), (160, 50)] {
        let mut app =
            App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
        app.session.snapshot.context.pending_human = Some(parser::PendingHuman {
            contest_id: ContestId::new(),
            kind: ContestKind::Readback,
            state_version: 1,
            step_id: StepId::new(),
            prompt: "A long review question ".repeat(12),
            items: vec![],
            choices: vec![],
            outcome_labels: vec![],
            answers: Default::default(),
        });
        let output = screen(&mut app, width, height);
        if width == 80 {
            insta::assert_snapshot!("human_pause_readback_80x24", output);
        }

        assert!(
            output
                .lines()
                .any(|line| line.contains("(recommended)") && line.contains("/stop")),
            "{output}"
        );
    }
}

#[test]
fn held_unknown_accounting_full_frame() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.session.snapshot.daily_spend = squad_tui::session::DailySpendView {
        day: "2026-12-04".into(),
        spent_usd: 0.5,
        reserved_usd: 1.25,
        limit_usd: 5.,
        unknown_calls: 1,
    };
    app.notice = Some(squad_tui::help::recovery_message(
        &app,
        squad_tui::help::DeadEnd::Accounting,
    ));
    let _ = screen(&mut app, 80, 24);
    app.handle(
        crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::F(7),
            crossterm::event::KeyModifiers::NONE,
        )),
        Duration::ZERO,
    );
    let output = screen(&mut app, 80, 24);
    assert_eq!(output.matches("(recommended)").count(), 1, "{output}");
    assert!(
        output.contains("PANEL · Esc/q/F7 close") && output.contains("F1 help"),
        "{output}"
    );
    assert!(!output.contains("Ctrl+F search"), "{output}");
    insta::assert_snapshot!("unknown_accounting_80x24", output);
}

#[test]
fn long_participant_pause_keeps_action_and_exit_r3() {
    for (width, height) in [(80, 24), (120, 36)] {
        let mut app =
            App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
        app.session.snapshot.context.pending_pick = Some(parser::PendingPick {
            contest_id: ContestId::new(),
            mode: parser::QuestionFirstMode::Debate,
            eligible: vec![
                "abcdefghijklmnopqrstuvwxyzabcde1".parse().unwrap(),
                "zyxwvutsrqponmlkjihgfedcbazyxwv2".parse().unwrap(),
            ],
        });
        let row = squad_tui::pause::default_row(&app.session.snapshot.context).unwrap();
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| {
                frame.render_widget(ratatui::widgets::Paragraph::new(row.clone()), frame.area())
            })
            .unwrap();
        let shown = terminal
            .backend()
            .buffer()
            .content
            .chunks(width as usize)
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            shown
                .lines()
                .any(|line| line.contains("(recommended)") && line.contains("/stop")),
            "{shown}"
        );
    }
}
