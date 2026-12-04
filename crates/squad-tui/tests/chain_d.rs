#[path = "support/saved_followups.rs"]
mod saved_followups;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use serde_json::json;
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    now_what::{Action, ResultPlan},
    save::SavedResult,
    session::LifecycleStatus,
};
use std::time::Duration;
fn app() -> App {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    a.guided.screen = None;
    a.guided.answered_offer = true;
    a
}
fn feed(a: &mut App, event: EnvelopePayload) {
    a.session.reduce(
        FeedItem::Committed(saved_followups::committed(event)),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
}
fn screen(a: &mut App, name: &str) -> String {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(a, frame, Duration::ZERO))
        .unwrap();
    let text = terminal
        .backend()
        .buffer()
        .content
        .chunks(80)
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    if let Ok(dir) = std::env::var("SQUAD_CHAIN_D_CAPTURE_DIR") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            std::path::Path::new(&dir).join(format!("{name}.txt")),
            &text,
        )
        .unwrap();
    }
    text
}
fn prd(id: ContestId, state: &str, version: u64, reason: Option<&str>) -> EnvelopePayload {
    EnvelopePayload::BassAckwardsPrdState(serde_json::from_value(json!({"contestId":id,"state":state,"stateVersion":version,"stepId":null,"round":0,"artifactEventIds":[],"terminalReason":reason})).unwrap())
}
fn step(id: ContestId, ordinal: u32, work: WorkId) -> EnvelopePayload {
    EnvelopePayload::ContestStep(ContestStep {
        contest_id: id,
        step_id: StepId::new(),
        ordinal,
        script_version: "test".parse().unwrap(),
        move_name: ContestMove::Fanout,
        inputs: vec![],
        assignments: vec![ContestAssignment {
            target: Target::Member("nano".parse().unwrap()),
            context_id: ContextId("main".into()),
            payload_refs: vec![],
            work_id: Some(work),
        }],
    })
}
fn result(id: ContestId, kind: ContestKind, action: Action, status: LifecycleStatus) -> ResultPlan {
    ResultPlan {
        chain: None,
        repeat: None,
        id,
        kind,
        question: "Design a bounded service".into(),
        rematch_prompt: "Design a bounded service".into(),
        rematch_command: None,
        plan: Some("Bound the queue and verify release checks.".into()),
        action: Some(action),
        champion: Some("nano".into()),
        members: vec!["nano".into()],
        saved: Some(SavedResult {
            path: "bounded-service-prd.md".into(),
            markdown: "# Bounded service PRD\n\nUse bounded queues.\n".into(),
            acknowledgement: "saved".into(),
        }),
        root: None,
        findings: Some("Capacity needs verification".into()),
        status,
        error: None,
        can_save: true,
    }
}
#[test]
fn failures_name_their_phase_and_retire_on_the_next_step_live_and_restored() {
    let mut a = app();
    let id = ContestId::new();
    let work = WorkId::new();
    feed(&mut a, prd(id, "BUILDING_TREES", 1, None));
    feed(&mut a, step(id, 3, work));
    let error:ErrorPayload=serde_json::from_value(json!({"code":"MODE_INVALID_OUTPUT","text":"tree cycle or depth exceeds four","retryable":false,"workId":work,"contestId":id})).unwrap();
    feed(
        &mut a,
        EnvelopePayload::WorkState(WorkStateEvent {
            work_id: work,
            trigger_event_id: EventId::new(),
            target: Target::Member("nano".parse().unwrap()),
            context_id: ContextId("main".into()),
            attempt: 1,
            status: WorkStatus::Failed,
            error: Some(error.clone()),
            debate_id: None,
            case_id: None,
            contest_id: Some(id),
        }),
    );
    feed(&mut a, EnvelopePayload::Error(error));
    let text = screen(&mut a, "04-tree-failure");
    assert!(text.contains("nano · PRD tree failed"), "{text}");
    feed(&mut a, prd(id, "MUST_HAVES", 2, None));
    feed(&mut a, step(id, 7, WorkId::new()));
    assert!(a.session.last_error.is_none());
    let text = screen(&mut a, "05-must-haves");
    assert!(!text.contains("PRD tree failed"), "{text}");
    let snapshot = a.session.snapshot.clone();
    a.session.restore(snapshot);
    assert!(a.session.last_error.is_none());
}
#[test]
fn fallback_notice_fits_and_retires_when_judging_settles() {
    let mut a = app();
    let id = ContestId::new();
    let notice=SystemNotice { code:"JUDGE_FALLBACK".parse().unwrap(),text:"The judge could not rule after one retry. Participant openai will rule on other members’ findings; its own findings remain Unruled, kept.".parse().unwrap(),work_id:None,debate_id:None,case_id:None,contest_id:Some(id) };
    feed(&mut a, EnvelopePayload::SystemNotice(notice.clone()));
    let text = screen(&mut a, "06-judge-fallback");
    assert!(
        text.contains("OpenAI is judging instead; its own findings stay unruled"),
        "{text}"
    );
    let notice_line = text
        .lines()
        .find(|line| line.contains("judging instead"))
        .unwrap();
    assert!(!notice_line.contains('…'), "{text}");
    feed(&mut a, prd(id, "COMPLETE", 2, None));
    assert!(a.session.phase_notice.is_none());
    feed(&mut a, EnvelopePayload::SystemNotice(notice));
    a.session.restore(Default::default());
    assert!(
        a.session.phase_notice.is_none(),
        "a different restored room cannot retain the prior fallback notice"
    );
}
#[test]
fn prd_failure_explains_consensus_and_offers_the_selected_retry() {
    let mut a = app();
    let id = ContestId::new();
    feed(&mut a, prd(id, "FAILED", 2, Some("no_shared_done")));
    let mut r = result(
        id,
        ContestKind::BassAckwardsPrd,
        Action::Prd,
        LifecycleStatus::Failed,
    );
    saved_followups::attach(&mut a, &mut r);
    a.now_what.result = Some(r);
    a.rebuild_now_what();
    let text = screen(&mut a, "07-prd-failed");
    assert!(
        text.contains("The squad did not agree on completion criteria."),
        "{text}"
    );
    assert!(
        !text.contains("no shared done") && !text.contains("resubmit"),
        "{text}"
    );
    let menu = a.now_what.menu.as_ref().unwrap();
    assert_eq!(menu.options[menu.selected].action, Action::Read);
    assert!(menu.options.iter().any(|row| row.key == 'r'));
}
#[test]
fn saved_nancy_and_prd_defaults_advance_even_with_open_findings() {
    for (kind, action, next, name) in [
        (
            ContestKind::NegativeNancy,
            Action::Nancy,
            Action::Prd,
            "01-nancy-default",
        ),
        (
            ContestKind::BassAckwardsPrd,
            Action::Prd,
            Action::Read,
            "02-prd-default",
        ),
    ] {
        let mut a = app();
        let mut r = result(ContestId::new(), kind, action, LifecycleStatus::Complete);
        saved_followups::attach(&mut a, &mut r);
        r.chain
            .as_mut()
            .unwrap()
            .findings
            .push(squad_tui::plan_chain::ChainFinding {
                id: "F1".into(),
                source: "findings.md".into(),
                detail: "Capacity needs verification".into(),
                fixed: false,
                handling: "retain as a release check".into(),
            });
        a.now_what.result = Some(r);
        a.rebuild_now_what();
        let menu = a.now_what.menu.as_ref().unwrap();
        assert_eq!(menu.options[menu.selected].action, Action::Read);
        assert!(menu.options.iter().any(|row| row.action == next));
        screen(&mut a, name);
        if next == Action::Read {
            a.now_what_event(&Event::Key(KeyEvent::new(
                KeyCode::Enter,
                KeyModifiers::NONE,
            )));
            let text = screen(&mut a, "03-prd-reader");
            assert!(text.contains("Enter/q: room"));
            assert!(text.contains("End of document") || text.contains("% · PgUp/Dn"));
            a.now_what_event(&Event::Key(KeyEvent::new(
                KeyCode::Enter,
                KeyModifiers::NONE,
            )));
            assert!(!a.now_what.reading);
            assert!(a.now_what.menu.is_none());
        }
    }
}
#[test]
fn rejected_nancy_ballot_is_plain_in_transcript_and_retained_in_details() {
    let mut a = app();
    let id = ContestId::new();
    let raw =
        r#"{"offTask":null,"reasons":[{"duplicateOf":null,"evidence":"raw rejected ballot"}]}"#;
    let report = json!({"reasons":[],"revision":{"plan":"Bound the queue.","dispositions":[]},"labelledReplies":[format!("@ultra, before revision round 1: did not supply only failure reasons: {raw}")],"forfeits":[],"summary":"Review the findings before release.","finished":{"savedResultPath":format!("{id}-nancy.md"),"revisedPlan":"Bound the queue.","survivingReasons":[]}});
    let artifact = EnvelopePayload::ContestArtifact(ContestArtifact {
        kind: Some(ContestKind::NegativeNancy),
        round: None,
        actor: None,
        audience: Some(ArtifactAudience::Human),
        body: Some(report),
        contest_id: id,
        step_id: StepId::new(),
        artifact_kind: "negative_nancy.report".parse().unwrap(),
        work_id: None,
        source_refs: vec![],
        data: json!({}),
    });
    let compact = squad_tui::widgets::contest_status::terminal_report(&artifact).unwrap();
    assert!(compact.contains("Ultra's critique was off-task and was not counted"));
    assert!(!compact.contains(raw) && !compact.contains(&id.to_string()));
    assert!(
        squad_tui::widgets::contest_status::terminal_report_details(&artifact, true)
            .unwrap()
            .contains(raw)
    );
    feed(&mut a, EnvelopePayload::NegativeNancyState(serde_json::from_value(json!({"contestId":id,"state":"COMPLETE","stateVersion":2,"stepId":null,"round":1,"artifactEventIds":[],"terminalReason":null})).unwrap()));
    feed(&mut a, artifact);
    let text = screen(&mut a, "08-nancy-rejected-ballot");
    assert!(
        text.contains("critique was off-task and was not counted"),
        "{text}"
    );
    assert!(
        !text.contains("offTask") && !text.contains("duplicateOf"),
        "{text}"
    );
}

#[test]
fn unchallenged_vector_titles_are_visible_in_the_transcript() {
    let mut a = app();
    let id = ContestId::new();
    feed(&mut a,EnvelopePayload::BlowItUpState(serde_json::from_value(json!({"contestId":id,"state":"COMPLETE","stateVersion":2,"stepId":null,"round":0,"artifactEventIds":[],"terminalReason":null})).unwrap()));
    feed(
        &mut a,
        EnvelopePayload::ContestArtifact(ContestArtifact {
            kind: Some(ContestKind::BlowItUp),
            round: None,
            actor: None,
            audience: Some(ArtifactAudience::Human),
            body: Some(
                json!({"findings":[],"killed":[],"additions":[],"unchallenged":["Unbounded queue overload","Missing release verification"],"skipped":[]}),
            ),
            contest_id: id,
            step_id: StepId::new(),
            artifact_kind: "blow_it_up.report".parse().unwrap(),
            work_id: None,
            source_refs: vec![],
            data: json!({}),
        }),
    );
    let text = screen(&mut a, "09-unchallenged-vector-names");
    assert!(text.contains("Unbounded queue overload"), "{text}");
    assert!(text.contains("Missing release verification"), "{text}");
    assert!(!text.contains("item, item"));
}

#[test]
fn structured_reply_stream_and_completion_keep_machine_fields_in_f7() {
    for complete in [false, true] {
        let mut a = app();
        let id = MessageId::new();
        let raw = "{\n  \"executiveSummary\": \"A bounded service\",\n  \"duplicateOf\": null\n}";
        a.session
            .transcript
            .complete(id, Actor::Member("ultra".parse().unwrap()), 1, raw.into());
        a.session.transcript.cards.get_mut(&id).unwrap().complete = complete;
        let text = screen(
            &mut a,
            if complete {
                "11-structured-reply-complete"
            } else {
                "10-structured-reply-stream"
            },
        );
        assert!(
            !text.contains("executiveSummary") && !text.contains("duplicateOf"),
            "{text}"
        );
        assert!(text.contains("F7"));
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        let text = screen(&mut a, "12-structured-reply-details");
        assert!(text.contains("executiveSummary"), "{text}");
    }
}

#[test]
fn completed_chain_steps_are_not_preselected_again_but_failed_attempts_are_retryable() {
    for (label, next) in [
        ("patched plan", Action::Nancy),
        ("nancy", Action::Prd),
        ("PRD", Action::Read),
    ] {
        for status in [
            LifecycleStatus::Complete,
            LifecycleStatus::Failed,
            LifecycleStatus::Stopped,
            LifecycleStatus::Cancelled,
        ] {
            let mut a = app();
            let mut r = result(
                ContestId::new(),
                ContestKind::BlowItUp,
                Action::BlowUp,
                status,
            );
            saved_followups::attach(&mut a, &mut r);
            r.chain
                .as_mut()
                .unwrap()
                .files
                .push(squad_tui::plan_chain::ChainFile {
                    markdown: "Earlier saved work".into(),
                    path: "prior.md".into(),
                    label: label.into(),
                });
            a.now_what.result = Some(r);
            a.rebuild_now_what();
            let menu = a.now_what.menu.as_ref().unwrap();
            if status == LifecycleStatus::Complete {
                assert_eq!(menu.options[menu.selected].action, Action::Read, "{label}");
                assert!(menu.options.iter().any(|row| row.action == next));
            } else {
                assert_eq!(
                    menu.options[menu.selected].action,
                    Action::Read,
                    "{label}/{status:?}"
                );
                assert!(menu.options.iter().any(|row| row.key == 'r'));
            }
        }
    }
}

#[test]
fn earlier_result_export_ids_are_available_in_f7_and_absent_from_compact_history() {
    let mut a = app();
    let older = ContestId::new();
    let newer = ContestId::new();
    feed(&mut a, prd(older, "FAILED", 1, Some("no_shared_done")));
    feed(&mut a, prd(newer, "COMPLETE", 1, None));
    let text = screen(&mut a, "13-earlier-result-compact");
    assert!(
        text.contains("F7 details: export this earlier result"),
        "{text}"
    );
    assert!(
        !text.contains(&older.to_string()) && !text.contains(&newer.to_string()),
        "{text}"
    );
    let model = a
        .composed
        .transcript
        .message(older.to_string().parse().unwrap())
        .unwrap();
    assert!(!model.source.contains(&older.to_string()));
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    screen(&mut a, "14-earlier-result-details");
    let model = a
        .composed
        .transcript
        .message(older.to_string().parse().unwrap())
        .unwrap();
    assert!(
        model
            .source
            .contains(&format!("/export bass_ackwards_prd {older}")),
        "{}",
        model.source
    );
}
