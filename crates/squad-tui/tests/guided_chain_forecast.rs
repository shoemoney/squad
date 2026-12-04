use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps};
use std::time::Duration;
fn app() -> App {
    let mut app = App::new(
        TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(120, 36)).unwrap(),
    );
    app.guided.enabled = true;
    app.viewport_size = ratatui::layout::Size::new(120, 36);
    app
}
fn paid_plan() -> PendingPreflight {
    PendingPreflight::Contest(ContestPreflight {
        contest_id: ContestId::new(),
        kind: ContestKind::Tournament,
        plan_id: PlanId::new(),
        expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: 2.3498,
            reserved_usd: 3.5246,
            remaining_usd: 4.,
            model_calls: 9,
        },
        participants: ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into(),
        confirmation_required: true,
        warning: None,
        settings: serde_json::json!({"guidedChain":{"stages":[{"stage":"tournament","firstPassBoundUsd":2.3498,"reservedUsd":3.5246,"unavailable":null},{"stage":"attack","firstPassBoundUsd":4.74,"reservedUsd":12.66,"unavailable":null},{"stage":"patch","firstPassBoundUsd":0.1,"reservedUsd":0.2,"unavailable":null},{"stage":"nancy","firstPassBoundUsd":0.2,"reservedUsd":0.4,"unavailable":null},{"stage":"prd","firstPassBoundUsd":0.3,"reservedUsd":0.6,"unavailable":null}],"reservedUsd":17.3846,"remainingUsd":4.,"affordable":false,"nextStageAffordable":false,"method":"Offline captured paid first-stage quote and subsequent attack refusal."}}),
    })
}
#[test]
fn captured_paid_tournament_cannot_spend_before_explicit_free_repair() {
    let mut app = app();
    let request_id = EventId::new();
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id,
        preflight: paid_plan(),
        cursor: Cursor::new(1).unwrap(),
    });
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let Some(Request::ContestCancel {
        request_id: cancel_id,
        ..
    }) = app.pending.take()
    else {
        panic!("explicit f must cancel the paid admission before selecting a free chain")
    };
    app.acknowledge(RequestResult::Accepted {
        request_id: cancel_id,
        event_ids: vec![],
        cursor: None,
    });
    assert!(
        app.picker_requested && app.prd_free_scan_requested,
        "explicit f must offer a genuinely free replacement before the captured paid tournament spends"
    );
}

#[test]
fn guided_tournament_requires_preview_when_free_or_below_the_normal_confirmation_threshold() {
    for (paid, explicit, expected) in [
        (true, None, Some(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS)),
        (true, Some(512), Some(512)),
        (
            false,
            None,
            Some(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS),
        ),
    ] {
        let mut app = app();
        app.session.snapshot.context.roster =
            ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into();
        app.session.snapshot.models = ["a", "b", "c"]
            .into_iter()
            .enumerate()
            .map(|(index, nick)| Model {
                nick: Actor::Member(nick.parse().unwrap()),
                requested_slug: Text::new("fixture/model").unwrap(),
                resolved_slug: Text::new("fixture/model").unwrap(),
                roster_order: Some(index as u32),
                context_length: 1000000,
                pricing: if paid {
                    serde_json::json!({"prompt":"0.000001","completion":"0.000002"})
                } else {
                    serde_json::json!({"prompt":"0","completion":"0"})
                },
                resolved_at: std::time::SystemTime::now().into(),
            })
            .collect();
        let meta = parser::SubmissionMeta::default();
        let parsed = parse(
            "@all $tournament Plan a status page",
            &meta,
            &app.session.snapshot.context,
        )
        .unwrap();
        let mut request = Request::from_parsed(EventId::new(), parsed, &meta, false).unwrap();
        let Request::UserMessage { input, .. } = &mut request else {
            panic!("expected native request")
        };
        input.tournament_entry_tokens = explicit;
        app.queue(request);
        let Some(Request::UserMessage { input, .. }) = app.pending else {
            panic!("tournament must reach normal admission")
        };
        assert_eq!(
            input.tournament_entry_tokens, expected,
            "guided paid work must receive a preflight, preserving an explicitly smaller entry ceiling"
        );
    }
}

#[test]
fn completed_external_confirmation_retires_only_its_stale_chain_review() {
    let mut app = app();
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: paid_plan(),
        cursor: Cursor::new(1).unwrap(),
    });
    assert!(app.guided_chain_review.is_some());
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(
        app.guided_chain_review.is_some(),
        "a matching live admission still owns keys until it is decided"
    );
    assert!(app.pending.is_none());
    // Confirmation can come from another valid client surface; the next room
    // snapshot is authoritative even when this UI did not queue that request.
    app.acknowledge(RequestResult::Accepted {
        request_id: EventId::new(),
        event_ids: vec![],
        cursor: None,
    });
    app.session.snapshot.preflights.clear();
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(
        app.guided_chain_review.is_none(),
        "a completed rematch must not swallow the next saved-menu action"
    );

    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: paid_plan(),
        cursor: Cursor::new(2).unwrap(),
    });
    let newer = paid_plan();
    let PendingPreflight::Contest(plan) = &newer else {
        unreachable!()
    };
    let (new_contest, new_plan) = (plan.contest_id, plan.plan_id);
    app.session.snapshot.preflights = vec![newer];
    assert!(
        app.pending.is_none(),
        "a newer frozen plan never approves itself"
    );
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(
        matches!(app.pending,Some(Request::ContestConfirm{contest_id,plan_id,..}) if contest_id==new_contest&&plan_id==new_plan),
        "the newer guided preflight keeps its exact plan IDs and requires explicit stage-by-stage approval"
    );
}

#[test]
fn first_paid_tournament_confirmation_shows_current_numeric_likely_and_max_after_roster_repair() {
    for repaired in [false, true] {
        let mut app = app();
        let mut preflight = paid_plan();
        let (likely, maximum) = if repaired { (5., 12.5) } else { (0.5, 1.25) };
        let PendingPreflight::Contest(plan) = &mut preflight else {
            unreachable!()
        };
        plan.estimate.estimated_usd = likely;
        plan.estimate.reserved_usd = maximum;
        plan.estimate.remaining_usd = 20.;
        plan.settings["guidedChain"]["affordable"] = true.into();
        plan.settings["guidedChain"]["nextStageAffordable"] = true.into();
        plan.settings["guidedChain"]["remainingUsd"] = 20.into();
        plan.settings["guidedChain"]["reservedUsd"] = maximum.into();
        app.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight,
            cursor: Cursor::new(1).unwrap(),
        });
        assert!(
            app.pending.is_none(),
            "receiving a current quote is not approval"
        );
        for (width, height) in [(80, 24), (120, 36)] {
            let mut term =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
            term.draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
                .unwrap();
            let screen = term
                .backend()
                .buffer()
                .content
                .chunks(width as usize)
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n");
            let flat = screen.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                flat.contains(&format!(
                    "Tournament: Likely ${likely:.2}; at most ${maximum:.2}"
                )),
                "the first stage needs its current quote, independently of projected future-stage bounds; repaired={repaired}: {screen}"
            );
        }
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            matches!(app.pending, Some(Request::ContestConfirm { .. })),
            "the numeric quote still needs explicit Enter"
        );
    }
}

#[test]
fn cheap_mid_and_premium_keep_the_chosen_paid_roster_stage_by_stage_above_or_below_full_path_bound()
{
    use squad_tui::wizard::PaidPriceClass;
    for class in [
        PaidPriceClass::Cheap,
        PaidPriceClass::Mid,
        PaidPriceClass::Premium,
    ] {
        for covers_full_path in [false, true] {
            let mut app = app();
            app.guided_chain_price_class = Some(class);
            app.session.snapshot.context.roster =
                ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into();
            let rate = match class {
                PaidPriceClass::Cheap => 0.000001,
                PaidPriceClass::Mid => 0.00001,
                PaidPriceClass::Premium => 0.0001,
            };
            app.session.snapshot.models=["a","b","c","judge"].into_iter().enumerate().map(|(index,nick)| {
                let slug=Text::new(format!("fixture/{class:?}-{nick}")).unwrap();
                Model {nick:if nick=="judge" {Actor::Judge} else {Actor::Member(nick.parse().unwrap())},requested_slug:slug.clone(),resolved_slug:slug,roster_order:(nick!="judge").then_some(index as u32),context_length:1000000,pricing:serde_json::json!({"prompt":rate.to_string(),"completion":(rate*2.).to_string()}),resolved_at:"2026-12-03T00:00:00Z".parse().unwrap()}
            }).collect();
            let original_models = app.session.snapshot.models.clone();
            let original_roster = app.session.snapshot.context.roster.clone();
            let mut preflight = paid_plan();
            let PendingPreflight::Contest(plan) = &mut preflight else {
                unreachable!()
            };
            let (contest_id, plan_id) = (plan.contest_id, plan.plan_id);
            let remaining = if covers_full_path { 20. } else { 4. };
            plan.estimate.remaining_usd = remaining;
            plan.settings["guidedChain"]["remainingUsd"] = remaining.into();
            plan.settings["guidedChain"]["affordable"] = covers_full_path.into();
            let frozen_estimate = plan.estimate.clone();
            let frozen_projection = plan.settings["guidedChain"].clone();
            app.acknowledge(RequestResult::PendingConfirmation {
                request_id: EventId::new(),
                preflight,
                cursor: Cursor::new(1).unwrap(),
            });
            assert!(
                app.pending.is_none(),
                "a paid choice must wait for explicit Enter: {class:?}, full={covers_full_path}"
            );
            for (width, height) in [(80, 24), (120, 36)] {
                let mut terminal =
                    ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height))
                        .unwrap();
                terminal
                    .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
                    .unwrap();
                let screen = terminal
                    .backend()
                    .buffer()
                    .content
                    .chunks(width as usize)
                    .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                    .collect::<Vec<_>>()
                    .join("\n");
                assert!(
                    screen.lines().any(|line| line.contains("> 3/t")),
                    "stage-by-stage must be preselected for every deliberate paid choice: {class:?}, full={covers_full_path}: {screen}"
                );
                for choice in [
                    "1/f Free models · $0; keep the brief",
                    "2/c Review paid models (explicit price choice); keep the brief",
                    "4/q Cancel · keep the brief",
                    "Enter Use selected",
                ] {
                    assert!(
                        screen.contains(choice),
                        "all review controls stay visible: {screen}"
                    );
                }
                assert!(
                    !screen.contains("Preflight"),
                    "native review cannot cover guided choices: {screen}"
                );
                if !covers_full_path {
                    // Paragraph wrapping changes row boundaries, not the words.
                    // Remove only frame chrome before comparing the full reason.
                    let paragraph = screen
                        .lines()
                        .map(|line| {
                            line.trim_matches(|c: char| c.is_whitespace() || matches!(c, '┃' | '│'))
                        })
                        .collect::<Vec<_>>()
                        .join(" ");
                    let paragraph = paragraph.split_whitespace().collect::<Vec<_>>().join(" ");
                    assert!(
                        paragraph.contains("The whole chain's worst case, $17.38, is above your $4.00 limit; running one stage at a time."),
                        "state the actual frozen bound versus available cap and the selected forward path: {screen}"
                    );
                }
            }
            assert_eq!(
                app.session.snapshot.models, original_models,
                "review cannot replace the chosen paid models before approval"
            );
            assert_eq!(app.session.snapshot.context.roster, original_roster);
            assert_eq!(app.guided_chain_price_class, Some(class));
            assert!(!app.picker_requested && !app.prd_free_scan_requested);
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
                Duration::ZERO,
            );
            assert!(
                matches!(app.pending,Some(Request::ContestConfirm {contest_id:actual_contest,plan_id:actual_plan,..}) if actual_contest==contest_id && actual_plan==plan_id),
                "Enter approves only the displayed current stage: {class:?}, full={covers_full_path}"
            );
            assert_eq!(
                app.session.snapshot.models, original_models,
                "never silently replace a selected paid roster"
            );
            assert_eq!(app.session.snapshot.context.roster, original_roster);
            assert_eq!(app.guided_chain_price_class, Some(class));
            assert!(
                !app.picker_requested && !app.prd_free_scan_requested,
                "the paid forward choice cannot open a free scan"
            );
            let PendingPreflight::Contest(live) = &app.session.snapshot.preflights[0] else {
                unreachable!()
            };
            assert_eq!(
                live.estimate, frozen_estimate,
                "selection policy does not change bound arithmetic"
            );
            assert_eq!(live.settings["guidedChain"], frozen_projection);
        }
    }
}

#[test]
fn review_tie_start_consent_discloses_chain_ceiling_before_free_or_paid_work() {
    use squad_tui::guided::{Door, Screen};
    for paid in [false, true] {
        let mut app = app();
        app.session.snapshot.context.roster =
            ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into();
        app.session.snapshot.models = ["a", "b", "c"].into_iter().map(|nick| serde_json::from_value(serde_json::json!({"nick":nick,"requestedSlug":"fixture/model","resolvedSlug":"fixture/model","contextLength":1000000,"pricing":{"prompt":if paid {"0.000001"}else{"0"},"completion":if paid {"0.000002"}else{"0"}},"resolvedAt":"2026-12-03T00:00:00Z"})).unwrap()).collect();
        app.guided.screen = Some(Screen::Participants(
            Door::Build,
            "$tournament".into(),
            "Build a task tracker".into(),
        ));
        for (width, height) in [(80, 24), (120, 36)] {
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            squad_tui::guided::render(&app, area, &mut buffer);
            let screen = buffer
                .content
                .chunks(width as usize)
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n");
            let flat = screen
                .replace('│', " ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            assert!(
                flat.contains("100 provider requests") && flat.contains("60 minutes"),
                "paid={paid}: {screen}"
            );
            assert!(flat.contains("explicit approval"), "{screen}");
            assert!(app.pending.is_none(), "display is never start consent");
        }
    }
}

#[test]
fn review_tie_paid_confirmation_keeps_chain_ceiling_visible_before_approval() {
    let mut app = app();
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: paid_plan(),
        cursor: Cursor::new(1).unwrap(),
    });
    for (width, height) in [(80, 24), (120, 36)] {
        let mut term =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
        term.draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
            .unwrap();
        let screen = term
            .backend()
            .buffer()
            .content
            .chunks(width as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        let flat = screen
            .replace('│', " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            flat.contains("100 provider requests") && flat.contains("60 minutes"),
            "{screen}"
        );
        assert!(app.pending.is_none());
    }
}

#[test]
fn review_tie_free_native_preflight_discloses_ceiling_and_preserves_chosen_price_class() {
    let mut app = app();
    app.session.snapshot.context.roster = ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into();
    app.session.snapshot.models = ["a", "b", "c"].into_iter().map(|nick| serde_json::from_value(serde_json::json!({"nick":nick,"requestedSlug":"fixture/free","resolvedSlug":"fixture/free","contextLength":1000000,"pricing":{"prompt":"0","completion":"0"},"resolvedAt":"2026-12-03T00:00:00Z"})).unwrap()).collect();
    let mut preflight = paid_plan();
    let PendingPreflight::Contest(plan) = &mut preflight else {
        unreachable!()
    };
    plan.estimate.estimated_usd = 0.;
    plan.estimate.reserved_usd = 0.;
    plan.settings["guidedChain"]["reservedUsd"] = 0.into();
    plan.settings["guidedChain"]["affordable"] = true.into();
    let (contest, plan_id) = (plan.contest_id, plan.plan_id);
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight,
        cursor: Cursor::new(1).unwrap(),
    });
    assert!(
        app.guided_chain_review.is_some(),
        "free start must also disclose its enforced resource ceiling"
    );
    assert!(app.pending.is_none());
    let models = app.session.snapshot.models.clone();
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(
        matches!(app.pending,Some(Request::ContestConfirm{contest_id,plan_id:actual,..}) if contest_id==contest && actual==plan_id)
    );
    assert_eq!(app.session.snapshot.models, models);
    assert!(!app.picker_requested);
}
