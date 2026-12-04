use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    now_what::{Action, ResultPlan},
    save::SavedResult,
    session::LifecycleStatus,
};

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
}
fn fixture() -> (App, EventId) {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    let question = EventId::new();
    app.now_what.result = Some(ResultPlan {
        chain: None,
        repeat: Some(SavedFollowup {
            mode: FollowupMode::RepeatOriginal,
            question,
            plan: None,
            final_entries: vec![],
            findings: vec![],
            participants: vec!["alpha".parse().unwrap()],
            leader: None,
            summary: false,
            prd_staged: false,
            prd_free_roster: false,
        }),
        id: ContestId::new(),
        kind: ContestKind::Tournament,
        question: "Build a tracker".into(),
        rematch_prompt: "Build a tracker".into(),
        rematch_command: None,
        plan: Some("Saved requirements".into()),
        action: None,
        champion: Some("alpha".into()),
        members: vec!["alpha".into()],
        saved: Some(SavedResult {
            path: "/tmp/chain-plan.md".into(),
            markdown: "Saved requirements".into(),
            acknowledgement: "saved".into(),
        }),
        root: None,
        findings: None,
        status: LifecycleStatus::Cancelled,
        error: None,
        can_save: true,
    });
    notice(&mut app, question, "CHAIN_LIMIT_REACHED", 1);
    app.rebuild_now_what();
    (app, question)
}
fn notice(app: &mut App, question: EventId, kind: &str, seq: i64) {
    let id = EventId::new();
    let now = DateTime::from(std::time::SystemTime::now());
    app.session.snapshot.events.push(CommittedEnvelope {
        base:EnvelopeBase { version:1,id,room_id:MainRoom::Main,correlation_id:id,causation_id:None,sender:Actor::System,recipients:vec![Recipient::Me],created_at:now },
        commit:CommitFields {seq:Cursor::new(seq).unwrap(),accepted_at:now,commit_index:0,commit_size:1},
        content:EnvelopePayload::SystemNotice(SystemNotice {code:Text::new(format!("{kind}:{question}")).unwrap(),text:Text::new("Plan chain: 100 / 100 provider requests authorized; 60 / 60 minutes elapsed. Saved work is kept.").unwrap(),work_id:None,contest_id:app.now_what.result.as_ref().map(|r|r.id),case_id:None,debate_id:None}),
    });
}
#[test]
fn chain_limit_menu_defaults_to_keep_saved_work_and_never_dispatches() {
    for code in [KeyCode::Enter, KeyCode::Esc, KeyCode::Char('q')] {
        let (mut app, _) = fixture();
        let menu = app.now_what.menu.as_ref().unwrap();
        assert_eq!(menu.options.len(), 3);
        assert_eq!(menu.options[menu.selected].action, Action::Leave);
        assert!(menu.options[menu.selected].label.contains("recommended"));
        assert!(menu.title.join(" ").contains("100 / 100"));
        app.now_what_event(&key(code));
        assert!(app.pending.is_none());
        assert!(!app.picker_requested);
        app.rebuild_now_what();
        assert!(
            app.now_what.menu.as_ref().unwrap().title[0].contains("limit reached"),
            "explicitly reopening stopped work must still offer renewal"
        );
        assert!(app.pending.is_none());
    }
}

#[test]
fn explicit_renewal_preserves_price_class_and_ack_does_not_retry_work() {
    for price in ["0", "0.001"] {
        let (mut app, question) = fixture();
        let now = DateTime::from(std::time::SystemTime::now());
        app.session.snapshot.models = vec![Model {
            nick: Actor::Judge,
            requested_slug: "fixture/judge".parse().unwrap(),
            resolved_slug: "fixture/judge".parse().unwrap(),
            roster_order: None,
            context_length: 100000,
            pricing: serde_json::json!({"prompt":price,"completion":price}),
            resolved_at: now,
        }];
        let models = app.session.snapshot.models.clone();
        app.now_what_event(&key(KeyCode::Char('r')));
        let Some(Request::ExtendChainBudget {
            request_id,
            question: actual,
        }) = app.pending.take()
        else {
            panic!("explicit approval must request only a new resource block")
        };
        assert_eq!(actual, question);
        app.now_what_event(&key(KeyCode::Char('r')));
        assert!(
            app.pending.is_none(),
            "a duplicate key cannot send another approval"
        );
        app.acknowledge(RequestResult::Accepted {
            request_id,
            event_ids: vec![],
            cursor: None,
        });
        assert!(
            app.pending.is_none(),
            "approval ACK must never start provider work"
        );
        assert_eq!(app.session.snapshot.models, models);
        app.rebuild_now_what(); // ACK can arrive before the renewed feed event.
        let menu = app.now_what.menu.as_ref().unwrap();
        assert!(menu.title.join(" ").contains("approved; no work restarted"));
        assert_eq!(menu.options[menu.selected].action, Action::Leave);
        assert!(menu.options[1].label.contains("Review retry"));
        notice(&mut app, question, "CHAIN_BUDGET_RENEWED", 2);
        app.rebuild_now_what();
        assert!(app.now_what.menu.as_ref().unwrap().title[0].contains("approved"));
        notice(&mut app, question, "CHAIN_LIMIT_REACHED", 3);
        app.rebuild_now_what();
        assert!(
            app.now_what.menu.as_ref().unwrap().title[0].contains("limit reached"),
            "a later stop must not be hidden by an old ACK"
        );
        assert_eq!(app.session.snapshot.models, models);
    }
}

#[test]
fn unrelated_ack_is_ignored_and_rejected_extension_keeps_a_safe_menu() {
    let (mut app, _) = fixture();
    app.now_what_event(&key(KeyCode::Char('r')));
    let Some(Request::ExtendChainBudget { request_id, .. }) = app.pending.take() else {
        panic!("extension")
    };
    app.acknowledge(RequestResult::Accepted {
        request_id: EventId::new(),
        event_ids: vec![],
        cursor: None,
    });
    assert!(
        app.now_what
            .menu
            .as_ref()
            .unwrap()
            .unavailable
            .contains_key(&1)
    );
    let error:ErrorPayload=serde_json::from_value(serde_json::json!({"code":"INVALID_COMMAND","text":"The block has not stopped","retryable":false})).unwrap();
    app.acknowledge(RequestResult::Rejected { request_id, error });
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(
        menu.title
            .join(" ")
            .contains("Allowance was not renewed: The block has not stopped")
    );
    assert_eq!(menu.options[menu.selected].action, Action::Leave);
    assert!(!menu.unavailable.contains_key(&1));
    assert!(app.pending.is_none());
}

#[test]
fn feed_before_ack_and_leaving_pending_approval_never_resurrect_the_menu() {
    let (mut app, question) = fixture();
    app.now_what_event(&key(KeyCode::Char('r')));
    let Some(Request::ExtendChainBudget { request_id, .. }) = app.pending.take() else {
        panic!("extension")
    };
    notice(&mut app, question, "CHAIN_BUDGET_RENEWED", 2);
    app.rebuild_now_what();
    assert!(
        app.now_what
            .menu
            .as_ref()
            .unwrap()
            .unavailable
            .contains_key(&1)
    );
    app.now_what_event(&key(KeyCode::Esc));
    assert!(app.now_what.menu.is_none());
    app.acknowledge(RequestResult::Accepted {
        request_id,
        event_ids: vec![],
        cursor: None,
    });
    assert!(app.now_what.menu.is_none());
    assert!(app.pending.is_none());
}

#[test]
fn inspect_saved_work_and_unrelated_chain_notices_do_not_approve_or_change_models() {
    let (mut app, question) = fixture();
    app.now_what_event(&key(KeyCode::Char('v')));
    assert!(app.now_what.reading);
    assert!(app.pending.is_none());
    app.now_what_event(&key(KeyCode::Esc));
    assert!(!app.now_what.reading);
    notice(&mut app, question, "CHAIN_BUDGET_RENEWED", 2);
    notice(&mut app, EventId::new(), "CHAIN_LIMIT_REACHED", 3);
    app.rebuild_now_what();
    assert!(!app.now_what.menu.as_ref().unwrap().title[0].contains("limit reached"));
    assert!(app.pending.is_none());
}

#[test]
fn chain_limit_choices_remain_readable_at_supported_terminal_sizes() {
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_tui::{fx::ColorTier, theme::Theme};
    let (app, _) = fixture();
    let menu = app.now_what.menu.as_ref().unwrap();
    for (width, height) in [(80, 24), (120, 36)] {
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        menu.render(area, &mut buffer, &Theme::new(ColorTier::NoColor), false);
        let text = buffer
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
        for needle in [
            "Keep saved work",
            "recommended",
            "100 more requests",
            "60 minutes",
            "Inspect saved work",
            "q/Esc",
        ] {
            assert!(
                normalized.contains(needle),
                "{width}x{height}: missing {needle}: {normalized}"
            );
        }
    }
}

#[test]
fn resource_menu_retires_old_quote_authority_and_enter_still_keeps_work() {
    let (mut app, _) = fixture();
    app.now_what.confirmation = Some(Action::Rematch);
    app.now_what.quote_pending = true;
    app.now_what.quoted_cost = Some(DebateEstimate {
        estimated_usd: 10.,
        reserved_usd: 20.,
        remaining_usd: 30.,
        model_calls: 5,
    });
    app.confirmation_limit_usd = 0.1;
    app.rebuild_now_what();
    assert!(app.now_what.confirmation.is_none());
    assert!(!app.now_what.quote_pending);
    assert!(app.now_what.quoted_cost.is_none());
    app.now_what_event(&key(KeyCode::Enter));
    assert!(app.now_what.menu.is_none());
    assert!(app.pending.is_none());
}

#[test]
fn approved_allowance_opens_separate_retry_choices_without_dispatch() {
    let (mut app, _) = fixture();
    app.now_what_event(&key(KeyCode::Char('r')));
    let Some(Request::ExtendChainBudget { request_id, .. }) = app.pending.take() else {
        panic!("extension")
    };
    app.acknowledge(RequestResult::Accepted {
        request_id,
        event_ids: vec![],
        cursor: None,
    });
    app.now_what_event(&key(KeyCode::Char('r')));
    assert!(
        app.pending.is_none(),
        "reviewing retry choices must not dispatch or silently choose a different price class"
    );
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(menu.title[0].contains("Choose the actual retry below"));
    assert_eq!(menu.options[menu.selected].action, Action::Leave);
}

#[test]
fn reopening_a_pending_resource_menu_receives_its_ack_without_sticking() {
    let (mut app, _) = fixture();
    app.now_what_event(&key(KeyCode::Char('r')));
    let Some(Request::ExtendChainBudget { request_id, .. }) = app.pending.take() else {
        panic!("extension")
    };
    app.now_what_event(&key(KeyCode::Esc));
    assert!(app.now_what.menu.is_none());
    app.guided.screen = None;
    app.rebuild_now_what();
    assert!(
        app.now_what
            .menu
            .as_ref()
            .unwrap()
            .unavailable
            .contains_key(&1)
    );
    app.acknowledge(RequestResult::Accepted {
        request_id,
        event_ids: vec![],
        cursor: None,
    });
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(
        menu.title[0].contains("approved; no work restarted"),
        "{:?}",
        menu.title
    );
    assert!(!menu.unavailable.contains_key(&1));
    assert!(app.pending.is_none());
}
