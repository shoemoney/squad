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
        assert_eq!(menu.options[menu.selected].action, next);
        assert!(menu.options.iter().any(|row| row.action == Action::Read));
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
                assert_eq!(menu.options[menu.selected].action, next, "{label}");
                assert!(menu.options.iter().any(|row| row.action == Action::Read));
                assert!(menu.options.iter().any(|row| row.action == next), "{label}");
            } else {
                assert_eq!(menu.options[menu.selected].key, 'r', "{label}/{status:?}");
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
