use ratatui::{buffer::Buffer, layout::Rect};
use squad_protocol::*;
use squad_tui::{
    fx::{ColorTier, Palette},
    widgets::case::*,
};
fn opened() -> CaseOpened {
    CaseOpened {
        case_id: "01900000-0000-7000-8000-000000000001".parse().unwrap(),
        judge_invocation_id: "01900000-0000-7000-8000-000000000002".parse().unwrap(),
        work_id: None,
        judge_model: Text::new("judge/actual").unwrap(),
        material: CaseMaterial::Standalone {
            messages: vec![ResolvedQuote {
                event_id: "01900000-0000-7000-8000-000000000003".parse().unwrap(),
                author: Actor::Member(MemberNick::new("claude").unwrap()),
                text: "Use a reversible migration.".into(),
            }],
            question: Text::new("Which proposal is safer?").unwrap(),
        },
        debate_id: None,
        contest_id: None,
    }
}
fn ruling(opened: &CaseOpened) -> CaseRuling {
    CaseRuling {
        completed: CompletedGeneration {
            generation: GenerationIdentity {
                message_id: MessageId::new(),
                work_id: WorkId::new(),
                trigger_event_id: EventId::new(),
                attempt: 1,
            },
            model: opened.judge_model.clone(),
            finish_reason: FinishReason::Stop,
            usage: None,
        },
        case_id: opened.case_id,
        judge_invocation_id: opened.judge_invocation_id,
        in_reply_to_event_id: EventId::new(),
        content: Text::new(
            "Prefer the reversible migration. Verify the rollback before proceeding.",
        )
        .unwrap(),
    }
}
fn screen(buf: &Buffer) -> String {
    (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
#[test]
fn standalone_ruling_and_followup_viewports() {
    let opened = opened();
    let mut view = CaseView::from(&opened);
    view.judge_name = "ultra".into();
    let mut accepted = ruling(&opened);
    accepted.in_reply_to_event_id = "01900000-0000-7000-8000-000000000004".parse().unwrap();
    assert!(view.add_ruling(&accepted));
    view.original_verdict = Some(accepted.in_reply_to_event_id);
    let followup = CaseFollowup {
        case_id: opened.case_id,
        user_event_id: "01900000-0000-7000-8000-000000000005".parse().unwrap(),
        judge_invocation_id: EventId::new(),
        work_id: WorkId::new(),
    };
    assert!(view.add_followup(&followup, "What should the rollback verify?"));
    for (width, height) in [(80, 24), (120, 40), (32, 32)] {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        let rects = render(&view, area, &mut buf, &Palette::new(ColorTier::NoColor));
        assert_eq!(rects.rulings.len(), 1);
        assert_eq!(rects.followups.len(), 1);
        let text = screen(&buf);
        assert!(!text.contains("Winner:"));
        assert!(!text.contains("judge/actual"), "{text}");
        assert!(text.contains("Judge: ultra"), "{text}");
        assert!(!text.contains("/10"));
        insta::assert_snapshot!(format!("case_{width}x{height}"), text);
    }
}
#[test]
fn case_identity_deduplication_and_failure() {
    let opened = opened();
    let mut view = CaseView::from(&opened);
    let mut accepted = ruling(&opened);
    assert!(view.add_ruling(&accepted));
    assert!(view.add_ruling(&accepted));
    assert_eq!(view.entries.len(), 1);
    accepted.case_id = CaseId::new();
    assert!(!view.add_ruling(&accepted));
    let followup = CaseFollowup {
        case_id: opened.case_id,
        user_event_id: EventId::new(),
        judge_invocation_id: EventId::new(),
        work_id: WorkId::new(),
    };
    assert!(view.add_followup(&followup, "Why?"));
    assert!(view.add_followup(&followup, "Why?"));
    assert_eq!(view.entries.len(), 2);
    view.failure = Some("Exact core validation error".into());
    let area = Rect::new(0, 0, 80, 30);
    let mut buf = Buffer::empty(area);
    render(&view, area, &mut buf, &Palette::new(ColorTier::NoColor));
    assert!(screen(&buf).contains("Exact core validation error"));
    view.collapsed = true;
    let rects = render(&view, area, &mut buf, &Palette::new(ColorTier::NoColor));
    assert!(rects.rulings.is_empty());
}

#[test]
fn failed_empty_case_is_retained_when_owner_ends() {
    use squad_tui::{
        fx::{FeedOrigin, FxQueue},
        session::Session,
    };
    use std::time::Duration;
    let id = ContestId::new();
    let mut open = opened();
    open.contest_id = Some(id);
    let mut view = CaseView::from(&open);
    view.failure = Some("fixture".into());
    let mut session = Session::default();
    session.cases.insert(open.case_id, view);
    let base = EnvelopeBase {
        version: 1,
        id: EventId::new(),
        room_id: MainRoom::Main,
        correlation_id: EventId::new(),
        causation_id: None,
        sender: Actor::System,
        recipients: vec![],
        created_at: std::time::SystemTime::now().into(),
    };
    session.reduce(
        FeedItem::Committed(CommittedEnvelope {
            commit: CommitFields {
                seq: Cursor::new(1).unwrap(),
                accepted_at: base.created_at,
                commit_index: 0,
                commit_size: 1,
            },
            base,
            content: EnvelopePayload::ContestState(ContestState::Generic(GenericContestState {
                contest_id: id,
                kind: ContestKind::Survey,
                state_version: 1,
                status: Text::new("FAILED").unwrap(),
                step_id: None,
                artifact_event_ids: vec![],
                terminal_reason: None,
            })),
        }),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
    let view = &session.cases[&open.case_id];
    let area = Rect::new(0, 0, 100, 30);
    let mut buf = Buffer::empty(area);
    render(view, area, &mut buf, &Palette::new(ColorTier::TrueColor));
    let text: String = buf.content.iter().map(|c| c.symbol()).collect();
    assert!(text.contains("Judging failed") && !text.contains("awaiting ruling"));
}

#[test]
fn leftover_debate_case_describes_committed_phase() {
    for (status, expected) in [
        (
            DebateStatus::RoundRunning,
            "Debate in progress; judging has not started",
        ),
        (DebateStatus::Judging, "awaiting ruling"),
        (
            DebateStatus::CompleteUnjudged,
            "Arguments finished without a ruling",
        ),
        (DebateStatus::Stopped, "Debate stopped without a ruling"),
        (DebateStatus::Failed, "Debate failed without a ruling"),
    ] {
        let mut view = CaseView::from(&opened());
        view.debate_status = Some(status.clone());
        let mut b = Buffer::empty(Rect::new(0, 0, 80, 24));
        render(&view, b.area, &mut b, &Palette::new(ColorTier::NoColor));
        let text = screen(&b);
        assert!(text.contains(expected), "{status:?}: {text}");
        assert_eq!(
            text.contains("awaiting ruling"),
            status == DebateStatus::Judging
        );
    }
}

#[test]
fn failed_judging_names_repair_and_exit() {
    let mut view = CaseView::from(&opened());
    view.failure = Some("Timed out".into());
    for (width, height) in [(80, 24), (160, 50)] {
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        render(&view, area, &mut buffer, &Palette::new(ColorTier::NoColor));
        let text = screen(&buffer);
        assert!(text.contains("/judge"), "{text}");
        assert!(text.contains("Ctrl+C"), "{text}");
        if width == 80 {
            insta::assert_snapshot!("failed_judge_repair_80x24", text);
        }
    }
}

#[test]
fn ended_followup_has_recommended_retry_and_host_exit() {
    let mut view = CaseView::from(&opened());
    view.settled = true;
    view.add_followup(
        &CaseFollowup {
            case_id: view.opened.case_id,
            user_event_id: EventId::new(),
            judge_invocation_id: EventId::new(),
            work_id: WorkId::new(),
        },
        "Retained follow-up",
    );
    for (width, height) in [(80, 24), (160, 50)] {
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        render(&view, area, &mut buffer, &Palette::new(ColorTier::NoColor));
        let frame = screen(&buffer);
        assert_eq!(frame.matches("(recommended)").count(), 1, "{frame}");
        assert!(frame.contains("Retry (recommended)"), "{frame}");
        assert!(frame.contains("Ctrl+C"));
        if width == 80 {
            insta::assert_snapshot!("ended_followup_repair_80x24", frame);
        }
    }
}
