use ratatui::{buffer::Buffer, layout::Rect};
use squad_core::export::result::{self, ResultMeta};
use squad_protocol::ContestKind;
use squad_tui::{
    fx::ColorTier,
    widgets::grill::{GrillView, PlanVersion},
};

fn saved(raw: &str, kind: ContestKind) -> String {
    result::render(
        raw,
        kind,
        &ResultMeta {
            label: kind.as_str().into(),
            scope: kind.as_str().into(),
            topic: "Fixture advice".into(),
            ..Default::default()
        },
    )
}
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
#[test]
fn rank1_grill_procedures_are_unverified_in_summary_sources_and_live_plans() {
    let raw = include_str!("../../squad-core/tests/fixtures/results/grill.healthy.md");
    let document = saved(raw, ContestKind::Grill);
    assert!(
        result::outcome_summary(&document)
            .unwrap()
            .contains("Untested model procedure")
    );
    assert!(document.contains("Unselected source proposal"));
    assert!(document.contains("Selected final plan"));
    assert!(
        document.matches("Untested model procedure").count() >= 8,
        "{document}"
    );
    for (width, height) in [(80, 24), (120, 36)] {
        let mut view = GrillView::new("member0", vec!["member1".into()]);
        view.plans.push(PlanVersion {
            version: 1,
            text: "Copy the live database.".into(),
            expanded: Some(true),
        });
        view.final_plan = Some("Inspect and rehearse restore.".into());
        view.state = "COMPLETE".into();
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        squad_tui::widgets::grill::render(
            &view,
            area,
            &mut buffer,
            &squad_tui::fx::Palette::new(ColorTier::NoColor),
        );
        let visible = words(&screen(&buffer, width));
        assert!(visible.contains("Untested model procedure"), "{visible}");
    }
}
