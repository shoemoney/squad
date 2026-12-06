//! Round 5 visual polish: one-line headings, overlays that own the screen, titles that keep
//! reverse video for the focused element, and repeated failures collapsed into one card.
#[path = "support/human_price.rs"]
mod human_price;
use ratatui::{buffer::Buffer, layout::Rect};
use squad_protocol::*;
use squad_tui::{
    app::App,
    failure_groups,
    fx::{ColorTier, TerminalCaps},
    theme::Theme,
    transcript::ReplyCard,
};

fn mid(n: usize) -> MessageId {
    format!("01900000-0000-7000-8000-{n:012x}").parse().unwrap()
}
fn app(size: (u16, u16)) -> App {
    let caps = TerminalCaps::resolve(
        |k| (k == "SQUAD_FX").then(|| "off".into()),
        false,
        size.into(),
    )
    .unwrap();
    App::new(caps)
}
fn failed(n: usize, author: &str, text: &str) -> ReplyCard {
    ReplyCard {
        id: mid(n),
        work_id: None,
        terminal: Some(WorkStatus::Failed),
        author: Actor::Member(Nick::new(author).unwrap()),
        attempt: 1,
        text: text.into(),
        pending_text: String::new(),
        next_chunk: 0,
        complete: true,
    }
}

#[test]
fn failures_with_the_same_text_collapse_behind_the_first() {
    let mut app = app((80, 24));
    let t = &mut app.session.transcript;
    for (n, who) in [(1, "alpha"), (2, "beta"), (3, "gamma")] {
        t.cards
            .insert(mid(n), failed(n, who, "Error: PROVIDER_ERROR (HTTP 500)"));
    }
    t.cards
        .insert(mid(4), failed(4, "delta", "Error: something else"));
    let groups = failure_groups::collapse(&app.session, false);
    assert_eq!(groups.leaders.len(), 1);
    assert_eq!(groups.leaders[&mid(1)], ["beta", "gamma"]);
    assert_eq!(
        groups.hidden.iter().copied().collect::<Vec<_>>(),
        [mid(2), mid(3)]
    );
    // Expanded: still grouped for the count, nothing held back.
    assert!(
        failure_groups::collapse(&app.session, true)
            .hidden
            .is_empty()
    );
    // Superseded (retried) cards leave the group, so a lone failure is a normal card again.
    app.session.transcript.superseded.insert(mid(2), mid(9));
    app.session.transcript.superseded.insert(mid(3), mid(9));
    assert!(
        failure_groups::collapse(&app.session, false)
            .leaders
            .is_empty()
    );
}

#[test]
fn preflight_is_an_aligned_table_that_never_cuts_a_figure_in_half() {
    use squad_tui::widgets::preflight::{PreflightView, dialog_rect, render_themed};
    let view = PreflightView {
        pending: false,
        plan: PendingPreflight::Contest(ContestPreflight {
            contest_id: ContestId::new(),
            kind: ContestKind::Tournament,
            plan_id: PlanId::new(),
            expires_at: "2026-11-25T00:00:00Z".parse().unwrap(),
            estimate: DebateEstimate {
                estimated_usd: 5.2949,
                reserved_usd: 36.7885,
                remaining_usd: 200.0,
                model_calls: 33,
            },
            participants: [
                "member0",
                "member1",
                "member2",
                "member3",
                "member4",
                "member5",
                "perplexity",
            ]
            .map(|n| Nick::new(n).unwrap())
            .to_vec(),
            confirmation_required: true,
            warning: None,
            settings: serde_json::json!({}),
        }),
    };
    let theme = Theme::new(ColorTier::NoColor);
    for size in [(80, 24), (120, 36)] {
        let area = Rect::new(0, 0, size.0, size.1);
        let rect = dialog_rect(&view, "", area, &theme);
        let mut buf = Buffer::empty(area);
        render_themed(&view, "", rect, &mut buf, &theme);
        let rows: Vec<String> = (rect.y..rect.bottom())
            .map(|y| {
                (rect.x..rect.right())
                    .map(|x| buf[(x, y)].symbol())
                    .collect()
            })
            .collect();
        let text = rows.join("\n");
        for figure in [
            "estimate $5.29",
            "reserve $36.79",
            "remaining $200.00",
            "33 calls",
        ] {
            assert!(
                rows.iter().any(|r| human_price::contains(r, figure)),
                "{figure} was cut:\n{text}"
            );
        }
        // Labels in one column, values in another.
        let member_row = rows.iter().find(|row| row.contains("Members")).unwrap();
        let value_column = member_row.find("member0").unwrap();
        for label in ["Mode", "Cost", "Breakdown"] {
            let row = rows.iter().find(|r| r.contains(label)).unwrap();
            assert_eq!(
                row.find(label).unwrap(),
                member_row.find("Members").unwrap(),
                "{text}"
            );
            assert!(row.len() > value_column);
        }
        assert!(text.contains("Y approval needed: above your $2.00 contest confirmation limit"));
        assert!(text.contains("(SQUAD_DEBATE_CONFIRM_USD)."));
        assert!(text.contains("▶ [Enter: Back (recommended)] · Y Run · Esc/n/q Back"));
    }
}
