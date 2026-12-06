#[path = "support/saved_followups.rs"]
mod saved_followups;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    now_what::ResultPlan,
    session::LifecycleStatus,
};
use std::time::Duration;
fn app() -> App {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    a.fx.set_level(squad_tui::fx::FxLevel::Off);
    a.guided.screen = None;
    a.session.snapshot.context.roster = vec!["alice".parse().unwrap(), "bob".parse().unwrap()];
    a
}
fn result(kind: ContestKind) -> ResultPlan {
    ResultPlan {
        repeat: None,
        chain: None,
        id: ContestId::new(),
        kind,
        question: "Design a reliable job queue for overnight imports".into(),
        rematch_prompt: "Design a reliable job queue".into(),
        rematch_command: None,
        plan: Some("Use a bounded queue".into()),
        action: None,
        champion: Some("alice".into()),
        members: vec!["alice".into(), "bob".into()],
        saved: Some(squad_tui::save::SavedResult {
            path: "queue.md".into(),
            markdown: "A bounded queue".into(),
            acknowledgement: "Saved".into(),
        }),
        root: None,
        findings: Some("Queue drops work".into()),
        status: LifecycleStatus::Complete,
        error: None,
        can_save: true,
    }
}
fn fixture() -> (App, SavedFollowup) {
    let mut a = app();
    let mut r = result(ContestKind::BlowItUp);
    saved_followups::attach(&mut a, &mut r);
    let refs = r.chain.as_ref().unwrap().references.as_ref().unwrap();
    let report = a.session.snapshot.events.last_mut().unwrap();
    if let EnvelopePayload::ContestReport(r) = &mut report.content {
        r.data = serde_json::json!({"findings":[{"finding":{"title":"Queue drops work", "severity":"high", "sourceVectorIds":["internal-vector-id"]}}]});
    }
    let s = SavedFollowup {
        prd_staged: false,
        prd_free_roster: false,
        mode: FollowupMode::Patch,
        question: refs.question,
        plan: refs.plan,
        final_entries: vec![],
        findings: refs.findings.clone(),
        participants: vec!["alice".parse().unwrap()],
        leader: Some("alice".parse().unwrap()),
        summary: false,
    };
    a.session.snapshot.events.push(saved_followups::committed(EnvelopePayload::ContestArtifact(ContestArtifact {
        contest_id:r.id,step_id:StepId::new(),artifact_kind:Text::new("blow_it_up.pool").unwrap(),work_id:None,source_refs:vec![],data:serde_json::json!({}),kind:Some(ContestKind::BlowItUp),round:Some(0),actor:Some(Actor::System),audience:Some(ArtifactAudience::Human),body:Some(serde_json::json!({"vectors":[],"provenance":[{"vectorId":"internal-vector-id","attacker":"alice","localId":"a1","addition":false}]}))
    })));
    for (i, e) in a.session.snapshot.events.iter_mut().enumerate() {
        e.commit.seq = Cursor::new(i as i64 + 1).unwrap();
    }
    (a, s)
}
fn input(s: &SavedFollowup) -> UserMessageInput {
    UserMessageInput {
        message_id: MessageId::new(),
        text: Text::new(format!(
            "{SAVED_FOLLOWUP_PREFIX}{}",
            serde_json::to_string(s).unwrap()
        ))
        .unwrap(),
        quote: None,
        reply_to: None,
        tournament_entry_tokens: None,
    }
}
fn admit(a: &mut App, s: &SavedFollowup) {
    let material = resolve_saved_followup(s, |id| {
        a.session
            .snapshot
            .events
            .iter()
            .find(|e| e.base.id == id)
            .map(|e| e.content.clone())
    })
    .unwrap()
    .material(s.mode, false);
    let mut e = saved_followups::committed(EnvelopePayload::UserMessage(UserMessage {
        input: input(s),
        body: material,
        resolved_quotes: vec![],
        debate_id: None,
        case_id: None,
        contest_id: None,
    }));
    e.base.sender = Actor::Me;
    e.commit.seq = Cursor::new(10).unwrap();
    a.session.reduce(
        FeedItem::Committed(e),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::default(),
    );
}
fn capture(a: &mut App, width: u16, name: &str) -> String {
    let mut t = Terminal::new(TestBackend::new(width, 24)).unwrap();
    t.draw(|f| squad_tui::ui::render(a, f, Duration::ZERO))
        .unwrap();
    let b = t.backend().buffer();
    let text = (0..24)
        .map(|y| (0..width).map(|x| b[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    save_buffer(b, width, 24, name);

    text
}
fn save_buffer(b: &ratatui::buffer::Buffer, width: u16, height: u16, name: &str) {
    if let Ok(dir) = std::env::var("SQUAD_POLISH_CAPTURES") {
        std::fs::create_dir_all(&dir).unwrap();
        let cells=(0..height).flat_map(|y|(0..width).map(move|x| {let c=&b[(x,y)];serde_json::json!({"symbol":c.symbol(),"fg":format!("{:?}",c.fg),"bg":format!("{:?}",c.bg)})})).collect::<Vec<_>>();
        std::fs::write(
            format!("{dir}/{name}-{width}.json"),
            serde_json::to_string(
                &serde_json::json!({"width":width,"height":height,"cells":cells}),
            )
            .unwrap(),
        )
        .unwrap();
        let text = (0..height)
            .map(|y| (0..width).map(|x| b[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(format!("{dir}/{name}-{width}.txt"), text).unwrap();
    }
}
#[test]
fn human_titles_and_saved_followups_keep_raw_material_private() {
    assert_eq!(room_title(Some("My room"), Some("ignored")), "My room");
    assert_eq!(room_title(None, None), "New room");
    assert_eq!(
        room_title(
            None,
            Some("@all $tournament Design a reliable job queue for overnight imports")
        ),
        "Design a reliable job queue for"
    );
    for fence in ["```", "```markdown", "~~~text"] {
        let material = format!(
            "@all $blow_it_up\n{fence}\nA reliable queue for overnight imports\n{}",
            if fence.starts_with('`') { "```" } else { "~~~" }
        );
        assert_eq!(
            room_title(None, Some(&material)),
            "A reliable queue for overnight imports"
        );
        assert!(
            material.contains(fence),
            "title projection must preserve submitted material"
        );
    }
    for inline in ["```retry queue```", "~~~retry queue~~~"] {
        assert_eq!(room_title(None, Some(inline)), "retry queue");
    }
    assert_eq!(room_title(Some("``` My room"), None), "``` My room");
    for mode in [
        FollowupMode::BlowItUp,
        FollowupMode::NegativeNancy,
        FollowupMode::Grill,
        FollowupMode::Forge,
        FollowupMode::Prd,
        FollowupMode::Patch,
        FollowupMode::Ask,
        FollowupMode::TournamentRematch,
        FollowupMode::DebateRematch,
        FollowupMode::RepeatOriginal,
    ] {
        let (a, mut s) = fixture();
        s.mode = mode;
        let d = followup_display(&input(&s), &a.session.snapshot.events).unwrap();
        assert!(!d.readable().contains("sourceVectorIds"));
        assert!(!d.readable().contains(&s.question.to_string()));
        assert!(
            d.readable()
                .contains("Queue drops work · high · raised by alice")
        );
    }
    for width in [80, 98] {
        let (mut a, s) = fixture();
        a.session_id = Some(EventId::new().to_string());
        admit(&mut a, &s);
        let trigger = a.session.snapshot.events.last().unwrap().base.id;
        let mut event = saved_followups::committed(EnvelopePayload::WorkState(WorkStateEvent {
            work_id: WorkId::new(),
            trigger_event_id: trigger,
            target: Target::Member("alice".parse().unwrap()),
            context_id: ContextId("main".into()),
            attempt: 1,
            status: WorkStatus::Running,
            error: None,
            debate_id: None,
            case_id: None,
            contest_id: None,
        }));
        event.commit.seq = Cursor::new(11).unwrap();
        a.session.reduce(
            FeedItem::Committed(event),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
        let text = capture(&mut a, width, "header-patch");
        assert!(text.contains("alice is patching: this attempt"), "{text}");
        assert!(!text.contains("Saved evidence") && !text.contains("sourceVectorIds"));
        assert!(text.contains("Design a reliable job queue for"));
        assert!(text.contains("Patch the holes: fixing 1 surviving"));
        assert!(text.contains("1 finding · F7 to view"));
        assert!(!text.contains("Enter or F7 to view"));
        let snapshot = a.session.snapshot.clone();
        a.session.restore(snapshot);
        assert_eq!(a.session.followup_cards.len(), 1);
        let exported = squad_core::export::render(
            &squad_core::export::ExportSnapshot {
                events: a.session.snapshot.events.clone(),
                ..Default::default()
            },
            ExportScope::Room,
            None,
        )
        .unwrap();
        assert!(exported.contains("Queue drops work · high · raised by alice"));
        let mut missing = a.session.snapshot.events.clone();
        missing.retain(|event| Some(event.base.id) != s.plan);
        let missing = squad_core::export::render(
            &squad_core::export::ExportSnapshot {
                events: missing,
                ..Default::default()
            },
            ExportScope::Room,
            None,
        )
        .unwrap();
        assert!(
            missing.contains("The final plan is unavailable")
                && missing.contains("Queue drops work")
                && !missing.contains("choose another result or leave"),
            "{missing}"
        );

        assert!(!exported.contains("Saved evidence 1:"));
        struct Source(squad_core::export::ExportSnapshot);
        impl squad_core::export::ExportSource for Source {
            fn snapshot(
                &self,
            ) -> Result<squad_core::export::ExportSnapshot, squad_core::export::ExportError>
            {
                Ok(self.0.clone())
            }
        }
        let full = squad_core::export::export(
            &Source(squad_core::export::ExportSnapshot {
                events: a.session.snapshot.events.clone(),
                ..Default::default()
            }),
            ExportScope::Room,
            None,
        )
        .unwrap();
        assert!(full.contains("Saved follow-up source reference"));
        assert!(full.contains("Accepted source material at admission."));
        assert!(full.contains("Queue drops work"));
        assert!(!full.contains("sourceVectorIds"));
        let saved = squad_core::export::saved_document(
            &Source(squad_core::export::ExportSnapshot {
                events: a.session.snapshot.events.clone(),
                ..Default::default()
            }),
            ExportScope::Room,
            None,
        )
        .unwrap();
        assert!(!saved.contains("Saved follow-up source reference"));
        assert!(!saved.contains("Saved evidence 1:"));

        assert!(
            !a.session
                .sent_inputs
                .iter()
                .any(|s| s.starts_with(SAVED_FOLLOWUP_PREFIX))
        );
        assert!(!text.contains(a.session_id.as_ref().unwrap()));
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            a.transient.is_none(),
            "Enter must keep waiting while the patch runs"
        );
        assert!(a.pending.is_none());
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(a.transient.as_ref().unwrap().contains("raised by alice"));
        capture(&mut a, width, "patch-details");
    }
}
#[test]
fn guided_action_rows_keep_only_keys_labels_prices_and_wrapped_selected_details() {
    for width in [80, 98, 120, 140] {
        let mut a = app();
        let mut r = result(ContestKind::Tournament);
        r.findings = None;
        saved_followups::attach(&mut a, &mut r);
        a.now_what.result = Some(r);
        a.rebuild_now_what();
        let menu = a.now_what.menu.as_mut().unwrap();
        if width == 98 {
            let theme = squad_tui::theme::Theme::with_mode(
                squad_tui::fx::ColorTier::TrueColor,
                squad_tui::fx::ThemeMode::Dark,
            );
            let mut b = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, width, 24));
            menu.render(b.area, &mut b, &theme, false);
            save_buffer(&b, width, 24, "guided-menu-rows");
        }
        menu.key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert!(menu.full_list);
        menu.title.push("Provider failure detail ".repeat(20));
        menu.unavailable.clear();
        for (i, o) in menu.options.iter_mut().enumerate() {
            o.description = format!(
                "EXPLANATION {i}: {}",
                "Complete readable detail. ".repeat(8)
            );
        }
        menu.unavailable.insert(
            2,
            "No surviving findings yet. Run an attack, write the PRD, or leave the room.".into(),
        );
        let theme = squad_tui::theme::Theme::with_mode(
            squad_tui::fx::ColorTier::TrueColor,
            squad_tui::fx::ThemeMode::Dark,
        );
        for selected in 0..menu.options.len() {
            menu.selected = selected;
            let mut b = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, width, 24));
            menu.render(b.area, &mut b, &theme, false);
            let rows = (0..24)
                .map(|y| (0..width).map(|x| b[(x, y)].symbol()).collect::<String>())
                .collect::<Vec<_>>();
            assert!(rows.iter().all(|row| !row.trim_end().ends_with('…')));
            for (index, option) in menu.options.iter().enumerate() {
                let row = rows
                    .iter()
                    .find(|row| row.contains(&format!("[{}]", option.key)))
                    .unwrap_or_else(|| {
                        panic!(
                            "missing {} at width {width}, selected {selected}: {}",
                            option.key,
                            rows.join("\n")
                        )
                    });
                assert!(row.contains(&option.label));
                assert!(!row.contains("EXPLANATION"));
                assert!(!row.contains("No surviving findings"));
                if menu.unavailable.contains_key(&index) {
                    assert!(row.contains("unavailable"));
                    if let Some(price) = &option.price {
                        assert!(!row.contains(price));
                    }
                } else if let Some(price) = &option.price {
                    assert!(row.contains(price));
                }
            }
            let text = rows.join("\n");
            if selected == 2 {
                assert!(text.contains("Unavailable: No surviving findings"));
            } else {
                assert!(text.contains(&format!("EXPLANATION {selected}")));
            }
        }
    }
}

#[test]
fn followup_preserves_the_frozen_plan_and_excludes_later_attribution() {
    let (mut app, source) = fixture();
    let plan = "Frozen original\n\n[F1] fixed:  exact spacing  \n\nLast line";
    for event in &mut app.session.snapshot.events {
        if Some(event.base.id) == source.plan
            && let EnvelopePayload::ContestReport(report) = &mut event.content
        {
            report.data["body"] = plan.into();
        }
    }
    admit(&mut app, &source);
    let trigger = app.session.snapshot.events.last().unwrap().base.id;
    for step in ["Patch", "Follow-up answer"] {
        let meta =
            squad_core::export::result::reply_metadata(&app.session.snapshot.events, trigger, step);
        let saved = if step == "Patch" {
            squad_tui::plan_chain::patch_document_with_metadata("Revised plan", None, &meta)
        } else {
            squad_core::export::result::render_reply("Accepted answer", &meta)
        };
        assert!(
            saved.contains(&squad_core::export::result::literal_answer(plan)),
            "{saved}"
        );
    }

    let mut later = app.session.snapshot.events.iter().find(|event| {
        matches!(&event.content, EnvelopePayload::ContestArtifact(artifact) if artifact.artifact_kind.as_str() == "blow_it_up.pool")
    }).unwrap().clone();
    later.base.id = EventId::new();
    later.commit.seq = Cursor::new(1000).unwrap();
    if let EnvelopePayload::ContestArtifact(artifact) = &mut later.content {
        artifact.body.as_mut().unwrap()["provenance"][0]["attacker"] = "latermember".into();
    }
    app.session.snapshot.events.push(later);
    let exported = squad_core::export::render(
        &squad_core::export::ExportSnapshot {
            events: app.session.snapshot.events.clone(),
            ..Default::default()
        },
        ExportScope::Room,
        None,
    )
    .unwrap();
    assert!(
        exported.contains(&squad_core::export::result::literal_answer(plan)),
        "{exported}"
    );
    assert!(
        exported.contains("Queue drops work · high · raised by alice"),
        "{exported}"
    );
    assert!(
        !exported.contains("raised by alice, latermember"),
        "{exported}"
    );
}
