use ratatui::{buffer::Buffer, layout::Rect};
use squad_protocol::*;
use squad_tui::widgets::survey::{self, SurveyView};
fn event_id() -> EventId {
    "01900000-0000-7000-8000-000000000001".parse().unwrap()
}
fn fixture(collect: bool) -> SurveyView {
    let contest_id = event_id().to_string().parse().unwrap();
    let step_id = event_id().to_string().parse().unwrap();
    let completed = CompletedGeneration {
        generation: GenerationIdentity {
            message_id: event_id().to_string().parse().unwrap(),
            work_id: event_id().to_string().parse().unwrap(),
            trigger_event_id: event_id(),
            attempt: 1,
        },
        model: Text::new("fixture/judge").unwrap(),
        finish_reason: FinishReason::Stop,
        usage: None,
    };
    let s = SurveySetup {
        contest_id,
        question_message_id: event_id().to_string().parse().unwrap(),
        question: Text::new("What would establish the claim?").unwrap(),
        participants: vec![
            "alpha".parse().unwrap(),
            "beta".parse().unwrap(),
            "gamma".parse().unwrap(),
            "delta".parse().unwrap(),
        ],
        answers: vec![],
        collect,
    };
    let item = SurveyBallotItem {
        claim_id: "c1".into(),
        vote: SurveyChoice::Agree,
        confidence: 4,
        reason: "A reproducible observation supports this claim.".into(),
        change_evidence: Some("A contrary measurement".into()),
    };
    let vote = SurveyVote {
        contest_id,
        step_id,
        completed: completed.clone(),
        voter: "alpha".parse().unwrap(),
        ballot: SurveyBallot { votes: vec![item] },
    };
    let map = vec![
        SurveyClaimMap {
            claim_id: "c1".into(),
            first: SurveyTally {
                agree: 2,
                disagree: 1,
                unsure: 1,
                missing: 0,
            },
            final_tally: SurveyTally {
                agree: 3,
                disagree: 1,
                unsure: 0,
                missing: 0,
            },
            not_revoted: vec!["delta".parse().unwrap()],
            switches: vec![SurveySwitch {
                voter: "gamma".parse().unwrap(),
                from: SurveyChoice::Unsure,
                to: SurveyChoice::Agree,
            }],
            bands: vec![
                SurveyBand::Consensus,
                SurveyBand::Contested,
                SurveyBand::LoneDissents,
            ],
        },
        SurveyClaimMap {
            claim_id: "c2".into(),
            first: SurveyTally {
                agree: 0,
                disagree: 0,
                unsure: 3,
                missing: 1,
            },
            final_tally: SurveyTally {
                agree: 0,
                disagree: 0,
                unsure: 3,
                missing: 1,
            },
            not_revoted: vec![],
            switches: vec![],
            bands: vec![],
        },
    ];
    let e = SurveyReportEntry {
        claim_id: "c1".into(),
        explanation: "Reasons on both sides are retained; consensus is not proof.".into(),
        settling_question: "Which independent measurement settles the disagreement?".into(),
    };
    let report = SurveyReport {
        contest_id,
        step_id,
        completed,
        map,
        completeness: None,
        report: SurveyReportText {
            consensus: vec![e.clone()],
            contested: vec![e.clone()],
            lone_insights: vec![],
            lone_dissents: vec![e],
            rejected_outliers: vec![],
            limitations: "Shared model blind spots; missing ballots remain missing.".into(),
        },
    };
    let mut first = vote.clone();
    first.ballot.votes[0].change_evidence = None;
    let mut v = SurveyView::default();
    for p in [
        EnvelopePayload::SurveySetup(s),
        EnvelopePayload::SurveyVote(first),
        EnvelopePayload::SurveyRevote(vote),
        EnvelopePayload::SurveyReport(report),
    ] {
        v.apply(&p);
    }
    v
}
#[test]
fn collapsed_and_replayed_surveys_keep_degraded_warning_first() {
    let mut view = fixture(false);
    view.collapsed = true;
    assert!(view.text().starts_with("DEGRADED"));
    let report = view.report().unwrap().clone();
    let mut replay = SurveyView::default();
    replay.apply(&EnvelopePayload::SurveyReport(report));
    replay.collapsed = true;
    assert!(replay.text().starts_with("DEGRADED"));
    let mut buffer = Buffer::empty(Rect::new(0, 0, 80, 24));
    survey::render(&replay, buffer.area, &mut buffer);
    let visible = buffer
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(visible.contains("DEGRADED"));
}
