use ratatui::{buffer::Buffer, layout::Rect};
use serde_json::json;
use squad_protocol::*;
use squad_tui::{
    fx::{ColorTier, Palette},
    widgets::{
        bass_ackwards_prd, blow_it_up, census, crosscheck, debate, decide, forecast, forge, grill,
        negotiate, probe, readback, survey, tune,
    },
};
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
fn state_json(status: &str) -> serde_json::Value {
    json!({"contestId": ContestId::new(), "stateVersion": 2, "state": status, "stepId": StepId::new(), "round": 1, "artifactEventIds": [], "terminalReason": null})
}
fn artifact(id: ContestId, kind: &str, body: serde_json::Value) -> ContestArtifact {
    ContestArtifact {
        kind: None,
        round: Some(1),
        actor: None,
        audience: Some(ArtifactAudience::Human),
        body: Some(body),
        contest_id: id,
        step_id: StepId::new(),
        artifact_kind: Text::new(kind).unwrap(),
        work_id: None,
        source_refs: vec![],
        data: json!({}),
    }
}
fn debate_state() -> DebateState {
    DebateState {
        debate_id: DebateId::new(),
        state: DebateStatus::RoundRunning,
        debaters: ["alpha".parse().unwrap(), "beta".parse().unwrap()],
        round: 1,
        total_rounds: 2,
        judge_model: "fixture/judge".into(),
        judge_requested: true,
        state_version: 1,
        terminal_reason: None,
        case_id: Some(CaseId::new()),
        case_ids: vec![],
    }
}
fn committed(content: EnvelopePayload) -> CommittedEnvelope {
    CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
            causation_id: None,
            sender: Actor::Judge,
            recipients: vec![Recipient::Me],
            created_at: std::time::SystemTime::now().into(),
        },
        content,
        commit: CommitFields {
            seq: Cursor::new(1).unwrap(),
            accepted_at: "2026-11-29T00:00:00Z".parse().unwrap(),
            commit_index: 0,
            commit_size: 1,
        },
    }
}
fn completed() -> CompletedGeneration {
    CompletedGeneration {
        generation: GenerationIdentity {
            message_id: MessageId::new(),
            work_id: WorkId::new(),
            trigger_event_id: EventId::new(),
            attempt: 1,
        },
        model: Text::new("fixture/judge").unwrap(),
        finish_reason: FinishReason::Stop,
        usage: None,
    }
}
#[test]
fn census_has_no_invented_estimate_or_viewport_height() {
    let v = census::CensusView::default();
    let area = Rect::new(0, 0, 80, 24);
    let mut b = Buffer::empty(area);
    let r = census::render(&v, area, &mut b, &Palette::new(ColorTier::NoColor));
    assert!(!screen(&b).contains("Estimate unavailable"));
    assert_eq!(r.content_height, 1);
}
#[test]
fn census_sources_are_counts_and_height_tracks_wrapping() {
    let id = EventId::new();
    let mut v = census::CensusView::default();
    v.plans.push(CensusPlan {
        contest_id: ContestId::new(),
        version: 1,
        text: Text::new("a longer word ".repeat(30)).unwrap(),
        source_event_ids: vec![id],
    });
    assert!(v.text().contains("Sources: 1 committed events"));
    assert!(!v.text().contains(&id.to_string()));
    for width in [40, 80] {
        let area = Rect::new(0, 0, width, 100);
        let mut b = Buffer::empty(area);
        let r = census::render(&v, area, &mut b, &Palette::new(ColorTier::NoColor));
        let expected = ratatui::widgets::Paragraph::new(v.text())
            .wrap(ratatui::widgets::Wrap { trim: false })
            .line_count(width);
        assert_eq!(r.content_height, expected);
    }
    let mut buffer = Buffer::empty(Rect::new(0, 0, 80, 24));
    for cell in &mut buffer.content {
        cell.set_symbol("x");
    }
    let original = buffer.clone();
    census::render(
        &v,
        Rect::new(0, 10, 80, 0),
        &mut buffer,
        &Palette::new(ColorTier::NoColor),
    );
    assert_eq!(
        buffer, original,
        "an empty viewport must not paint above its origin"
    );
}
