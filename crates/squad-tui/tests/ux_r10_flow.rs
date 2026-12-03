use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect};
use squad_protocol::{
    parser::{PendingHuman, PendingPick, QuestionFirstMode, SubmissionMeta},
    *,
};
use squad_tui::{app::App, fx::TerminalCaps, widgets::input::EditorAction};
use std::time::Duration;

fn app() -> App {
    App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap())
}
fn key(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn draw(app: &mut App) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(app, frame, Duration::ZERO))
        .unwrap();
    terminal.backend().buffer().clone()
}

#[test]
fn help_is_above_every_room_overlay_and_does_not_choose_underlying_actions() {
    for surface in ["discard", "paid", "palette", "theme", "details", "toast"] {
        let mut a = app();
        a.input
            .apply(EditorAction::Insert("Keep this draft".into()))
            .unwrap();
        match surface {
            "discard" => a.handle(
                Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
                Duration::ZERO,
            ),
            "paid" => a
                .session
                .snapshot
                .preflights
                .push(PendingPreflight::Contest(ContestPreflight {
                    contest_id: ContestId::new(),
                    kind: ContestKind::Forge,
                    plan_id: PlanId::new(),
                    expires_at: "2099-01-01T00:00:00Z".parse().unwrap(),
                    estimate: DebateEstimate {
                        estimated_usd: 0.1,
                        reserved_usd: 0.2,
                        remaining_usd: 10.0,
                        model_calls: 3,
                    },
                    participants: vec!["a".parse().unwrap()],
                    confirmation_required: true,
                    warning: None,
                    settings: serde_json::json!({}),
                })),
            "palette" => a.palette = Some(squad_tui::palette::Palette::from_app(&a)),
            "theme" => a.open_themes(),
            "details" => a.transient = Some("Status details\nRetained detail".into()),
            "toast" => a.notice = Some("A toast must remain below help".into()),
            _ => unreachable!(),
        }
        key(&mut a, KeyCode::F(1));
        assert!(a.help.is_some(), "{surface}");
        let actual = draw(&mut a);
        let mut expected = Buffer::empty(Rect::new(0, 0, 80, 24));
        squad_tui::widgets::help::render_themed(
            a.help.as_ref().unwrap(),
            expected.area,
            &mut expected,
            &a.theme,
        );
        let rect = squad_tui::widgets::help::modal_rect(expected.area).unwrap();
        for y in rect.y..rect.bottom() {
            for x in rect.x..rect.right() {
                assert_eq!(
                    actual[(x, y)].symbol(),
                    expected[(x, y)].symbol(),
                    "{surface} at {x},{y}"
                );
            }
        }
        for code in [
            KeyCode::Char('y'),
            KeyCode::Char('n'),
            KeyCode::Enter,
            KeyCode::Char('a'),
            KeyCode::Char('z'),
        ] {
            key(&mut a, code);
            assert!(!a.quit && a.pending.is_none(), "{surface}: {code:?}");
            assert_eq!(a.input.text(), "Keep this draft", "{surface}: {code:?}");
        }
        if surface == "discard" {
            assert!(a.quit_confirmation && a.help.is_some());
            key(&mut a, KeyCode::Esc);
            assert!(a.help.is_none() && a.quit_confirmation);
            let text = draw(&mut a)
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>();
            assert!(text.contains("▶ [Enter / Esc / n] Keep editing"));
            key(&mut a, KeyCode::Enter);
            assert!(!a.quit_confirmation && !a.quit);
        }
    }
}

#[test]
fn empty_enter_uses_suggested_live_participants_with_normal_validation() {
    for (mode, count) in [
        (QuestionFirstMode::Debate, 2),
        (QuestionFirstMode::Grill, 1),
    ] {
        let mut a = app();
        let eligible = ["alpha", "beta", "gamma"]
            .map(|n| n.parse().unwrap())
            .to_vec();
        a.session.snapshot.context.roster = eligible.clone();
        let id = ContestId::new();
        a.session.snapshot.context.pending_pick = Some(PendingPick {
            contest_id: id,
            mode,
            eligible: eligible.clone(),
        });
        let label = squad_tui::pause::default_row(&a.session.snapshot.context).unwrap();
        assert!(label.starts_with("> [Enter] Use @alpha"));
        key(&mut a, KeyCode::Enter);
        assert!(
            matches!(&a.pending, Some(Request::ContestPick {contest_id, nicks, ..}) if *contest_id == id && *nicks == eligible[..count]),
            "{:?}",
            a.notice
        );
    }
}

#[test]
fn empty_enter_accepts_census_plan_and_labels_the_pause_correctly() {
    let mut a = app();
    a.session.snapshot.context.active_contest = Some(ContestState::Census(census::CensusState {
        contest_id: ContestId::new(),
        state_version: 2,
        status: census::CensusStatus::WaitingForPlan,
        pass: 1,
        plan_version: 1,
        step_id: Some(StepId::new()),
        artifact_event_ids: vec![],
        unfinished_work_ids: vec![],
        terminal_reason: None,
    }));
    let state = a.session.snapshot.context.active_contest.clone().unwrap();
    let id = match &state {
        ContestState::Census(state) => state.contest_id,
        _ => unreachable!(),
    };
    a.session.contests.entry(id).or_default().state = Some(state);
    let text = draw(&mut a)
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(
        text.contains("Review the plan") && text.contains("[Enter] Accept the current plan"),
        "{text}"
    );
    assert!(!text.contains("Choose participants"), "{text}");
    let label = squad_tui::pause::default_row(&a.session.snapshot.context).unwrap();
    assert!(label.contains("Accept the current plan"));
    key(&mut a, KeyCode::Enter);
    assert!(
        matches!(a.pending, Some(Request::CensusContinue { .. })),
        "{:?}",
        a.notice
    );
}

#[test]
fn every_committed_human_prompt_has_an_explicit_parser_checked_default() {
    for kind in [
        ContestKind::Readback,
        ContestKind::Debugging,
        ContestKind::BassAckwardsPrd,
    ] {
        let mut a = app();
        a.session.snapshot.context.pending_human = Some(PendingHuman {
            contest_id: ContestId::new(),
            kind,
            state_version: 2,
            step_id: StepId::new(),
            prompt: "Review this result".into(),
            items: vec!["one".into()],
            choices: vec![],
            outcome_labels: vec!["O1".into()],
            answers: Default::default(),
        });
        let row = squad_tui::pause::default_row(&a.session.snapshot.context).unwrap();
        assert!(
            row.contains("[Enter]") && row.contains("/continue"),
            "{kind:?}"
        );
        let parsed = squad_tui::validation::validate(
            "",
            &SubmissionMeta::default(),
            &a.session.snapshot.context,
        )
        .unwrap();
        assert!(matches!(
            parsed.parsed,
            ParsedInput::Slash {
                action: squad_protocol::parser::SlashAction::Continue { plan: None },
                ..
            }
        ));
        key(&mut a, KeyCode::Enter);
        assert!(
            matches!(a.pending, Some(Request::HumanAnswer { text: None, .. })),
            "{kind:?}: {:?}",
            a.notice
        );
    }
}

#[test]
fn guided_blow_up_accepts_the_fenced_material_its_help_recommends() {
    for text in [
        "An unsafe plan",
        "```\nAn unsafe plan with @mentions and $commands\n```",
    ] {
        let mut a = app();
        a.session.snapshot.context.roster = ["alpha", "beta", "gamma"]
            .map(|n| n.parse().unwrap())
            .to_vec();
        a.guided.screen = Some(squad_tui::guided::Screen::Input(
            squad_tui::guided::Door::Break,
            "$blow_it_up".into(),
        ));
        a.handle(Event::Paste(text.into()), Duration::ZERO);
        key(&mut a, KeyCode::Enter);
        key(&mut a, KeyCode::Enter);
        let expected = if text.starts_with("```") {
            text.to_owned()
        } else {
            format!("```\n{text}\n```")
        };
        assert!(
            matches!(&a.pending, Some(Request::UserMessage { input, parsed: ParsedInput::BlowItUp { source: squad_protocol::parser::PlanSource::Pasted { text: material }, .. }, .. }) if input.text.as_str().ends_with(&expected) && material == &expected),
            "submitted material differs: {:?}",
            a.pending
        );
        assert!(
            a.guided.screen.is_none() && a.pending.is_some(),
            "{text}: {:?}",
            a.notice
        );
    }
}

#[test]
fn insufficient_live_participants_preselects_an_explicit_cancel() {
    let mut a = app();
    a.session.snapshot.context.pending_pick = Some(PendingPick {
        contest_id: ContestId::new(),
        mode: QuestionFirstMode::Debate,
        eligible: vec![],
    });
    let row = squad_tui::pause::default_row(&a.session.snapshot.context).unwrap();
    assert!(row.contains("[Enter] Cancel selection") && row.contains("not enough eligible"));
    key(&mut a, KeyCode::Enter);
    assert!(
        matches!(a.pending, Some(Request::Stop { .. })),
        "{:?}",
        a.notice
    );
}

#[test]
fn backing_out_of_attack_participants_restores_original_unwrapped_material() {
    let mut a = app();
    a.guided.screen = Some(squad_tui::guided::Screen::Input(
        squad_tui::guided::Door::Break,
        "$blow_it_up".into(),
    ));
    a.handle(
        Event::Paste("Original editable plan".into()),
        Duration::ZERO,
    );
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Esc);
    assert_eq!(a.input.text(), "Original editable plan");
    assert!(matches!(
        a.guided.screen,
        Some(squad_tui::guided::Screen::Input(..))
    ));
}

#[test]
fn saved_material_never_intercepts_the_committed_pause_default() {
    for case in 0..6 {
        let mut a = app();
        a.guided.screen = None;
        a.focus_input = true;
        a.session.followup_cards.insert(
            MessageId::new(),
            FollowupDisplay {
                message: "Earlier saved task".into(),
                attachment: "Retained material".into(),
                rows: vec![],
            },
        );
        let contest_id = ContestId::new();
        match case {
            0 | 1 => {
                let eligible = vec!["alpha".parse().unwrap(), "beta".parse().unwrap()];
                a.session.snapshot.context.roster = eligible.clone();
                a.session.snapshot.context.pending_pick = Some(PendingPick {
                    contest_id,
                    mode: if case == 0 {
                        QuestionFirstMode::Debate
                    } else {
                        QuestionFirstMode::Grill
                    },
                    eligible,
                });
            }
            2 => {
                let state = ContestState::Census(census::CensusState {
                    contest_id,
                    state_version: 2,
                    status: census::CensusStatus::WaitingForPlan,
                    pass: 1,
                    plan_version: 1,
                    step_id: Some(StepId::new()),
                    artifact_event_ids: vec![],
                    unfinished_work_ids: vec![],
                    terminal_reason: None,
                });
                a.session.snapshot.context.active_contest = Some(state.clone());
                a.session.contests.entry(contest_id).or_default().state = Some(state);
            }
            _ => {
                a.session.snapshot.context.pending_human = Some(PendingHuman {
                    contest_id,
                    kind: [
                        ContestKind::Readback,
                        ContestKind::Debugging,
                        ContestKind::BassAckwardsPrd,
                    ][case - 3],
                    state_version: 2,
                    step_id: StepId::new(),
                    prompt: "Review this result".into(),
                    items: vec!["one".into()],
                    choices: vec![],
                    outcome_labels: vec!["O1".into()],
                    answers: Default::default(),
                })
            }
        }
        assert!(squad_tui::pause::continuation(&a.session.snapshot.context).is_some());
        key(&mut a, KeyCode::Enter);
        assert!(
            a.transient.is_none(),
            "case {case}: saved details intercepted the pause"
        );
        let expected = match case {
            0 | 1 => matches!(a.pending, Some(Request::ContestPick { .. })),
            2 => matches!(a.pending, Some(Request::CensusContinue { .. })),
            _ => matches!(a.pending, Some(Request::HumanAnswer { text: None, .. })),
        };
        assert!(expected, "case {case}: {:?}", a.notice);
    }
}

#[test]
fn captured_light_quit_help_is_visible_at_120_by_36_and_preserves_draft() {
    let mut a = App::new(
        TerminalCaps::resolve(
            |key| match key {
                "COLORFGBG" => Some("0;15".into()),
                "TERM" => Some("xterm-256color".into()),
                "COLORTERM" => Some("truecolor".into()),
                _ => None,
            },
            false,
            (120, 36).into(),
        )
        .unwrap(),
    );
    a.input.restore_submission("Keep this draftx");
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    key(&mut a, KeyCode::F(1));
    let mut terminal = Terminal::new(TestBackend::new(120, 36)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(&mut a, frame, Duration::ZERO))
        .unwrap();
    let actual = terminal.backend().buffer();
    let mut expected = Buffer::empty(Rect::new(0, 0, 120, 36));
    squad_tui::widgets::help::render_themed(
        a.help.as_ref().unwrap(),
        expected.area,
        &mut expected,
        &a.theme,
    );
    let rect = squad_tui::widgets::help::modal_rect(expected.area).unwrap();
    for y in rect.y..rect.bottom() {
        for x in rect.x..rect.right() {
            assert_eq!(
                actual[(x, y)].symbol(),
                expected[(x, y)].symbol(),
                "at {x},{y}"
            );
        }
    }
    key(&mut a, KeyCode::Char('y'));
    assert!(!a.quit && a.quit_confirmation);
    key(&mut a, KeyCode::Esc);
    key(&mut a, KeyCode::Enter);
    assert!(!a.quit && !a.quit_confirmation);
    assert_eq!(a.input.text(), "Keep this draftx");
}
