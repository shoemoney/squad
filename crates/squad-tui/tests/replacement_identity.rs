//! Neutral offline event sequences: no provider or private run artifacts.
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    session::Session,
};
use std::time::Duration;

fn feed(session: &mut Session, content: EnvelopePayload) {
    let seq = session.snapshot.cursor.map_or(1, |c| c.get() + 1);
    session.reduce(
        FeedItem::Committed(CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id: EventId::new(),
                room_id: MainRoom::Main,
                correlation_id: EventId::new(),
                causation_id: None,
                sender: Actor::System,
                recipients: vec![Recipient::Me],
                created_at: std::time::SystemTime::now().into(),
            },
            commit: CommitFields {
                seq: Cursor::new(seq).unwrap(),
                accepted_at: std::time::SystemTime::now().into(),
                commit_index: 0,
                commit_size: 1,
            },
            content,
        }),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
}
fn work(id: ContestId, trigger: EventId, target: Target) -> WorkStateEvent {
    WorkStateEvent {
        work_id: WorkId::new(),
        trigger_event_id: trigger,
        target,
        context_id: ContextId("synthetic".into()),
        attempt: 1,
        status: WorkStatus::Running,
        error: None,
        debate_id: None,
        case_id: None,
        contest_id: Some(id),
    }
}
fn failover(session: &mut Session, prior: &mut WorkStateEvent, member: &str) -> WorkStateEvent {
    prior.status = WorkStatus::Failed;
    prior.error = Some(
        serde_json::from_value(serde_json::json!({
            "code":"MODE_INVALID_OUTPUT","text":"Synthetic invalid output","retryable":false,
            "workId":prior.work_id,"contestId":prior.contest_id
        }))
        .unwrap(),
    );
    feed(session, EnvelopePayload::WorkState(prior.clone()));
    let mut next = prior.clone();
    next.work_id = WorkId::new();
    next.status = WorkStatus::Queued;
    next.error = None;
    feed(session, EnvelopePayload::WorkState(next.clone()));
    feed(
        session,
        EnvelopePayload::SystemNotice(SystemNotice {
            code: "MODEL_FAILOVER".parse().unwrap(),
            text: format!("previous could not answer. {member} is answering instead.")
                .parse()
                .unwrap(),
            work_id: Some(prior.work_id),
            contest_id: prior.contest_id,
            case_id: None,
            debate_id: None,
        }),
    );
    next.status = WorkStatus::Running;
    feed(session, EnvelopePayload::WorkState(next.clone()));
    next
}
fn assert_actor(session: &Session, id: ContestId, work: WorkId, actor: &str) {
    let hint = session
        .provider_wait_hint(std::time::SystemTime::now().into())
        .unwrap();
    assert!(
        hint.starts_with(&format!("{actor}: this attempt")),
        "{hint}"
    );
    assert!(session.contests[&id].work[&work].line().starts_with(actor));
}
#[test]
fn logical_judge_and_tree_targets_keep_current_responder_live_and_after_replay() {
    for target in [Target::Judge, Target::Member("alice".parse().unwrap())] {
        let mut session = Session::default();
        let id = ContestId::new();
        let mut first = work(id, EventId::new(), target.clone());
        feed(&mut session, EnvelopePayload::WorkState(first.clone()));
        let mut second = failover(&mut session, &mut first, "bob");
        let role = target.to_string();
        assert_actor(&session, id, second.work_id, &format!("{role} · bob"));
        let mut third = failover(&mut session, &mut second, "carol");
        assert_actor(&session, id, third.work_id, &format!("{role} · carol"));
        let mut restored = Session::default();
        restored.restore(session.snapshot.clone());
        assert_actor(&restored, id, third.work_id, &format!("{role} · carol"));
        assert!(
            restored
                .active_replacement_notice()
                .unwrap()
                .contains("carol is answering")
        );
        third.status = WorkStatus::Completed;
        feed(&mut restored, EnvelopePayload::WorkState(third));
        assert!(restored.active_replacement_notice().is_none());
        assert!(
            restored
                .provider_wait_hint(std::time::SystemTime::now().into())
                .is_none()
        );
        assert!(
            restored
                .contest_call_details()
                .contains("did not match the required format")
        );
    }
}
#[test]
fn replacement_notice_leads_historical_failure_at_both_widths_and_keeps_details() {
    for width in [80, 160] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (width, 24).into()).unwrap());
        app.guided.screen = None;
        let mut first = work(ContestId::new(), EventId::new(), Target::Judge);
        feed(&mut app.session, EnvelopePayload::WorkState(first.clone()));
        failover(&mut app.session, &mut first, "bob");
        app.session.last_error = Some("Historical failed ruling".into());
        app.session.phase_notice = Some((first.contest_id.unwrap(), "judge: logical phase".into()));
        let mut terminal = Terminal::new(TestBackend::new(width, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let text = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(text.contains("judge · bob: this attempt"), "{text}");
        assert!(text.contains("bob is answering instead"), "{text}");
        assert!(!text.contains("Historical failed ruling"), "{text}");
        assert!(
            app.status_notices
                .iter()
                .any(|n| n.contains("judge") && n.contains("failed"))
        );
        assert!(app.status_notices[0].contains("bob is answering"));
    }
}
#[test]
fn unusable_attack_outputs_keep_real_member_causes_instead_of_network_heading() {
    let mut session = Session::default();
    let id = ContestId::new();
    for (member, code, message) in [
        ("alice", "MODE_INVALID_OUTPUT", "invalid structured answer"),
        (
            "bob",
            "PROVIDER_ERROR",
            "provider exhausted its output limit without a visible answer",
        ),
    ] {
        let mut failed = work(id, EventId::new(), Target::Member(member.parse().unwrap()));
        failed.status = WorkStatus::Failed;
        failed.error = Some(
            serde_json::from_value(serde_json::json!({
                "code":code,"text":"Synthetic unusable output","providerMessage":message,
                "retryable":false,"workId":failed.work_id,"contestId":id
            }))
            .unwrap(),
        );
        feed(&mut session, EnvelopePayload::WorkState(failed));
    }
    feed(
        &mut session,
        EnvelopePayload::BlowItUpState(BlowItUpState {
            contest_id: id,
            state: BlowItUpStatus::Failed,
            state_version: 1,
            step_id: None,
            round: 0,
            artifact_event_ids: vec![],
            terminal_reason: Some("insufficient_attacks".parse().unwrap()),
        }),
    );
    let mut restored = Session::default();
    restored.restore(session.snapshot.clone());
    let (heading, causes) = restored.provider_failure_summary(id).unwrap();
    assert_eq!(heading, "Not enough usable attack responses");
    assert!(
        causes.contains("alice: its answer could not be used"),
        "{causes}"
    );
    assert!(
        causes.contains("bob: its provider reached the answer length limit"),
        "{causes}"
    );
    assert!(!causes.contains("connection"));
}

#[test]
fn a_long_notice_keeps_room_controls_visible_and_preserves_full_details() {
    for (width, height) in [(80, 24), (40, 24), (20, 8), (1, 1)] {
        let caps = TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap();
        let mut app = App::new(caps);
        app.guided.screen = None;
        let notice = "A retained diagnostic sentence. ".repeat(300);
        app.notice = Some("Earlier status note".into());
        app.session.phase_notice = Some((ContestId::new(), notice.clone()));
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
            .unwrap();
        assert_eq!(app.notice.as_deref(), Some("Earlier status note"));
        assert_eq!(app.session.phase_notice.as_ref().unwrap().1, notice);
        if width == 80 {
            let text: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            assert!(text.contains("Ctrl+C"), "{text}");
            assert!(app.composed.viewport.height > 0);
            assert!(app.status_notices.iter().any(|detail| detail == &notice));
        }
    }
}
