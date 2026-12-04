use squad_protocol::*;
use squad_tui::widgets::bass_ackwards_prd::*;

fn deliver(
    session: &mut squad_tui::session::Session,
    payload: EnvelopePayload,
    seq: i64,
    at: DateTime,
) {
    let id = EventId::new();
    session.reduce(
        FeedItem::Committed(CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id,
                room_id: MainRoom::Main,
                correlation_id: id,
                causation_id: None,
                sender: Actor::System,
                recipients: vec![],
                created_at: at,
            },
            commit: CommitFields {
                seq: Cursor::new(seq).unwrap(),
                accepted_at: at,
                commit_index: 0,
                commit_size: 1,
            },
            content: payload,
        }),
        squad_tui::fx::FeedOrigin::Live,
        std::time::Duration::ZERO,
        &mut squad_tui::fx::FxQueue::new(),
    );
}

#[test]
fn prd_member_and_judge_retry_cause_survives_provider_timer_reset_until_work_finishes() {
    for (phase, target, purpose, cause) in [
        (
            BassAckwardsPrdStatus::DefiningDone,
            Target::Member("alice".parse().unwrap()),
            "PRD done criteria",
            "/items: minItems",
        ),
        (
            BassAckwardsPrdStatus::Merging,
            Target::Judge,
            "PRD merge",
            "unknown DoD id",
        ),
        (
            BassAckwardsPrdStatus::Finalizing,
            Target::Judge,
            "PRD finalization",
            "missing decision",
        ),
    ] {
        let mut session = squad_tui::session::Session::default();
        let at: DateTime = "2026-12-04T10:00:00Z".parse().unwrap();
        let retry_at: DateTime = "2026-12-04T10:03:00Z".parse().unwrap();
        let observe_at: DateTime = "2026-12-04T10:03:05Z".parse().unwrap();
        let contest = ContestId::new();
        let work = WorkId::new();
        deliver(
            &mut session,
            EnvelopePayload::BassAckwardsPrdState(BassAckwardsPrdState {
                contest_id: contest,
                state_version: 1,
                state: phase,
                step_id: Some(StepId::new()),
                round: 0,
                artifact_event_ids: vec![],
                terminal_reason: None,
            }),
            1,
            at,
        );
        let mut state = WorkStateEvent {
            work_id: work,
            trigger_event_id: EventId::new(),
            target: target.clone(),
            context_id: ContextId("prd-retry-fixture".into()),
            attempt: 0,
            status: WorkStatus::Queued,
            error: None,
            debate_id: None,
            case_id: None,
            contest_id: Some(contest),
        };
        deliver(
            &mut session,
            EnvelopePayload::WorkState(state.clone()),
            2,
            at,
        );
        let limits = SystemNotice {
            code: "PROVIDER_LIMITS".parse().unwrap(),
            text: "each model has up to 3 min\nEach attempt: up to 180 s total"
                .parse()
                .unwrap(),
            work_id: Some(work),
            debate_id: None,
            case_id: None,
            contest_id: Some(contest),
        };
        deliver(
            &mut session,
            EnvelopePayload::SystemNotice(limits.clone()),
            3,
            at,
        );
        let text = format!(
            "{target} {purpose}: attempt 1 failed: {cause}. Repair attempt 2 uses saved input; /stop cancels."
        );
        deliver(
            &mut session,
            EnvelopePayload::SystemNotice(SystemNotice {
                code: "PRD_STEP_RETRY".parse().unwrap(),
                text: text.clone().parse().unwrap(),
                work_id: Some(work),
                debate_id: None,
                case_id: None,
                contest_id: Some(contest),
            }),
            4,
            retry_at,
        );
        deliver(
            &mut session,
            EnvelopePayload::SystemNotice(limits),
            5,
            retry_at,
        );
        assert_eq!(retry_notice(&session), Some((work, text)));
        assert!(
            session
                .provider_wait_hint(observe_at)
                .unwrap()
                .contains("0:05 / 3 min")
        );
        assert!(
            session.error_payload.is_none(),
            "a repair announcement does not make the work terminal"
        );
        state.attempt = 2;
        state.status = WorkStatus::Completed;
        deliver(
            &mut session,
            EnvelopePayload::WorkState(state),
            6,
            observe_at,
        );
        assert!(
            retry_notice(&session).is_none(),
            "completed work must stop displaying its repair wait"
        );
    }
}

#[test]
fn prd_replacement_notice_selects_its_own_work_among_concurrent_members() {
    let mut session = squad_tui::session::Session::default();
    let at: DateTime = "2026-12-04T10:00:00Z".parse().unwrap();
    let contest = ContestId::new();
    deliver(
        &mut session,
        EnvelopePayload::BassAckwardsPrdState(BassAckwardsPrdState {
            contest_id: contest,
            state_version: 1,
            state: BassAckwardsPrdStatus::BuildingTrees,
            step_id: Some(StepId::new()),
            round: 0,
            artifact_event_ids: vec![],
            terminal_reason: None,
        }),
        1,
        at,
    );
    let works = [WorkId::new(), WorkId::new()];
    for (index, work) in works.into_iter().enumerate() {
        deliver(
            &mut session,
            EnvelopePayload::WorkState(WorkStateEvent {
                work_id: work,
                trigger_event_id: EventId::new(),
                target: Target::Member(if index == 0 { "alice" } else { "bob" }.parse().unwrap()),
                context_id: ContextId("prd-concurrent-fixture".into()),
                attempt: 0,
                status: WorkStatus::Queued,
                error: None,
                debate_id: None,
                case_id: None,
                contest_id: Some(contest),
            }),
            2 + index as i64,
            at,
        );
    }
    let text = "carol PRD backward plan: replacing alice after attempt 2 failed: unknown DoD id. Replacement attempt 1 uses saved input; /stop cancels.";
    deliver(
        &mut session,
        EnvelopePayload::SystemNotice(SystemNotice {
            code: "PRD_STEP_RETRY".parse().unwrap(),
            text: text.parse().unwrap(),
            work_id: Some(works[1]),
            debate_id: None,
            case_id: None,
            contest_id: Some(contest),
        }),
        4,
        at,
    );
    assert_eq!(
        retry_notice(&session),
        Some((works[1], text.into())),
        "the caller must attach the replacement's timer, not another active member's"
    );
}
#[test]
fn view_has_house_dividers_collapsed_trees_last_look_and_saved_path() {
    let mut v = View::default();
    let s = BassAckwardsPrdState {
        contest_id: ContestId::new(),
        state_version: 1,
        state: BassAckwardsPrdStatus::AwaitingHuman,
        step_id: None,
        round: 0,
        artifact_event_ids: vec![],
        terminal_reason: None,
    };
    v.apply(
        EventId::new(),
        &EnvelopePayload::BassAckwardsPrdState(s.clone()),
    );
    let body = serde_json::json!({"filename":"prd-test.md","path":"/private/exports/prd-test.md","bytes":1,"sha256":"hash"});
    let a = ContestArtifact {
        contest_id: s.contest_id,
        step_id: StepId::new(),
        kind: Some(ContestKind::BassAckwardsPrd),
        artifact_kind: "bass_ackwards_prd.saved".parse().unwrap(),
        round: Some(0),
        actor: Some(Actor::System),
        audience: Some(ArtifactAudience::Human),
        body: Some(body.clone()),
        work_id: None,
        source_refs: vec![],
        data: body,
    };
    let saved_event = EventId::new();
    v.apply(saved_event, &EnvelopePayload::ContestArtifact(a));
    assert_eq!(
        v.artifacts[&saved_event].body.as_ref().unwrap()["path"],
        "/private/exports/prd-test.md"
    );
    assert_eq!(
        v.artifacts[&saved_event].data["path"],
        "/private/exports/prd-test.md"
    );
    let text = render(&v).join("\n");
    for marker in [
        "BASS ACKWARDS",
        "SAVED",
        "LAST LOOK",
        "PRD saved to prd-test.md",
    ] {
        assert!(text.contains(marker), "{marker}");
    }
    assert!(!text.contains("/private/exports/"), "{text}");
    for empty in [
        "DONE FIRST",
        "BACKWARD TREES",
        "MERGED PRD",
        "REVIEW",
        "LAST MUST-HAVES",
        "CHECKS",
        "0 trees",
    ] {
        assert!(!text.contains(empty));
    }
}
