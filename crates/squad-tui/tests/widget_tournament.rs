use ratatui::{buffer::Buffer, layout::Rect};
use squad_tui::{
    fx::{ColorTier, Palette},
    widgets::tournament::*,
};
fn fixture() -> TournamentView {
    let mut v = TournamentView::new(
        "Design a reliable release process.",
        vec![
            Entrant {
                nick: "grok".into(),
                eliminated: true,
                trophies: 2,
            },
            Entrant {
                nick: "gemini".into(),
                eliminated: false,
                trophies: 4,
            },
        ],
    );
    v.state = "COMPLETE".into();
    v.judge_model = "judge/model".into();
    v.survivors = vec!["gemini".into()];
    v.current_round = 2;
    v.rounds = vec![
        Round {
            number: 1,
            remaining: 3,
            expanded: false,
            ..Default::default()
        },
        Round {
            number: 2,
            remaining: 2,
            expanded: true,
            replay: Some("replacement work accepted".into()),
            entries: vec![
                Entry {
                    nick: "grok".into(),
                    status: "forfeit · retry 3/3".into(),
                    text: "Last accepted answer retained.".into(),
                },
                Entry {
                    nick: "gemini".into(),
                    status: "complete".into(),
                    text: "Stage, verify, then publish.".into(),
                },
            ],
            ranking: vec![
                Ranking {
                    peer_score: None,
                    nick: "gemini".into(),
                    score: 91,
                    critique: "Clear rollback and verification.".into(),
                    eliminated: false,
                },
                Ranking {
                    peer_score: None,
                    nick: "grok".into(),
                    score: 42,
                    critique: "Missing rollback evidence.".into(),
                    eliminated: true,
                },
            ],
            ..Default::default()
        },
    ];
    v.champion = Some("gemini".into());
    v.placements = vec!["gemini".into(), "grok".into(), "claude".into()];
    v
}
fn screen(v: &TournamentView, w: u16, h: u16) -> (Buffer, TournamentRects) {
    let area = Rect::new(0, 0, w, h);
    let mut b = Buffer::empty(area);
    let r = render(v, area, &mut b, &Palette::new(ColorTier::NoColor));
    (b, r)
}
fn text(b: &Buffer) -> String {
    (0..b.area.height)
        .map(|y| {
            (0..b.area.width)
                .map(|x| b[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn state_adapter_and_unicode_are_bounded() {
    use squad_protocol::{ContestId, ContestKind, GenericContestState, Text};
    let mut v = fixture();
    let mut s = GenericContestState {
        contest_id: ContestId::new(),
        kind: ContestKind::Tournament,
        state_version: 1,
        status: Text::new("ANSWERING").unwrap(),
        step_id: None,
        artifact_event_ids: vec![],
        terminal_reason: None,
    };
    assert!(v.apply_state(&s));
    s.kind = ContestKind::Grill;
    assert!(!v.apply_state(&s));
    v.prompt = "界e\u{301} 👩‍💻 \u{1b}[31m".into();
    let (b, _) = screen(&v, 8, 24);
    assert!(!text(&b).contains('\u{1b}'));
    assert!(text(&b).contains("e\u{301}"));
}

#[test]
fn timeout_forfeit_keeps_the_plain_language_reason_in_the_card() {
    use squad_protocol::*;
    let mut view = fixture();
    view.rounds[1].replay = None;
    let text = "gemini ran out of time after 10 minutes of generation time.";
    view.apply_payload(&EnvelopePayload::TournamentEntry(TournamentEntry {
        generation: GenerationIdentity {
            work_id: WorkId::new(),
            message_id: MessageId::new(),
            trigger_event_id: EventId::new(),
            attempt: 1,
        },
        contest_id: ContestId::new(),
        round: 2,
        replay: 0,
        entrant: "gemini".parse().unwrap(),
        outcome: DebateTurnOutcome::Forfeit {
            reason_code: ForfeitReason::Timeout,
            text: Text::new(text).unwrap(),
        },
    }));
    assert_eq!(view.rounds[1].entries[1].text, text);
    assert_eq!(view.rounds[1].entries[1].status, "forfeit");
    let (buffer, _) = screen(&view, 100, 40);
    assert!(self::text(&buffer).contains("ran out of time"));
}
