#[path = "support/human_price.rs"]
mod human_price;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps};
use std::time::Duration;
fn app() -> App {
    let mut app = App::new(
        TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(120, 36)).unwrap(),
    );
    app.guided.enabled = true;
    // These roster-preservation cases explicitly configure an allowance for this stage.
    app.confirmation_limit_usd = 3.0;
    app.viewport_size = ratatui::layout::Size::new(120, 36);
    app
}
fn draw_current(app: &mut App) {
    app.expire(Duration::ZERO);
    let size = app.viewport_size;
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.width, size.height))
            .unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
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
    draw_current(&mut app);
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
fn guided_paid_tournament_requires_preview_even_below_the_normal_confirmation_threshold() {
    for (paid, explicit, expected) in [
        (true, None, Some(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS)),
        (true, Some(512), Some(512)),
        (false, None, None),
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
    draw_current(&mut app);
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
    draw_current(&mut app);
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
    draw_current(&mut app);
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(
        matches!(app.pending,Some(Request::ContestConfirm{contest_id,plan_id,..}) if contest_id==new_contest&&plan_id==new_plan),
        "the newer guided preflight keeps its exact plan IDs and requires explicit stage-by-stage approval"
    );
}

#[test]
fn painted_guided_review_uses_the_ceiling_and_restores_the_submitted_brief() {
    for limit in [3., 4.] {
        let mut app = app();
        app.confirmation_limit_usd = limit;
        app.guided.screen = None;
        app.session.snapshot.context.roster =
            ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into();
        let brief = "@all $tournament Keep this exact brief.";
        app.handle(Event::Paste(brief.into()), Duration::ZERO);
        app.submit();
        let request = app.pending.take().expect("submitted brief");
        assert!(app.input.text().is_empty());

        let mut preflight = paid_plan();
        let PendingPreflight::Contest(plan) = &mut preflight else {
            unreachable!()
        };
        plan.confirmation_required = false;
        let (owner, quote) = (plan.contest_id, plan.plan_id);
        app.acknowledge(RequestResult::PendingConfirmation {
            request_id: squad_core::router::request_id(&request),
            preflight,
            cursor: Cursor::new(1).unwrap(),
        });
        assert!(app.guided_chain_review.is_some());
        draw_current(&mut app);
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        match app.pending.take() {
            Some(Request::ContestCancel {
                request_id,
                contest_id,
                plan_id,
            }) if limit == 3. => {
                assert_eq!((contest_id, plan_id), (owner, quote));
                assert!(app.input.text().is_empty());
                app.acknowledge(RequestResult::Accepted {
                    request_id,
                    event_ids: vec![],
                    cursor: None,
                });
                assert_eq!(app.input.text(), brief);
            }
            Some(Request::ContestConfirm {
                contest_id,
                plan_id,
                ..
            }) if limit == 4. => {
                assert_eq!((contest_id, plan_id), (owner, quote));
            }
            other => panic!("unexpected action at a ${limit} allowance: {other:?}"),
        }
    }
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
                human_price::contains(
                    &flat,
                    if repaired {
                        "Tournament: Likely $5.00; at most $12.50"
                    } else {
                        "Tournament: Likely $0.50; at most $1.25"
                    }
                ),
                "the first stage needs its current quote, independently of projected future-stage bounds; repaired={repaired}: {screen}"
            );
        }
        draw_current(&mut app);
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            matches!(app.pending, Some(Request::ContestConfirm { .. })),
            "explicit approval retains the displayed numeric quote"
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
            app.confirmation_limit_usd = 4.0;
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
                "a paid choice must wait for explicit approval: {class:?}, full={covers_full_path}"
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
                    screen
                        .lines()
                        .any(|line| line.contains("> 4/q Cancel · keep the brief (recommended)")),
                    "Cancel must be recommended for every required approval: {class:?}, full={covers_full_path}: {screen}"
                );
                for choice in [
                    "1/f Free models · $0.00; keep the brief",
                    "2/c Choose cheaper paid models; keep the brief",
                    "4/q Cancel · keep the brief",
                    "Enter Back",
                    "3/t/T",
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
                        paragraph.contains("Whole path worst case $17.39 exceeds available session funds $4.00; quote stages separately."),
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
            draw_current(&mut app);
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE)),
                Duration::ZERO,
            );
            assert!(
                matches!(app.pending,Some(Request::ContestConfirm {contest_id:actual_contest,plan_id:actual_plan,..}) if actual_contest==contest_id && actual_plan==plan_id),
                "Explicit approval starts only the displayed current stage: {class:?}, full={covers_full_path}"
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
