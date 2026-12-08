use ratatui::{buffer::Buffer, layout::Rect, style::Color};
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
fn snapshots() {
    for (w, h) in [(80, 24), (120, 40), (40, 24)] {
        let (b, _) = screen(&fixture(), w, h);
        insta::assert_snapshot!(format!("tournament_{w}x{h}"), text(&b));
        assert!(
            b.content
                .iter()
                .all(|c| c.fg == Color::Reset && c.bg == Color::Reset)
        );
    }
}
#[test]
fn accepted_order_retained_markers_and_visible_anchors() {
    let v = fixture();
    let (b, r) = screen(&v, 120, 40);
    let t = text(&b);
    assert!(t.find("1. @gemini · score 91").unwrap() < t.find("2. @grok · score 42").unwrap());
    assert_eq!(
        r.rankings.iter().map(|r| r.1.as_str()).collect::<Vec<_>>(),
        ["gemini", "grok"]
    );
    assert_eq!(r.eliminations.len(), 1);
    assert!(!r.champion.is_empty());
    assert!(t.contains("trophies 2 · ELIMINATED"));
    let (_, replayed) = screen(&v, 120, 40);
    assert_eq!(r, replayed);
}
#[test]
fn collapse_failure_scroll_and_clipping() {
    let mut v = fixture();
    v.expanded = false;
    let (b, r) = screen(&v, 80, 24);
    assert!(!text(&b).contains("score 91"));
    assert!(r.rankings.is_empty());
    v.expanded = true;
    v.state = "FAILED".into();
    v.reason = Some("Judge replay exhausted".into());
    v.scroll = 10;
    let (b, r) = screen(&v, 80, 24);
    assert!(text(&b).contains("Judge replay exhausted"));
    assert!(r.banner.is_empty());
    let mut b = Buffer::empty(Rect::new(5, 7, 10, 4));
    let _ = render(
        &v,
        Rect::new(0, 0, 80, 24),
        &mut b,
        &Palette::new(ColorTier::TrueColor),
    );
    let _ = render(
        &v,
        Rect::new(0, 0, 0, 0),
        &mut b,
        &Palette::new(ColorTier::NoColor),
    );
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
fn champion_answer_trusts_the_stored_label_and_preserves_the_text() {
    let mut view = fixture();
    for answer in [
        "Noted.",
        "Did not answer: Noted.",
        "Cut off by output limit: Noted.",
    ] {
        view.rounds[1].entries[1].text = answer.into();
        assert_eq!(view.champion_answer(), Some(answer));
    }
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

#[test]
fn collapsed_round_keeps_forfeit_cause_and_next_step_visible() {
    let mut view = fixture();
    view.judge_model = "peers".into();
    view.state = "ANSWERING".into();
    view.current_round = 1;
    view.champion = None;
    view.placements.clear();
    view.survivors = view.entrants.iter().map(|e| e.nick.clone()).collect();
    view.rounds.truncate(1);
    let round = &mut view.rounds[0];
    round.expanded = false;
    round.ranking.clear();
    round.peer_progress = Some("Waiting for the other entries".into());
    round.entries.push(Entry {
        nick: "claude".into(),
        status: "forfeit".into(),
        text: "claude is out of this round: its provider was rate limiting it; its last 3 retries did not get through. The tournament continues with 2 other entries.".into(),
    });
    let expected = round.entries[0].text.clone();
    let (buf, _) = screen(&view, 80, 42);
    let shown = text(&buf).split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(shown.contains(&expected), "{shown}");
    assert!(shown.contains("rate limiting"), "{shown}");
    assert!(shown.contains("3 retries"), "{shown}");
    assert!(shown.contains("tournament continues"), "{shown}");
    assert!(!shown.contains("PROVIDER_ERROR"));
    view.rounds[0].peer_progress = None;
    for (status, expected) in [
        (
            "cut off",
            "answer hit the length limit; saved part used for judging",
        ),
        (
            "did not answer",
            "no usable answer after a reminder; response kept for judging",
        ),
    ] {
        view.rounds[0].entries[0].status = status.into();
        let (buf, _) = screen(&view, 80, 42);
        let shown = text(&buf).split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(shown.contains(expected), "{shown}");
    }
}
