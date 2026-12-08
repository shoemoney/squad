use ratatui::{buffer::Buffer, layout::Rect};
use squad_tui::{
    fx::{ColorTier, Palette},
    widgets::pick::*,
};

#[test]
fn all_pick_modes_example_uses_first_eligible_names_and_explains_submission() {
    for (kind, example) in [
        (PickKind::Debate, "> [Enter] Use @b @c"),
        (PickKind::Grill, "> [Enter] Use @b"),
    ] {
        let mut view = PickView::new(
            kind,
            "Which strategy?",
            ["a", "b", "c"]
                .into_iter()
                .map(|nick| Candidate {
                    nick: nick.into(),
                    eligible: nick != "a",
                    status: "answered".into(),
                    answer: "A strategy".into(),
                })
                .collect(),
        );
        view.status = PickStatus::Pending;
        let area = Rect::new(0, 0, 80, 24);
        let mut buf = Buffer::empty(area);
        render(&view, area, &mut buf, &Palette::new(ColorTier::NoColor));
        let text = buf
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(text.contains(example), "{text}");
        assert!(text.contains("type names"));
        assert!(text.contains("Adding text sends an ordinary message; quotes are not picks."));
        assert_eq!(text.matches(kind.banner()).count(), 1);
        assert!(!text.contains("@grok") && !text.contains("@gemini"));
        assert!(!view.placeholder().unwrap().contains("@a"));
        if kind == PickKind::Grill {
            assert!(!view.placeholder().unwrap().contains("@c"));
        }
        view.status = PickStatus::Collecting;
        assert_eq!(view.placeholder(), None);
    }
}
