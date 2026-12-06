use ratatui::{buffer::Buffer, layout::Rect};
use squad_protocol::ContestKind;
use squad_tui::fx::ColorTier;

fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn screen(buffer: &Buffer, width: u16) -> String {
    buffer
        .content
        .chunks(width as usize)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn visible_copy(text: &str, needle: &str) {
    use ratatui::widgets::{Paragraph, Widget, Wrap};
    for (width, height) in [(80, 24), (120, 36)] {
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .render(area, &mut buffer);
        let rendered = words(&screen(&buffer, width));
        assert!(rendered.contains(needle), "{width}x{height}: {rendered}");
    }
}

fn captured_payloads(mode: &str) -> Vec<squad_protocol::EnvelopePayload> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../squad-core/tests/fixtures/live_modes/{mode}.headless.json"
    ));
    let records: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    records
        .into_iter()
        .map(|r| serde_json::from_value(r).unwrap())
        .collect()
}
#[test]
fn rank4_tier_uses_only_exact_work_and_model_frozen_prices() {
    use squad_core::export::advice::{WorkPrice, provenance_with_prices};
    use squad_protocol::*;
    let payloads = captured_payloads("survey");
    let report = payloads
        .iter()
        .find_map(|p| {
            if let EnvelopePayload::SurveyReport(r) = p {
                Some(r)
            } else {
                None
            }
        })
        .unwrap();
    let prices = payloads
        .iter()
        .filter_map(|p| match p {
            EnvelopePayload::SurveyClaims(r) => Some(WorkPrice {
                work_id: r.completed.generation.work_id,
                model: r.completed.model.to_string(),
                free: false,
            }),
            EnvelopePayload::SurveyReport(r) => Some(WorkPrice {
                work_id: r.completed.generation.work_id,
                model: r.completed.model.to_string(),
                free: false,
            }),
            _ => None,
        })
        .collect::<Vec<_>>();
    let events = payloads
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let source = squad_core::router::envelope(
                EventId::new(),
                Actor::System,
                vec![Recipient::Me],
                p.clone(),
            );
            CommittedEnvelope {
                base: source.base,
                content: source.content,
                commit: CommitFields {
                    seq: Cursor::new(i as i64 + 1).unwrap(),
                    accepted_at: "2026-12-04T00:00:00Z".parse().unwrap(),
                    commit_index: 0,
                    commit_size: 1,
                },
            }
        })
        .collect::<Vec<_>>();
    let facts = |prices: &[WorkPrice]| {
        provenance_with_prices(&events, Some(report.contest_id), None, prices).line()
    };
    visible_copy(&facts(&prices), "tier: paid");
    let mut free = prices.clone();
    free.iter_mut().for_each(|p| p.free = true);
    visible_copy(&facts(&free), "tier: free");
    let mut wrong = prices.clone();
    wrong.iter_mut().for_each(|p| p.work_id = WorkId::new());
    assert!(facts(&wrong).contains("tier: unknown"));
    wrong = prices.clone();
    wrong
        .iter_mut()
        .for_each(|p| p.model = "another/model".into());
    assert!(facts(&wrong).contains("tier: unknown"));
    let mut session = squad_tui::session::Session::default();
    session.restore(squad_tui::session::RoomSnapshot {
        events,
        document_prices: prices,
        ..Default::default()
    });
    for (width, height) in [(80, 24), (120, 36)] {
        let palette = squad_tui::fx::Palette::new(ColorTier::NoColor);
        let mut composed = squad_tui::composed::Composed::default();
        composed.prepare(&session, width, &palette);
        let id: MessageId = report.contest_id.to_string().parse().unwrap();
        let top = composed.transcript.start_row(id).unwrap();
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        squad_tui::widgets::transcript::render(
            &composed.transcript,
            top,
            area,
            &mut buffer,
            &palette,
        );
        let text = screen(&buffer, width);
        let normalized = words(&text);
        assert!(
            normalized.contains(&format!("Models: {}", report.completed.model)),
            "{text}"
        );
        assert!(normalized.contains("tier: paid"), "{text}");
        let card = composed.transcript.message(id).unwrap();
        if let Some((row, line)) = card
            .widget_rows
            .iter()
            .enumerate()
            .find(|(_, line)| !line.to_string().trim().is_empty())
        {
            let rect = composed.graphic_rect(id, Rect::new(0, row as u16, 1, 1), top, area);
            assert!(
                words(text.lines().nth(rect.y as usize).unwrap())
                    .contains(&words(&line.to_string())),
                "graphic points at metadata instead of its widget: {text}"
            );
        }
    }
}
#[test]
fn rank4_unscored_round_does_not_claim_a_model_review() {
    use squad_protocol::*;
    let mut facts = squad_core::export::advice::Provenance::default();
    facts.observe(&EnvelopePayload::DebateRoundScore(DebateRoundScore {
        debate_id: ContestId::new(),
        case_id: CaseId::new(),
        round: 1,
        scores: None,
        tally: Default::default(),
        reason: Some("Judge unavailable".parse().unwrap()),
    }));
    assert!(facts.line().contains("Cross-check: unknown"));
}

#[test]
fn rank1_live_source_selection_uses_its_own_grill_not_an_older_run() {
    use squad_protocol::*;
    let captured = captured_payloads("survey");
    let completed = captured
        .iter()
        .find_map(|p| {
            if let EnvelopePayload::SurveyReport(r) = p {
                Some(r.completed.clone())
            } else {
                None
            }
        })
        .unwrap();
    let source_id = completed.generation.message_id;
    let question = MessageId::new();
    let contest = ContestId::new();
    let nick: MemberNick = "member0".parse().unwrap();
    let setup = |contest_id, source_message_id| {
        EnvelopePayload::GrillSetup(GrillSetup {
            contest_id,
            source_message_id,
            leader: nick.clone(),
            grillers: vec!["member1".parse().unwrap()],
            initial_plan: "Propose a restore drill.".into(),
            focus: String::new(),
            total_rounds: 1,
        })
    };
    let payloads = [
        setup(ContestId::new(), MessageId::new()),
        EnvelopePayload::MessageFinal(Completion {
            completed,
            in_reply_to_message_id: question,
            content: "Propose a restore drill.".into(),
        }),
        EnvelopePayload::ContestState(ContestState::Selection(ContestSelectionState {
            contest_id: contest,
            kind: ContestKind::Grill,
            state: ContestSelectionStatus::AwaitingPick,
            state_version: 1,
            question_message_id: question,
            addressed: vec![nick.clone()],
            answers: vec![ContestAnswer {
                nick: nick.clone(),
                message_id: source_id,
                text: "Propose a restore drill.".into(),
            }],
            required_picks: 1,
        })),
        setup(contest, source_id),
    ];
    let events = payloads
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            let actor = if matches!(p, EnvelopePayload::MessageFinal(_)) {
                Actor::Member(nick.clone())
            } else {
                Actor::System
            };
            let e = squad_core::router::envelope(EventId::new(), actor, vec![Recipient::Me], p);
            CommittedEnvelope {
                base: e.base,
                content: e.content,
                commit: CommitFields {
                    seq: Cursor::new(i as i64 + 1).unwrap(),
                    accepted_at: "2026-12-04T00:00:00Z".parse().unwrap(),
                    commit_index: 0,
                    commit_size: 1,
                },
            }
        })
        .collect();
    let mut session = squad_tui::session::Session::default();
    session.restore(squad_tui::session::RoomSnapshot {
        events,
        ..Default::default()
    });
    for (width, height) in [(80, 24), (120, 36)] {
        let palette = squad_tui::fx::Palette::new(ColorTier::NoColor);
        let mut composed = squad_tui::composed::Composed::default();
        composed.prepare(&session, width, &palette);
        let card = composed.transcript.message(source_id).unwrap();
        assert_eq!(card.source, "Propose a restore drill.");
        let labels = card
            .before_body
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(labels.contains("Selected source proposal"), "{labels}");
        assert!(!labels.contains("Unselected source proposal"), "{labels}");
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        squad_tui::widgets::transcript::render(
            &composed.transcript,
            composed.transcript.start_row(source_id).unwrap(),
            area,
            &mut buffer,
            &palette,
        );
        assert!(words(&screen(&buffer, width)).contains("Selected source proposal"));
    }
}
