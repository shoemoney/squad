use ratatui::{buffer::Buffer, layout::Rect};
use squad_protocol::*;
use squad_tui::{
    fx::{ColorTier, Palette},
    widgets::verdict::*,
};
use std::collections::BTreeMap;
fn fixture() -> (Verdict, [MemberNick; 2]) {
    fixture_for("gemini")
}
fn fixture_for(second: &str) -> (Verdict, [MemberNick; 2]) {
    let nicks = [
        MemberNick::new("claude").unwrap(),
        MemberNick::new(second).unwrap(),
    ];
    let judge = JudgeVerdict {
        winner: nicks[0].clone(),
        scores: nicks
            .iter()
            .map(|nick| JudgeScore {
                nick: nick.clone(),
                criteria: [
                    CriterionId::Fit,
                    CriterionId::Feasibility,
                    CriterionId::Originality,
                    CriterionId::SurvivedAttacks,
                ]
                .into_iter()
                .map(|criterion_id| CriterionScore {
                    criterion_id,
                    score: 8,
                    reasoning: "Concrete and testable.".into(),
                })
                .collect(),
            })
            .collect(),
        reasoning: "Equal weighted totals; the smaller deployment wins.".into(),
        what_to_steal_from_loser: vec!["Keep the rollback checklist.".into()],
        tally_override_reason: Some("The final proposal resolves the earlier weaknesses.".into()),
    };
    let tally = BTreeMap::from([(nicks[0].clone(), 12), (nicks[1].clone(), 16)]);
    (
        squad_protocol::verdict::assemble_verdict(judge, &nicks, &tally).unwrap(),
        nicks,
    )
}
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

#[test]
fn leftover_equal_totals_are_a_judge_pick_not_a_score_win() {
    let (v, nicks) = fixture();
    let mut view = VerdictView::new(&v, &nicks).unwrap();
    let mut cache = squad_tui::widgets::banner::BannerCache::default();
    view.prepare_banner(120, &mut cache);
    let mut b = Buffer::empty(Rect::new(0, 0, 120, 40));
    let geometry = render(&view, b.area, &mut b, &Palette::new(ColorTier::NoColor));
    assert!(
        geometry.winner.is_empty(),
        "a tied score must not anchor winner effects"
    );
    let text = screen(&b);
    assert!(text.contains("Tie on score · judge picked @claude"));
    assert!(!text.contains("Winner:"));
    assert!(view.winner_art.is_none());
}
