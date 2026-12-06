//! Round 5 visual polish: one-line headings, overlays that own the screen, titles that keep
//! reverse video for the focused element, and repeated failures collapsed into one card.
#[path = "support/human_price.rs"]
mod human_price;
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect, style::Modifier};
use squad_core::banner::BannerMode;
use squad_protocol::*;
use squad_tui::{
    app::App,
    failure_groups,
    fx::{ColorTier, TerminalCaps, ThemeMode, banner::heading},
    theme::Theme,
    transcript::ReplyCard,
    ui,
};
use std::time::Duration;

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
fn screen(app: &mut App, size: (u16, u16)) -> String {
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|f| ui::render(app, f, Duration::ZERO))
        .unwrap();
    let b = terminal.backend().buffer();
    (0..size.1)
        .map(|y| (0..size.0).map(|x| b[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_heading_is_one_sentence_case_line_with_a_rule_to_the_edge() {
    let art = heading("FINAL ROUND", 40, BannerMode::On);
    assert_eq!(art.height(), 1);
    assert_eq!(art.lines[0], format!("Final round {}", "─".repeat(28)));
    // Text that already has lower case keeps its capitals.
    assert!(
        heading("Round 3 / 3 · Closing", 60, BannerMode::On).lines[0]
            .starts_with("Round 3 / 3 · Closing ─")
    );
    // Off keeps the label and drops the rule; width zero draws nothing; a narrow row is clipped.
    assert_eq!(heading("VERDICT", 40, BannerMode::Off).lines, ["Verdict"]);
    assert!(heading("VERDICT", 0, BannerMode::On).lines.is_empty());
    assert_eq!(
        heading("CHOOSE YOUR DEBATE BROS", 8, BannerMode::On).lines,
        ["Choose …"]
    );
}

#[test]
fn panel_titles_are_bold_and_only_selected_rows_are_reversed_in_mono() {
    let mono = Theme::new(ColorTier::NoColor);
    let title_modifier = |block: ratatui::widgets::Block<'_>| {
        let mut buf = Buffer::empty(Rect::new(0, 0, 20, 3));
        ratatui::widgets::Widget::render(block, buf.area, &mut buf);
        buf[(2, 0)].modifier
    };
    let plain = title_modifier(mono.panel("Start here"));
    assert!(plain.contains(Modifier::BOLD));
    assert!(!plain.contains(Modifier::REVERSED));
    for block in [mono.panel_focused("Start here"), mono.overlay("Help")] {
        let title = title_modifier(block);
        assert!(title.contains(Modifier::BOLD));
        assert!(!title.contains(Modifier::REVERSED));
    }
    assert!(mono.selected().add_modifier.contains(Modifier::REVERSED));
}

#[test]
fn dimming_the_backdrop_spares_the_overlay_in_every_theme() {
    let keep = Rect::new(2, 2, 4, 2);
    for (tier, mode) in [
        (ColorTier::TrueColor, ThemeMode::Dark),
        (ColorTier::NoColor, ThemeMode::Mono),
        (ColorTier::TrueColor, ThemeMode::Light),
        (ColorTier::Ansi16, ThemeMode::Light),
    ] {
        let theme = Theme::with_mode(tier, mode);
        let mut buf = Buffer::empty(Rect::new(0, 0, 10, 6));
        for cell in &mut buf.content {
            cell.set_symbol("x")
                .set_fg(ratatui::style::Color::Red)
                .modifier = Modifier::BOLD;
        }
        let area = buf.area;
        theme.dim_outside(&mut buf, area, keep);
        let inside = &buf[(3, 3)];
        assert_eq!(inside.fg, ratatui::style::Color::Red, "{tier:?}/{mode:?}");
        assert!(inside.modifier.contains(Modifier::BOLD));
        let outside = &buf[(0, 0)];
        let quieted =
            outside.modifier.contains(Modifier::DIM) || outside.fg != ratatui::style::Color::Red;
        assert!(quieted, "{tier:?}/{mode:?}: {outside:?}");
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
fn the_room_shows_one_failure_card_with_a_count_until_f7() {
    let mut app = app((100, 30));
    for (n, who) in [(1, "alpha"), (2, "beta"), (3, "gamma")] {
        app.session
            .transcript
            .cards
            .insert(mid(n), failed(n, who, "Error: PROVIDER_ERROR (HTTP 500)"));
        app.session.transcript.publish(mid(n));
    }
    let collapsed = screen(&mut app, (100, 30));
    assert_eq!(
        collapsed.matches("incomplete · failed").count(),
        1,
        "{collapsed}"
    );
    assert!(collapsed.contains("3 members"));
    assert!(collapsed.contains("Failed the same way: beta, gamma"));
    app.composed.toggle_verdict();
    let expanded = screen(&mut app, (100, 30));
    assert_eq!(
        expanded.matches("incomplete · failed").count(),
        3,
        "{expanded}"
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
