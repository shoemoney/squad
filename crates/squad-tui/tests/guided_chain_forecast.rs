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
fn captured_paid_tournament_cannot_spend_before_unaffordable_chain_defaults_to_free_repair() {
    let mut app = app();
    let request_id = EventId::new();
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id,
        preflight: paid_plan(),
        cursor: Cursor::new(1).unwrap(),
    });
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let Some(Request::ContestCancel {
        request_id: cancel_id,
        ..
    }) = app.pending.take()
    else {
        panic!("default must cancel the paid admission before selecting a covered chain")
    };
    app.acknowledge(RequestResult::Accepted {
        request_id: cancel_id,
        event_ids: vec![],
        cursor: None,
    });
    assert!(
        app.picker_requested && app.prd_free_scan_requested,
        "first Enter must offer a genuinely free replacement before the captured paid tournament spends"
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
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(
        matches!(app.pending,Some(Request::ContestCancel{contest_id,plan_id,..}) if contest_id==new_contest&&plan_id==new_plan),
        "an unrelated newer live preflight retains its own explicit review and default action"
    );
}
